use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{EquipmentSlot, ItemKind, Loadout, SimulationEvent};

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
enum HeroStance {
    Unarmed,
    GreatSword,
    SwordAndShield,
}

impl HeroStance {
    fn for_loadout(loadout: &Loadout) -> Self {
        match loadout
            .equipped(EquipmentSlot::Weapon)
            .map(|item| item.kind)
        {
            None => Self::Unarmed,
            Some(ItemKind::GreatSword) => Self::GreatSword,
            Some(_) => Self::SwordAndShield,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct HeroClip {
    pose: HeroPose,
    stance: HeroStance,
}

impl HeroClip {
    const ALL: [HeroClip; 11] = [
        HeroClip::new(HeroPose::Idle, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Walk, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Run, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Attack, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Idle, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Walk, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Run, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Attack, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Idle, HeroStance::Unarmed),
        HeroClip::new(HeroPose::Walk, HeroStance::Unarmed),
        HeroClip::new(HeroPose::Run, HeroStance::Unarmed),
    ];

    const fn new(pose: HeroPose, stance: HeroStance) -> Self {
        Self { pose, stance }
    }

    fn for_pose(pose: HeroPose, stance: HeroStance) -> Self {
        let stance = match (pose, stance) {
            (HeroPose::Attack, HeroStance::Unarmed) => HeroStance::SwordAndShield,
            _ => stance,
        };
        Self { pose, stance }
    }

    fn name(self) -> &'static str {
        match (self.stance, self.pose) {
            (HeroStance::GreatSword, HeroPose::Idle) => "idle",
            (HeroStance::GreatSword, HeroPose::Walk) => "walk",
            (HeroStance::GreatSword, HeroPose::Run) => "run",
            (HeroStance::GreatSword, HeroPose::Attack) => "attack",
            (HeroStance::SwordAndShield, HeroPose::Idle) => "sword_idle",
            (HeroStance::SwordAndShield, HeroPose::Walk) => "sword_walk",
            (HeroStance::SwordAndShield, HeroPose::Run) => "sword_run",
            (HeroStance::SwordAndShield | HeroStance::Unarmed, HeroPose::Attack) => "sword_attack",
            (HeroStance::Unarmed, HeroPose::Idle) => "unarmed_idle",
            (HeroStance::Unarmed, HeroPose::Walk) => "unarmed_walk",
            (HeroStance::Unarmed, HeroPose::Run) => "unarmed_run",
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
    stance: HeroStance,
    current: Option<HeroClip>,
    rig: Option<Entity>,
    equipment_meshes: HashMap<ItemKind, Vec<Entity>>,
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
            stance: HeroStance::Unarmed,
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
            && let Some(kind) = item_for_mesh_name(name.as_str())
        {
            hero.equipment_meshes
                .entry(kind)
                .or_default()
                .push(descendant);
        }
    }
    let loadout = &simulation.0.player().loadout;
    hero.stance = HeroStance::for_loadout(loadout);
    apply_loadout_visibility(&hero.equipment_meshes, loadout, &mut visibilities);
}

fn item_for_mesh_name(name: &str) -> Option<ItemKind> {
    match name {
        "Torso" => Some(ItemKind::RustyTorso),
        "Shoulder" => Some(ItemKind::RustyShoulders),
        "Gloves" => Some(ItemKind::RustyGloves),
        "Legs" => Some(ItemKind::OldPants),
        "Boots" => Some(ItemKind::RustyBoots),
        "GreatSword" => Some(ItemKind::GreatSword),
        "ShortSword" => Some(ItemKind::ShortSword),
        "BrokenShield" => Some(ItemKind::CrackedShield),
        _ => None,
    }
}

fn apply_loadout_visibility(
    equipment_meshes: &HashMap<ItemKind, Vec<Entity>>,
    loadout: &Loadout,
    visibilities: &mut Query<&mut Visibility>,
) {
    for (&kind, entities) in equipment_meshes {
        let worn = loadout
            .equipped(kind.slot())
            .is_some_and(|item| item.kind == kind);
        let target = if worn {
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
        hero.stance = HeroStance::for_loadout(loadout);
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
        let wanted = HeroClip::for_pose(hero.wanted, hero.stance);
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
