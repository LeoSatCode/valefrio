use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{EquipmentSlot, Loadout, SimulationEvent};

use crate::hero_sounds::add_hero_sound_events;
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};

const HERO_MODEL: &str = "models/hero.glb";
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
    Walk,
    Run,
    Attack,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct HeroClip {
    pose: HeroPose,
    armed: bool,
}

impl HeroClip {
    const ALL: [HeroClip; 7] = [
        HeroClip::armed(HeroPose::Idle),
        HeroClip::armed(HeroPose::Walk),
        HeroClip::armed(HeroPose::Run),
        HeroClip::armed(HeroPose::Attack),
        HeroClip::unarmed(HeroPose::Idle),
        HeroClip::unarmed(HeroPose::Walk),
        HeroClip::unarmed(HeroPose::Run),
    ];

    const fn armed(pose: HeroPose) -> Self {
        Self { pose, armed: true }
    }

    const fn unarmed(pose: HeroPose) -> Self {
        Self { pose, armed: false }
    }

    fn for_pose(pose: HeroPose, armed: bool) -> Self {
        Self {
            pose,
            armed: armed || pose == HeroPose::Attack,
        }
    }

    fn name(self) -> &'static str {
        match (self.pose, self.armed) {
            (HeroPose::Idle, true) => "idle",
            (HeroPose::Walk, true) => "walk",
            (HeroPose::Run, true) => "run",
            (HeroPose::Attack, _) => "attack",
            (HeroPose::Idle, false) => "unarmed_idle",
            (HeroPose::Walk, false) => "unarmed_walk",
            (HeroPose::Run, false) => "unarmed_run",
        }
    }
}

impl HeroPose {
    fn loops(self) -> bool {
        self != HeroPose::Attack
    }
}

#[derive(Component)]
pub struct HeroModel {
    pub wanted: HeroPose,
    armed: bool,
    current: Option<HeroClip>,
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
    nodes: HashMap<HeroClip, AnimationNodeIndex>,
}

fn load_hero_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(HeroAssets {
        gltf: asset_server.load(HERO_MODEL),
    });
}

pub fn hero_model_bundle(assets: &AssetServer) -> impl Bundle {
    (
        Name::new("HeroModel"),
        HeroModel {
            wanted: HeroPose::Idle,
            armed: true,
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
    let loadout = &simulation.0.player().loadout;
    hero.armed = is_armed(loadout);
    apply_loadout_visibility(&hero.equipment_meshes, loadout, &mut visibilities);
}

fn is_armed(loadout: &Loadout) -> bool {
    loadout.equipped(EquipmentSlot::Weapon).is_some()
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
    mut heroes: Query<&mut HeroModel>,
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
    for mut hero in &mut heroes {
        hero.armed = is_armed(loadout);
        apply_loadout_visibility(&hero.equipment_meshes, loadout, &mut visibilities);
    }
}

fn build_hero_animations(
    mut commands: Commands,
    assets: Res<HeroAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut clips: ResMut<Assets<AnimationClip>>,
) {
    let Some(gltf) = gltfs.get(&assets.gltf) else {
        return;
    };
    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    for hero_clip in HeroClip::ALL {
        let Some(clip) = gltf.named_animations.get(hero_clip.name()) else {
            error!("Hero animation clip '{}' is missing", hero_clip.name());
            continue;
        };
        if let Some(mut animation) = clips.get_mut(clip) {
            add_hero_sound_events(hero_clip.name(), &mut animation);
        }
        nodes.insert(hero_clip, graph.add_clip(clip.clone(), 1.0, graph.root));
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
        let wanted = HeroClip::for_pose(hero.wanted, hero.armed);
        if hero.current == Some(wanted) {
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
        let Some(&node) = animations.nodes.get(&wanted) else {
            continue;
        };
        let animation = transitions.into_inner().play(&mut player, node, POSE_BLEND);
        if hero.wanted.loops() {
            animation.repeat();
        }
        hero.current = Some(wanted);
    }
}
