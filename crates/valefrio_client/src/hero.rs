use std::time::Duration;

use bevy::animation::AnimationTargetId;
use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{
    DESERTER_GRAB_TICKS, EquipmentSlot, ItemKind, Loadout, PLAYER_GUARD_WALK_SPEED,
    PLAYER_SHOVE_TICKS, PLAYER_WALK_SPEED, SimulationEvent, TICK_SECONDS,
};

use crate::hero_sounds::add_hero_sound_events;
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};

const HERO_MODEL: &str = "models/hero.glb";
const HERO_SCALE: f32 = 0.46;
const POSE_BLEND: Duration = Duration::from_millis(180);
const UPPER_BODY_BLEND_SECONDS: f32 = 0.18;
const UPPER_BODY_ROOT_BONE: &str = "mixamorig:Spine";
const UPPER_BODY_GROUP: u32 = 0;
const LOWER_BODY_GROUP: u32 = 1;
const GUARDING_UPPER_BODY_CLIP: &str = "sword_block_upper";
const RECOILING_UPPER_BODY_CLIP: &str = "sword_block_impact_upper";
const GUARD_WALK_ANIMATION_SPEED: f32 = PLAYER_GUARD_WALK_SPEED / PLAYER_WALK_SPEED;

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_hero_assets).add_systems(
            Update,
            (
                build_hero_animations.run_if(not(resource_exists::<HeroAnimations>)),
                (assign_body_mask_groups, start_recoil, update_hero_pose)
                    .chain()
                    .run_if(resource_exists::<HeroAnimations>),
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
    Guard,
    BlockImpact,
    Grabbed,
    Shove,
    Hit,
    Death,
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
    const ALL: [HeroClip; 17] = [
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
        HeroClip::new(HeroPose::Guard, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::BlockImpact, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Grabbed, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Shove, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Hit, HeroStance::SwordAndShield),
        HeroClip::new(HeroPose::Death, HeroStance::SwordAndShield),
    ];

    const fn new(pose: HeroPose, stance: HeroStance) -> Self {
        Self { pose, stance }
    }

    fn for_pose(pose: HeroPose, stance: HeroStance) -> Self {
        let stance = match (pose, stance) {
            (HeroPose::Attack, HeroStance::Unarmed)
            | (
                HeroPose::Guard
                | HeroPose::BlockImpact
                | HeroPose::Grabbed
                | HeroPose::Shove
                | HeroPose::Hit
                | HeroPose::Death,
                _,
            ) => HeroStance::SwordAndShield,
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
            (_, HeroPose::Guard) => "sword_block",
            (_, HeroPose::BlockImpact) => "sword_block_impact",
            (_, HeroPose::Grabbed) => "grabbed",
            (_, HeroPose::Shove) => "shove",
            (_, HeroPose::Hit) => "sword_hit",
            (_, HeroPose::Death) => "sword_death",
        }
    }
}

impl HeroPose {
    fn loops(self) -> bool {
        !matches!(
            self,
            HeroPose::Attack
                | HeroPose::BlockImpact
                | HeroPose::Grabbed
                | HeroPose::Shove
                | HeroPose::Hit
                | HeroPose::Death
        )
    }
}

#[derive(Clone, Copy)]
struct Recoil {
    pose: HeroPose,
    seconds_left: f32,
}

#[derive(Component)]
pub struct HeroModel {
    pub wanted: HeroPose,
    pub guarding: bool,
    recoil: Option<Recoil>,
    restart_recoil: bool,
    body_masks_assigned: bool,
    stance: HeroStance,
    current: Option<AnimationNodeIndex>,
    upper_body: Option<AnimationNodeIndex>,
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
    layers: BodyLayers,
    block_impact_seconds: f32,
    hit_seconds: f32,
    grabbed_speed: f32,
    shove_speed: f32,
}

#[derive(Clone, Copy)]
struct BodyLayers {
    walking_legs: AnimationNodeIndex,
    guarding_upper_body: AnimationNodeIndex,
    recoiling_upper_body: AnimationNodeIndex,
    hit_upper_body: AnimationNodeIndex,
}

impl BodyLayers {
    fn upper_body_nodes(self) -> [AnimationNodeIndex; 3] {
        [
            self.guarding_upper_body,
            self.recoiling_upper_body,
            self.hit_upper_body,
        ]
    }
}

struct PosePlan {
    main: AnimationNodeIndex,
    main_loops: bool,
    main_speed: f32,
    upper_body: Option<AnimationNodeIndex>,
    upper_body_loops: bool,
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
            guarding: false,
            recoil: None,
            restart_recoil: false,
            body_masks_assigned: false,
            stance: HeroStance::Unarmed,
            current: None,
            upper_body: None,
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
    let clips_still_loading = HeroClip::ALL
        .iter()
        .map(|hero_clip| hero_clip.name())
        .chain([GUARDING_UPPER_BODY_CLIP, RECOILING_UPPER_BODY_CLIP])
        .filter_map(|name| gltf.named_animations.get(name))
        .any(|clip| !clips.contains(clip));
    if clips_still_loading {
        return;
    }
    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    let mut handles = HashMap::new();
    let mut own_clips: HashMap<&str, Handle<AnimationClip>> = HashMap::new();
    let mut block_impact_seconds = 0.0;
    let mut hit_seconds = 0.0;
    let mut grabbed_speed = 1.0;
    let mut shove_speed = 1.0;
    for hero_clip in HeroClip::ALL {
        let name = hero_clip.name();
        let Some(source) = gltf.named_animations.get(name) else {
            error!("Hero animation clip '{name}' is missing");
            continue;
        };
        let clip = match own_clips.get(name) {
            Some(clip) => clip.clone(),
            None => {
                let Some(mut animation) = clips.get(source).cloned() else {
                    continue;
                };
                add_hero_sound_events(name, &mut animation);
                let clip = clips.add(animation);
                own_clips.insert(name, clip.clone());
                clip
            }
        };
        if let Some(animation) = clips.get(&clip) {
            match hero_clip.pose {
                HeroPose::BlockImpact => block_impact_seconds = animation.duration(),
                HeroPose::Hit => hit_seconds = animation.duration(),
                HeroPose::Grabbed => {
                    grabbed_speed =
                        animation.duration() / (DESERTER_GRAB_TICKS as f32 * TICK_SECONDS);
                }
                HeroPose::Shove => {
                    shove_speed = animation.duration() / (PLAYER_SHOVE_TICKS as f32 * TICK_SECONDS);
                }
                _ => {}
            }
        }
        nodes.insert(hero_clip, graph.add_clip(clip.clone(), 1.0, graph.root));
        handles.insert(hero_clip, clip.clone());
    }
    let walk = handles[&HeroClip::new(HeroPose::Walk, HeroStance::SwordAndShield)].clone();
    let named = |name: &str| {
        gltf.named_animations.get(name).cloned().unwrap_or_else(|| {
            error!("Hero animation clip '{name}' is missing");
            Handle::default()
        })
    };
    let root = graph.root;
    let layers = BodyLayers {
        walking_legs: graph.add_clip_with_mask(walk, 1 << UPPER_BODY_GROUP, 1.0, root),
        guarding_upper_body: graph.add_clip_with_mask(
            named(GUARDING_UPPER_BODY_CLIP),
            1 << LOWER_BODY_GROUP,
            1.0,
            root,
        ),
        recoiling_upper_body: graph.add_clip_with_mask(
            named(RECOILING_UPPER_BODY_CLIP),
            1 << LOWER_BODY_GROUP,
            1.0,
            root,
        ),
        hit_upper_body: graph.add_clip_with_mask(
            handles[&HeroClip::new(HeroPose::Hit, HeroStance::SwordAndShield)].clone(),
            1 << LOWER_BODY_GROUP,
            1.0,
            root,
        ),
    };
    commands.insert_resource(HeroAnimations {
        graph: graphs.add(graph),
        nodes,
        layers,
        block_impact_seconds,
        hit_seconds,
        grabbed_speed,
        shove_speed,
    });
}

fn start_recoil(
    time: Res<Time>,
    animations: Res<HeroAnimations>,
    mut outputs: MessageReader<SimulationOutput>,
    mut heroes: Query<&mut HeroModel>,
) {
    let mut blocked = false;
    let mut wounded = false;
    let mut held = false;
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::PlayerBlocked { .. } => blocked = true,
            SimulationEvent::PlayerDamaged { health, .. } => wounded |= health > 0,
            SimulationEvent::PlayerGrabbed { .. }
            | SimulationEvent::PlayerBitten { .. }
            | SimulationEvent::PlayerDied => held = true,
            _ => {}
        }
    }
    let started = if blocked {
        Some(Recoil {
            pose: HeroPose::BlockImpact,
            seconds_left: animations.block_impact_seconds,
        })
    } else if wounded && !held {
        Some(Recoil {
            pose: HeroPose::Hit,
            seconds_left: animations.hit_seconds,
        })
    } else {
        None
    };
    for mut hero in &mut heroes {
        if let Some(recoil) = hero.recoil.as_mut() {
            recoil.seconds_left -= time.delta_secs();
        }
        if hero.recoil.is_some_and(|recoil| recoil.seconds_left <= 0.0) {
            hero.recoil = None;
        }
        if held {
            hero.recoil = None;
        }
        if started.is_some() {
            hero.recoil = started;
            hero.restart_recoil = true;
        }
    }
}

