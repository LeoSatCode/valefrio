use std::time::Duration;

use bevy::animation::AnimationTargetId;
use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{
    DESERTER_GRAB_TICKS, EquipmentSlot, GroundVector, ItemKind, Loadout, PLAYER_GUARD_WALK_SPEED,
    PLAYER_SHOVE_TICKS, PLAYER_SIT_DOWN_TICKS, PLAYER_STAND_UP_TICKS, PLAYER_WALK_SPEED,
    SimulationEvent, TICK_SECONDS, WeaponSwing, heavy_weapon_swing, stride_speed_factor,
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
const FORWARD_STRIDE_PRIORITY: f32 = 1.05;
const STRIDE_DIRECTIONS: usize = 4;
const SWORD_AND_SHIELD_STRIDES: [&str; STRIDE_DIRECTIONS] = [
    "sword_walk",
    "sword_walk_back",
    "sword_strafe_left",
    "sword_strafe_right",
];
const UNARMED_STRIDES: [&str; STRIDE_DIRECTIONS] = [
    "unarmed_walk",
    "unarmed_walk_back",
    "unarmed_strafe_left",
    "unarmed_strafe_right",
];

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_hero_assets).add_systems(
            Update,
            (
                build_hero_animations.run_if(not(resource_exists::<HeroAnimations>)),
                (
                    assign_body_mask_groups,
                    start_recoil,
                    update_hero_pose,
                    blend_walk_directions,
                )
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
    HeavyAttack,
    Guard,
    BlockImpact,
    Grabbed,
    Shove,
    Hit,
    Death,
    SitDown,
    Sit,
    StandUp,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum HeroStance {
    Unarmed,
    GreatSword,
    SwordAndShield,
}

impl HeroStance {
    fn heavy_swing(self) -> Option<WeaponSwing> {
        match self {
            Self::GreatSword => heavy_weapon_swing(ItemKind::GreatSword),
            Self::SwordAndShield => heavy_weapon_swing(ItemKind::ShortSword),
            Self::Unarmed => None,
        }
    }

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
    const ALL: [HeroClip; 24] = [
        HeroClip::new(HeroPose::Idle, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Walk, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Run, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Attack, HeroStance::GreatSword),
        HeroClip::new(HeroPose::HeavyAttack, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Grabbed, HeroStance::GreatSword),
        HeroClip::new(HeroPose::Shove, HeroStance::GreatSword),
        HeroClip::new(HeroPose::HeavyAttack, HeroStance::SwordAndShield),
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
        HeroClip::new(HeroPose::SitDown, HeroStance::Unarmed),
        HeroClip::new(HeroPose::Sit, HeroStance::Unarmed),
        HeroClip::new(HeroPose::StandUp, HeroStance::Unarmed),
    ];

    const fn new(pose: HeroPose, stance: HeroStance) -> Self {
        Self { pose, stance }
    }

    fn for_pose(pose: HeroPose, stance: HeroStance) -> Self {
        let stance = match (pose, stance) {
            (HeroPose::SitDown | HeroPose::Sit | HeroPose::StandUp, _) => HeroStance::Unarmed,
            (HeroPose::Grabbed | HeroPose::Shove, HeroStance::GreatSword) => HeroStance::GreatSword,
            (HeroPose::Attack | HeroPose::HeavyAttack, HeroStance::Unarmed)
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

    fn strides(self) -> Option<[&'static str; STRIDE_DIRECTIONS]> {
        match (self.stance, self.pose) {
            (HeroStance::SwordAndShield, HeroPose::Walk) => Some(SWORD_AND_SHIELD_STRIDES),
            (HeroStance::Unarmed, HeroPose::Walk) => Some(UNARMED_STRIDES),
            _ => None,
        }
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
            (HeroStance::GreatSword, HeroPose::HeavyAttack) => "heavy_attack",
            (HeroStance::GreatSword, HeroPose::Grabbed) => "great_sword_grabbed",
            (HeroStance::GreatSword, HeroPose::Shove) => "great_sword_shove",
            (HeroStance::SwordAndShield | HeroStance::Unarmed, HeroPose::HeavyAttack) => {
                "sword_heavy_attack"
            }
            (HeroStance::Unarmed, HeroPose::Idle) => "unarmed_idle",
            (HeroStance::Unarmed, HeroPose::Walk) => "unarmed_walk",
            (HeroStance::Unarmed, HeroPose::Run) => "unarmed_run",
            (_, HeroPose::Guard) => "sword_block",
            (_, HeroPose::BlockImpact) => "sword_block_impact",
            (_, HeroPose::Grabbed) => "grabbed",
            (_, HeroPose::Shove) => "shove",
            (_, HeroPose::Hit) => "sword_hit",
            (_, HeroPose::Death) => "sword_death",
            (_, HeroPose::SitDown) => "sit_down",
            (_, HeroPose::Sit) => "sit_idle",
            (_, HeroPose::StandUp) => "stand_up",
        }
    }
}

impl HeroPose {
    fn is_attack(self) -> bool {
        matches!(self, HeroPose::Attack | HeroPose::HeavyAttack)
    }

    fn loops(self) -> bool {
        !matches!(
            self,
            HeroPose::Attack
                | HeroPose::HeavyAttack
                | HeroPose::BlockImpact
                | HeroPose::Grabbed
                | HeroPose::Shove
                | HeroPose::Hit
                | HeroPose::Death
                | HeroPose::SitDown
                | HeroPose::StandUp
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
    pub stride: Vec2,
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
    directional_walks: Vec<DirectionalWalk>,
    block_impact_seconds: f32,
    hit_seconds: f32,
    grabbed_speed: f32,
    shove_speed: f32,
    sit_down_speed: f32,
    stand_up_speed: f32,
    heavy_attack_speeds: HashMap<HeroStance, f32>,
}

#[derive(Clone, Copy)]
struct DirectionalWalk {
    blend: AnimationNodeIndex,
    strides: [AnimationNodeIndex; STRIDE_DIRECTIONS],
    durations: [f32; STRIDE_DIRECTIONS],
    speed: f32,
}

impl DirectionalWalk {
    fn add(
        graph: &mut AnimationGraph,
        clips: &Assets<AnimationClip>,
        handles: [Handle<AnimationClip>; STRIDE_DIRECTIONS],
        mask: u64,
        speed: f32,
    ) -> Self {
        let blend = graph.add_blend(1.0, graph.root);
        let durations = handles
            .each_ref()
            .map(|handle| clips.get(handle).map_or(1.0, AnimationClip::duration));
        let strides = handles.map(|handle| graph.add_clip_with_mask(handle, mask, 1.0, blend));
        Self {
            blend,
            strides,
            durations,
            speed,
        }
    }
}

fn own_clips_of(
    names: [&'static str; STRIDE_DIRECTIONS],
    clips: &mut Assets<AnimationClip>,
    own_clip: &mut impl FnMut(&'static str, &mut Assets<AnimationClip>) -> Option<Handle<AnimationClip>>,
) -> Option<[Handle<AnimationClip>; STRIDE_DIRECTIONS]> {
    let handles: Vec<Handle<AnimationClip>> = names
        .into_iter()
        .map(|name| own_clip(name, clips))
        .collect::<Option<_>>()?;
    handles.try_into().ok()
}

fn stride_weights(stride: Vec2) -> [f32; STRIDE_DIRECTIONS] {
    let along = stride.y.abs() * FORWARD_STRIDE_PRIORITY;
    let across = stride.x.abs();
    let total = along + across;
    if total <= f32::EPSILON {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let along = along / total;
    let across = across / total;
    [
        if stride.y >= 0.0 { along } else { 0.0 },
        if stride.y < 0.0 { along } else { 0.0 },
        if stride.x < 0.0 { across } else { 0.0 },
        if stride.x > 0.0 { across } else { 0.0 },
    ]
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
            stride: Vec2::Y,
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
    apply_loadout_visibility(
        &hero.equipment_meshes,
        loadout,
        simulation.0.is_seated(),
        &mut visibilities,
    );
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
    hide_held_items: bool,
    visibilities: &mut Query<&mut Visibility>,
) {
    for (&kind, entities) in equipment_meshes {
        let hidden_by_seat = hide_held_items
            && matches!(kind.slot(), EquipmentSlot::Weapon | EquipmentSlot::OffHand);
        let worn = !hidden_by_seat
            && loadout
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
            SimulationEvent::ItemEquipped { .. }
                | SimulationEvent::SlotUnequipped { .. }
                | SimulationEvent::PlayerSittingDown { .. }
                | SimulationEvent::PlayerSatDown { .. }
                | SimulationEvent::PlayerStoodUp { .. }
        )
    });
    if !changed {
        return;
    }
    let loadout = &simulation.0.player().loadout;
    let hide_held_items = simulation.0.is_seated();
    for mut hero in &mut heroes {
        hero.stance = HeroStance::for_loadout(loadout);
        apply_loadout_visibility(
            &hero.equipment_meshes,
            loadout,
            hide_held_items,
            &mut visibilities,
        );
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
        .chain(SWORD_AND_SHIELD_STRIDES)
        .chain(UNARMED_STRIDES)
        .filter_map(|name| gltf.named_animations.get(name))
        .any(|clip| !clips.contains(clip));
    if clips_still_loading {
        return;
    }
    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    let mut handles = HashMap::new();
    let mut own_clips: HashMap<&str, Handle<AnimationClip>> = HashMap::new();
    let mut own_clip = |name: &'static str, clips: &mut Assets<AnimationClip>| {
        if let Some(clip) = own_clips.get(name) {
            return Some(clip.clone());
        }
        let Some(source) = gltf.named_animations.get(name) else {
            error!("Hero animation clip '{name}' is missing");
            return None;
        };
        let mut animation = clips.get(source).cloned()?;
        add_hero_sound_events(name, &mut animation);
        let clip = clips.add(animation);
        own_clips.insert(name, clip.clone());
        Some(clip)
    };
    let mut directional_walks = Vec::new();
    let mut block_impact_seconds = 0.0;
    let mut hit_seconds = 0.0;
    let mut grabbed_speed = 1.0;
    let mut shove_speed = 1.0;
    let mut sit_down_speed = 1.0;
    let mut stand_up_speed = 1.0;
    let mut heavy_attack_speeds = HashMap::new();
    for hero_clip in HeroClip::ALL {
        let name = hero_clip.name();
        let Some(clip) = own_clip(name, &mut clips) else {
            continue;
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
                HeroPose::SitDown => {
                    sit_down_speed =
                        animation.duration() / (PLAYER_SIT_DOWN_TICKS as f32 * TICK_SECONDS);
                }
                HeroPose::StandUp => {
                    stand_up_speed =
                        animation.duration() / (PLAYER_STAND_UP_TICKS as f32 * TICK_SECONDS);
                }
                HeroPose::HeavyAttack => {
                    if let Some(swing) = hero_clip.stance.heavy_swing() {
                        heavy_attack_speeds.insert(
                            hero_clip.stance,
                            animation.duration() / (swing.duration_ticks as f32 * TICK_SECONDS),
                        );
                    }
                }
                _ => {}
            }
        }
        handles.insert(hero_clip, clip.clone());
        let stride_clips = hero_clip
            .strides()
            .and_then(|names| own_clips_of(names, &mut clips, &mut own_clip));
        let node = match stride_clips {
            Some(stride_clips) => {
                let walk = DirectionalWalk::add(&mut graph, &clips, stride_clips, 0, 1.0);
                directional_walks.push(walk);
                walk.blend
            }
            None => graph.add_clip(clip.clone(), 1.0, graph.root),
        };
        nodes.insert(hero_clip, node);
    }
    let Some(guard_stride_clips) =
        own_clips_of(SWORD_AND_SHIELD_STRIDES, &mut clips, &mut own_clip)
    else {
        return;
    };
    let guarding_legs = DirectionalWalk::add(
        &mut graph,
        &clips,
        guard_stride_clips,
        1 << UPPER_BODY_GROUP,
        GUARD_WALK_ANIMATION_SPEED,
    );
    directional_walks.push(guarding_legs);
    let named = |name: &str| {
        gltf.named_animations.get(name).cloned().unwrap_or_else(|| {
            error!("Hero animation clip '{name}' is missing");
            Handle::default()
        })
    };
    let root = graph.root;
    let layers = BodyLayers {
        walking_legs: guarding_legs.blend,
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
        directional_walks,
        block_impact_seconds,
        hit_seconds,
        grabbed_speed,
        shove_speed,
        sit_down_speed,
        stand_up_speed,
        heavy_attack_speeds,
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
    if !hero.wanted.is_attack() && (recoil.is_some() || hero.guarding) && moving {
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
        HeroPose::Attack
            | HeroPose::HeavyAttack
            | HeroPose::Grabbed
            | HeroPose::Shove
            | HeroPose::Death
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
            HeroPose::SitDown => animations.sit_down_speed,
            HeroPose::StandUp => animations.stand_up_speed,
            HeroPose::HeavyAttack => animations
                .heavy_attack_speeds
                .get(&hero.stance)
                .copied()
                .unwrap_or(1.0),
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

fn blend_walk_directions(
    animations: Res<HeroAnimations>,
    heroes: Query<&HeroModel>,
    mut rigs: Query<&mut AnimationPlayer>,
) {
    for hero in &heroes {
        let Some(mut player) = hero.rig.and_then(|rig| rigs.get_mut(rig).ok()) else {
            continue;
        };
        let weights = stride_weights(hero.stride);
        let stride_speed = stride_speed_factor(
            GroundVector::new(0.0, 1.0),
            GroundVector::new(hero.stride.x, hero.stride.y),
        );
        for walk in &animations.directional_walks {
            let presence = player
                .animation(walk.blend)
                .map(|animation| animation.weight());
            let Some(presence) = presence else {
                for node in walk.strides {
                    player.stop(node);
                }
                continue;
            };
            let cycle_speed = walk.speed * stride_speed / walk.durations[0];
            let phase = player
                .animation(walk.strides[0])
                .map_or(0.0, |forward| forward.seek_time() / walk.durations[0]);
            for (index, node) in walk.strides.into_iter().enumerate() {
                let duration = walk.durations[index];
                let fresh = player.animation(node).is_none();
                let animation = player.play(node);
                if fresh {
                    animation.repeat().set_seek_time(phase * duration);
                }
                animation
                    .set_speed(cycle_speed * duration)
                    .set_weight(presence * weights[index]);
            }
        }
    }
}
