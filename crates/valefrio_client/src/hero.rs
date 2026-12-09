//! Visual do herói: o GLB com armadura e espada, e a animação que acompanha o movimento.
//! A posição vem da simulação (ver `arena::apply_player_moves`); aqui só se escolhe a pose.

use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{EquipmentSlot, Loadout, SimulationEvent};

use crate::simulation_bridge::{SimulationOutput, SimulationWorld};

const HERO_MODEL: &str = "models/hero.glb";
/// O modelo tem ~3,9 unidades de altura no Blender; o herói deve ter ~1,8 m.
const HERO_SCALE: f32 = 0.46;
const POSE_BLEND: Duration = Duration::from_millis(180);

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_hero_assets).add_systems(
            Update,
            (
                build_hero_animations.run_if(not(resource_exists::<HeroAnimations>)),
                update_hero_pose.run_if(resource_exists::<HeroAnimations>),
                sync_hero_equipment,
            ),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HeroPose {
    Idle,
    Run,
    Attack,
}

impl HeroPose {
    const ALL: [HeroPose; 3] = [HeroPose::Idle, HeroPose::Run, HeroPose::Attack];

    fn clip_name(self) -> &'static str {
        match self {
            HeroPose::Idle => "idle",
            HeroPose::Run => "run",
            HeroPose::Attack => "attack",
        }
    }

    fn loops(self) -> bool {
        self != HeroPose::Attack
    }
}

/// Fica no modelo do herói. `wanted` é escrito por quem sabe se ele está andando.
#[derive(Component)]
pub struct HeroModel {
    pub wanted: HeroPose,
    current: Option<HeroPose>,
    rig: Option<Entity>,
    equipment_meshes: HashMap<EquipmentSlot, Vec<Entity>>,
}

#[derive(Resource)]
struct HeroAssets {
    gltf: Handle<Gltf>,
}

#[derive(Resource)]
struct HeroAnimations {
    graph: Handle<AnimationGraph>,
    nodes: HashMap<HeroPose, AnimationNodeIndex>,
}

fn load_hero_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(HeroAssets {
        gltf: asset_server.load(HERO_MODEL),
    });
}

/// Filho visual do jogador: o GLB escalado, que liga a animação quando a cena termina de carregar.
pub fn hero_model_bundle(assets: &AssetServer) -> impl Bundle {
    (
        Name::new("HeroModel"),
        HeroModel {
            wanted: HeroPose::Idle,
            current: None,
            rig: None,
            equipment_meshes: HashMap::new(),
        },
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(HERO_MODEL))),
        Transform::from_scale(Vec3::splat(HERO_SCALE)),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn prepare_hero_rig(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    mut heroes: Query<&mut HeroModel>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    meshes: Query<(), With<Mesh3d>>,
    names: Query<&Name>,
    mut visibilities: Query<&mut Visibility>,
) {
    let hero_entity = ready.event_target();
    let Ok(mut hero) = heroes.get_mut(hero_entity) else {
        return;
    };
    for descendant in children.iter_descendants(hero_entity) {
        if players.contains(descendant) {
            hero.rig = Some(descendant);
        }
        if meshes.contains(descendant) {
            // A tocha fica colada no herói: se ele projetasse sombra, cobriria a sala inteira.
            commands.entity(descendant).insert(NotShadowCaster);
        }
        if let Ok(name) = names.get(descendant)
            && let Some(slot) = slot_for_mesh_name(name.as_str())
        {
            hero.equipment_meshes
                .entry(slot)
                .or_default()
                .push(descendant);
        }
    }
    apply_loadout_visibility(
        &hero.equipment_meshes,
        &simulation.0.player().loadout,
        &mut visibilities,
    );
}

fn slot_for_mesh_name(name: &str) -> Option<EquipmentSlot> {
    match name {
        "Torso" => Some(EquipmentSlot::Torso),
        "Shoulder" => Some(EquipmentSlot::Shoulders),
        "Gloves" => Some(EquipmentSlot::Hands),
        "Legs" => Some(EquipmentSlot::Legs),
        "Boots" => Some(EquipmentSlot::Feet),
        "GreatSword" => Some(EquipmentSlot::Weapon),
        _ => None,
    }
}

fn apply_loadout_visibility(
    equipment_meshes: &HashMap<EquipmentSlot, Vec<Entity>>,
    loadout: &Loadout,
    visibilities: &mut Query<&mut Visibility>,
) {
    for (&slot, entities) in equipment_meshes {
        let target = if loadout.equipped(slot).is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for &entity in entities {
            if let Ok(mut visibility) = visibilities.get_mut(entity) {
                *visibility = target;
            }
        }
    }
}

fn sync_hero_equipment(
    simulation: Res<SimulationWorld>,
    mut outputs: MessageReader<SimulationOutput>,
    heroes: Query<&HeroModel>,
    mut visibilities: Query<&mut Visibility>,
) {
    let changed = outputs.read().any(|SimulationOutput(event)| {
        matches!(
            event,
            SimulationEvent::ItemEquipped { .. } | SimulationEvent::SlotUnequipped { .. }
        )
    });
    if !changed {
        return;
    }
    let loadout = &simulation.0.player().loadout;
    for hero in &heroes {
        apply_loadout_visibility(&hero.equipment_meshes, loadout, &mut visibilities);
    }
}

fn build_hero_animations(
    mut commands: Commands,
    assets: Res<HeroAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Some(gltf) = gltfs.get(&assets.gltf) else {
        return;
    };
    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    for pose in HeroPose::ALL {
        let Some(clip) = gltf.named_animations.get(pose.clip_name()) else {
            error!("Hero animation clip '{}' is missing", pose.clip_name());
            continue;
        };
        nodes.insert(pose, graph.add_clip(clip.clone(), 1.0, graph.root));
    }
    commands.insert_resource(HeroAnimations {
        graph: graphs.add(graph),
        nodes,
    });
}

fn update_hero_pose(
    mut commands: Commands,
    animations: Res<HeroAnimations>,
    mut heroes: Query<&mut HeroModel>,
    mut rigs: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
) {
    for mut hero in &mut heroes {
        let Some(rig) = hero.rig else {
            continue;
        };
        if hero.current == Some(hero.wanted) {
            continue;
        }
        let Ok((mut player, transitions)) = rigs.get_mut(rig) else {
            continue;
        };
        let Some(transitions) = transitions else {
            commands.entity(rig).insert((
                AnimationGraphHandle(animations.graph.clone()),
                AnimationTransitions::new(),
            ));
            continue;
        };
        let Some(&node) = animations.nodes.get(&hero.wanted) else {
            continue;
        };
        let animation = transitions.into_inner().play(&mut player, node, POSE_BLEND);
        if hero.wanted.loops() {
            animation.repeat();
        }
        hero.current = Some(hero.wanted);
    }
}