fn assign_body_mask_groups(
    animations: Res<HeroAnimations>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut heroes: Query<&mut HeroModel>,
    children: Query<&Children>,
    bones: Query<(&AnimationTargetId, &Name)>,
) {
    for mut hero in &mut heroes {
        let Some(rig) = hero.rig else {
            continue;
        };
        if hero.body_masks_assigned {
            continue;
        }
        let Some(mut graph) = graphs.get_mut(&animations.graph) else {
            continue;
        };
        assign_bone_groups(rig, false, &mut graph, &children, &bones);
        hero.body_masks_assigned = true;
    }
}

fn assign_bone_groups(
    entity: Entity,
    inside_upper_body: bool,
    graph: &mut AnimationGraph,
    children: &Query<&Children>,
    bones: &Query<(&AnimationTargetId, &Name)>,
) {
    let mut upper_body = inside_upper_body;
    if let Ok((&target, name)) = bones.get(entity) {
        upper_body |= name.as_str() == UPPER_BODY_ROOT_BONE;
        let group = if upper_body {
            UPPER_BODY_GROUP
        } else {
            LOWER_BODY_GROUP
        };
        graph.add_target_to_mask_group(target, group);
    }
    for child in children.get(entity).into_iter().flatten() {
        assign_bone_groups(*child, upper_body, graph, children, bones);
    }
}

fn plan_pose(hero: &HeroModel, animations: &HeroAnimations) -> Option<PosePlan> {
    let recoil = hero.recoil.map(|recoil| recoil.pose);
    let moving = matches!(hero.wanted, HeroPose::Walk | HeroPose::Run);
    if hero.wanted != HeroPose::Attack && (recoil.is_some() || hero.guarding) && moving {
        let layers = animations.layers;
        return Some(PosePlan {
            main: layers.walking_legs,
            main_loops: true,
            main_speed: GUARD_WALK_ANIMATION_SPEED,
            upper_body: Some(match recoil {
                Some(HeroPose::Hit) => layers.hit_upper_body,
                Some(_) => layers.recoiling_upper_body,
                None => layers.guarding_upper_body,
            }),
            upper_body_loops: recoil.is_none(),
        });
    }
    let pose = if matches!(
        hero.wanted,
        HeroPose::Attack | HeroPose::Grabbed | HeroPose::Shove | HeroPose::Death
    ) {
        hero.wanted
    } else if let Some(recoil) = recoil {
        recoil
    } else if hero.guarding {
        HeroPose::Guard
    } else {
        hero.wanted
    };
    let main = *animations
        .nodes
        .get(&HeroClip::for_pose(pose, hero.stance))?;
    Some(PosePlan {
        main,
        main_loops: pose.loops(),
        main_speed: match pose {
            HeroPose::Grabbed => animations.grabbed_speed,
            HeroPose::Shove => animations.shove_speed,
            _ => 1.0,
        },
        upper_body: None,
        upper_body_loops: false,
    })
}

fn update_hero_pose(
    mut commands: Commands,
    time: Res<Time>,
    animations: Res<HeroAnimations>,
    mut heroes: Query<&mut HeroModel>,
    mut rigs: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
) {
    for mut hero in &mut heroes {
        let Some(rig) = hero.rig else {
            continue;
        };
        let Ok((mut player, transitions)) = rigs.get_mut(rig) else {
            continue;
        };
        let Some(mut transitions) = transitions else {
            commands.entity(rig).insert((
                AnimationGraphHandle(animations.graph.clone()),
                AnimationTransitions::new(),
            ));
            continue;
        };
        let Some(plan) = plan_pose(&hero, &animations) else {
            continue;
        };
        if std::mem::take(&mut hero.restart_recoil) {
            if plan.upper_body.is_some() {
                hero.upper_body = None;
            } else {
                hero.current = None;
            }
        }
        if hero.current != Some(plan.main) {
            let animation = transitions.play(&mut player, plan.main, POSE_BLEND);
            animation.set_speed(plan.main_speed);
            if plan.main_loops {
                animation.repeat();
            }
            hero.current = Some(plan.main);
        }
        if hero.upper_body != plan.upper_body {
            if let Some(node) = plan.upper_body {
                let fresh = player.animation(node).is_none();
                let animation = player.start(node);
                if fresh {
                    animation.set_weight(0.0);
                }
                if plan.upper_body_loops {
                    animation.repeat();
                }
            }
            hero.upper_body = plan.upper_body;
        }
        fade_upper_body_layers(
            &mut player,
            animations.layers,
            hero.upper_body,
            time.delta_secs(),
        );
    }
}

fn fade_upper_body_layers(
    player: &mut AnimationPlayer,
    layers: BodyLayers,
    active: Option<AnimationNodeIndex>,
    delta_seconds: f32,
) {
    let step = delta_seconds / UPPER_BODY_BLEND_SECONDS;
    for node in layers.upper_body_nodes() {
        let Some(animation) = player.animation_mut(node) else {
            continue;
        };
        let target = if active == Some(node) { 1.0 } else { 0.0 };
        let weight = animation.weight().move_towards(target, step);
        animation.set_weight(weight);
        if weight == 0.0 && target == 0.0 {
            player.stop(node);
        }
    }
}
