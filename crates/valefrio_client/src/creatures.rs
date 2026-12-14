use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{
    Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_CROUCH_TICKS,
    DESERTER_DESPERATE_SPEED, DESERTER_DISARM_TICKS, DESERTER_FLINCH_TICKS, DESERTER_GRAB_TICKS,
    DESERTER_GUARD_BROKEN_TICKS, DESERTER_GUARD_WALK_SPEED, DESERTER_LUNGE_TICKS,
    DESERTER_RECOVERY_TICKS, DESERTER_SHOVED_TICKS, DESERTER_STUMBLE_TICKS, DESERTER_WINDUP_TICKS,
    GroundVector, SimulationEvent, TICK_SECONDS,
};

use crate::arena::facing_rotation;
use crate::creature_sight::{SightFade, SightGlow, own_fade_materials};
use crate::creature_sounds::{LurkerGait, add_lurker_step_events};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};

const LURKER_MODEL: &str = "models/creatures/the_thing.glb";
const LURKER_IDLE_CLIP: &str = "lurk_idle";
const LURKER_CRAWL_CLIP: &str = "crawl";
const LURKER_DASH_CLIP: &str = "dash";
const LURKER_SCALE: f32 = 1.4;
const LURKER_CRAWL_CLIP_SPEED: f32 = 0.6 * LURKER_SCALE / (40.0 / 24.0);
const LURKER_DASH_CLIP_SPEED: f32 = 2.676 * LURKER_SCALE;
const LURKER_DASH_THRESHOLD: f32 = 1.5;
const DESERTER_MODEL: &str = "models/creatures/deserter.glb";
const DESERTER_IDLE_CLIP: &str = "idle";
const DESERTER_WALK_CLIP: &str = "walk";
const DESERTER_ATTACK_CLIP: &str = "attack";
const DESERTER_IMPACT_CLIP: &str = "impact";
const DESERTER_DEATH_CLIP: &str = "death";
const DESERTER_WINDED_CLIP: &str = "winded";
const DESERTER_SCREAM_CLIP: &str = "scream";
const DESERTER_LUNGE_CLIP: &str = "lunge";
const DESERTER_BITE_CLIP: &str = "bite";
const DESERTER_SHOVED_CLIP: &str = "shoved";
const DESERTER_BLOCK_CLIP: &str = "block";
const DESERTER_BLOCK_IMPACT_CLIP: &str = "block_impact";
const DESERTER_BLOCK_IMPACT_SECONDS: f32 = 0.6;
const DESERTER_BLOCK_IMPACT_BLEND: Duration = Duration::from_millis(50);
const DESERTER_CLIP_FRAMES_PER_SECOND: f32 = 30.0;
const DESERTER_SCREAM_END_FRAME: f32 = 64.0;
const DESERTER_LUNGE_LEAP_FRAME: f32 = 22.0;
const DESERTER_LUNGE_LAND_FRAME: f32 = 46.0;
const DESERTER_LUNGE_RISEN_FRAME: f32 = 88.0;
const DESERTER_BITE_START_FRAME: f32 = 28.0;
const DESERTER_BITE_END_FRAME: f32 = 82.0;
const DESERTER_SHOVED_LAST_FRAME: f32 = 54.0;
const DESERTER_WALK_CLIP_SPEED: f32 = 1.42;
const DESERTER_ATTACK_CUT_SECONDS: f32 = 1.0;
const DESERTER_ATTACK_CLIP_SECONDS: f32 = 2.333;
const DESERTER_IMPACT_CLIP_SECONDS: f32 = 1.0;
const DESERTER_SCALE: f32 = 1.0;
const DESERTER_POSE_BLEND: Duration = Duration::from_millis(150);
const DESERTER_WINDED_BLEND: Duration = Duration::from_millis(450);
const FOLLOW_SHARPNESS: f32 = 25.0;
const LURKER_GLOW_COLOR: Color = Color::srgb(0.55, 0.68, 1.0);
const LURKER_GLOW_INTENSITY: f32 = 60_000.0;
const LURKER_GLOW_RANGE: f32 = 4.0;
const LURKER_GLOW_OFFSET: Vec3 = Vec3::new(0.0, 1.2, 0.3);

pub struct CreaturesPlugin;

impl Plugin for CreaturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_creature_assets, spawn_initial_creatures))
            .add_systems(
                Update,
                spawn_initial_creatures
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(
                Update,
                (
                    build_creature_animations.run_if(not(resource_exists::<CreatureAnimations>)),
                    (
                        apply_creature_events,
                        follow_creature_targets,
                        play_creature_animations,
                    )
                        .chain()
                        .run_if(resource_exists::<CreatureAnimations>),
                ),
            );
    }
}

#[derive(Resource)]
struct CreatureAssets {
    lurker: Handle<Gltf>,
    deserter: Handle<Gltf>,
}

#[derive(Resource)]
struct CreatureAnimations {
    lurker: LurkerAnimations,
    deserter: DeserterAnimations,
}

struct LurkerAnimations {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    crawl: AnimationNodeIndex,
    dash: AnimationNodeIndex,
}

struct DeserterAnimations {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    attack: AnimationNodeIndex,
    impact: AnimationNodeIndex,
    death: AnimationNodeIndex,
    winded: AnimationNodeIndex,
    scream: AnimationNodeIndex,
    lunge: AnimationNodeIndex,
    bite: AnimationNodeIndex,
    shoved: AnimationNodeIndex,
    block: AnimationNodeIndex,
    block_impact: AnimationNodeIndex,
}

#[derive(Clone, Copy, PartialEq)]
enum CreaturePose {
    Idle,
    Crawling { speed: f32 },
    Acting(CreatureAction),
    BlockImpact,
    Dying,
}

#[derive(Component)]
pub(crate) struct CreatureModel {
    pub(crate) id: CreatureId,
    pub(crate) kind: CreatureKind,
    desperate: bool,
    rig: Option<Entity>,
    target_position: Vec3,
    target_rotation: Quat,
    pose: CreaturePose,
    playing: Option<CreaturePose>,
    block_recoil_seconds: f32,
    restart_block_recoil: bool,
}

fn load_creature_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(CreatureAssets {
        lurker: asset_server.load(LURKER_MODEL),
        deserter: asset_server.load(DESERTER_MODEL),
    });
}

fn spawn_initial_creatures(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
) {
    for creature in simulation.0.creatures() {
        spawn_creature_model(&mut commands, &asset_server, creature);
    }
}

fn spawn_creature_model(commands: &mut Commands, asset_server: &AssetServer, creature: &Creature) {
    let model = match creature.kind {
        CreatureKind::Lurker => LURKER_MODEL,
        CreatureKind::Deserter => DESERTER_MODEL,
    };
    let position = ground_point(creature.position);
    let rotation = facing_rotation(creature.facing);
    let mut model = commands.spawn((
        Name::new(format!("Creature{}", creature.id.0)),
        SessionEntity,
        CreatureModel {
            id: creature.id,
            kind: creature.kind,
            desperate: false,
            rig: None,
            target_position: position,
            target_rotation: rotation,
            pose: CreaturePose::Idle,
            playing: None,
            block_recoil_seconds: 0.0,
            restart_block_recoil: false,
        },
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model))),
        SightFade::out_of_sight(),
        Visibility::Hidden,
        Transform::from_translation(position)
            .with_rotation(rotation)
            .with_scale(Vec3::splat(creature_scale(creature.kind))),
    ));
    model.observe(find_creature_rig).observe(own_fade_materials);
    if creature.kind == CreatureKind::Lurker {
        model.with_child((
            SightGlow {
                intensity: LURKER_GLOW_INTENSITY,
            },
            PointLight {
                color: LURKER_GLOW_COLOR,
                intensity: 0.0,
                range: LURKER_GLOW_RANGE,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(LURKER_GLOW_OFFSET),
        ));
    }
}

fn creature_scale(kind: CreatureKind) -> f32 {
    match kind {
        CreatureKind::Lurker => LURKER_SCALE,
        CreatureKind::Deserter => DESERTER_SCALE,
    }
}

fn ground_point(position: GroundVector) -> Vec3 {
    Vec3::new(position.x, 0.0, position.z)
}

fn find_creature_rig(
    ready: On<WorldInstanceReady>,
    mut creatures: Query<&mut CreatureModel>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
) {
    let creature_entity = ready.event_target();
    let Ok(mut creature) = creatures.get_mut(creature_entity) else {
        return;
    };
    creature.rig = children
        .iter_descendants(creature_entity)
        .find(|descendant| players.contains(*descendant));
}

fn named_clip(gltf: &Gltf, model: &str, name: &str) -> Option<Handle<AnimationClip>> {
    let clip = gltf.named_animations.get(name).cloned();
    if clip.is_none() {
        error!("Animation clip '{name}' is missing from {model}");
    }
    clip
}

fn build_creature_animations(
    mut commands: Commands,
    assets: Res<CreatureAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut clips: ResMut<Assets<AnimationClip>>,
) {
    let (Some(lurker), Some(deserter)) = (gltfs.get(&assets.lurker), gltfs.get(&assets.deserter))
    else {
        return;
    };
    let (Some(idle), Some(crawl), Some(dash)) = (
        named_clip(lurker, LURKER_MODEL, LURKER_IDLE_CLIP),
        named_clip(lurker, LURKER_MODEL, LURKER_CRAWL_CLIP),
        named_clip(lurker, LURKER_MODEL, LURKER_DASH_CLIP),
    ) else {
        return;
    };
    let deserter_clip = |name: &str| named_clip(deserter, DESERTER_MODEL, name);
    let (
        Some(deserter_idle),
        Some(deserter_walk),
        Some(deserter_attack),
        Some(deserter_impact),
        Some(deserter_death),
        Some(deserter_winded),
        Some(deserter_scream),
        Some(deserter_lunge),
        Some(deserter_bite),
        Some(deserter_shoved),
        Some(deserter_block),
        Some(deserter_block_impact),
    ) = (
        deserter_clip(DESERTER_IDLE_CLIP),
        deserter_clip(DESERTER_WALK_CLIP),
        deserter_clip(DESERTER_ATTACK_CLIP),
        deserter_clip(DESERTER_IMPACT_CLIP),
        deserter_clip(DESERTER_DEATH_CLIP),
        deserter_clip(DESERTER_WINDED_CLIP),
        deserter_clip(DESERTER_SCREAM_CLIP),
        deserter_clip(DESERTER_LUNGE_CLIP),
        deserter_clip(DESERTER_BITE_CLIP),
        deserter_clip(DESERTER_SHOVED_CLIP),
        deserter_clip(DESERTER_BLOCK_CLIP),
        deserter_clip(DESERTER_BLOCK_IMPACT_CLIP),
    )
    else {
        return;
    };
    let (Some(mut crawl_steps), Some(mut dash_steps)) =
        (clips.get(&crawl).cloned(), clips.get(&dash).cloned())
    else {
        return;
    };
    add_lurker_step_events(LurkerGait::Crawl, &mut crawl_steps);
    add_lurker_step_events(LurkerGait::Dash, &mut dash_steps);
    let crawl = clips.add(crawl_steps);
    let dash = clips.add(dash_steps);
    let (lurker_graph, lurker_nodes) = AnimationGraph::from_clips([idle, crawl, dash]);
    let (deserter_graph, deserter_nodes) = AnimationGraph::from_clips([
        deserter_idle,
        deserter_walk,
        deserter_attack,
        deserter_impact,
        deserter_death,
        deserter_winded,
        deserter_scream,
        deserter_lunge,
        deserter_bite,
        deserter_shoved,
        deserter_block,
        deserter_block_impact,
    ]);
    commands.insert_resource(CreatureAnimations {
        lurker: LurkerAnimations {
            graph: graphs.add(lurker_graph),
            idle: lurker_nodes[0],
            crawl: lurker_nodes[1],
            dash: lurker_nodes[2],
        },
        deserter: DeserterAnimations {
            graph: graphs.add(deserter_graph),
            idle: deserter_nodes[0],
            walk: deserter_nodes[1],
            attack: deserter_nodes[2],
            impact: deserter_nodes[3],
            death: deserter_nodes[4],
            winded: deserter_nodes[5],
            scream: deserter_nodes[6],
            lunge: deserter_nodes[7],
            bite: deserter_nodes[8],
            shoved: deserter_nodes[9],
            block: deserter_nodes[10],
            block_impact: deserter_nodes[11],
        },
    });
}

fn apply_creature_events(
    mut commands: Commands,
    mut events: MessageReader<SimulationOutput>,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
    mut creatures: Query<(Entity, &mut CreatureModel)>,
) {
    for SimulationOutput(event) in events.read() {
        match *event {
            SimulationEvent::CreatureAppeared {
                creature_id,
                kind,
                position,
                facing,
                hidden: false,
            } => {
                let creature = Creature {
                    facing,
                    ..Creature::new(creature_id, kind, position)
                };
                spawn_creature_model(&mut commands, &asset_server, &creature);
            }
            SimulationEvent::CreatureMoved {
                creature_id,
                position,
                facing,
                speed,
            } => {
                if let Some((_, mut creature)) = creatures
                    .iter_mut()
                    .find(|(_, creature)| creature.id == creature_id)
                {
                    creature.target_position = ground_point(position);
                    creature.target_rotation = facing_rotation(facing);
                    if creature.kind == CreatureKind::Deserter {
                        continue;
                    }
                    creature.pose = if speed > 0.0 {
                        CreaturePose::Crawling { speed }
                    } else {
                        CreaturePose::Idle
                    };
                }
            }
            SimulationEvent::CreatureBlocked { creature_id, .. } => {
                for (_, mut creature) in &mut creatures {
                    if creature.id == creature_id {
                        creature.block_recoil_seconds = DESERTER_BLOCK_IMPACT_SECONDS;
                        creature.restart_block_recoil = true;
                    }
                }
            }
            SimulationEvent::CreatureActionChanged {
                creature_id,
                action,
            } => {
                for (_, mut creature) in &mut creatures {
                    if creature.id == creature_id {
                        creature.pose = CreaturePose::Acting(action);
                        if action != CreatureAction::Guard {
                            creature.block_recoil_seconds = 0.0;
                            creature.restart_block_recoil = false;
                        }
                        creature.desperate = simulation
                            .0
                            .fighter(creature_id)
                            .is_some_and(|fighter| fighter.desperate);
                    }
                }
            }
            SimulationEvent::CreatureDied { creature_id, .. } => {
                for (_, mut creature) in &mut creatures {
                    if creature.id == creature_id {
                        creature.pose = CreaturePose::Dying;
                        creature.block_recoil_seconds = 0.0;
                        creature.restart_block_recoil = false;
                    }
                }
            }
            SimulationEvent::CreatureVanished { creature_id } => {
                for (entity, creature) in &creatures {
                    if creature.id == creature_id {
                        commands.entity(entity).despawn();
                    }
                }
            }
            _ => {}
        }
    }
}

fn follow_creature_targets(
    time: Res<Time>,
    mut creatures: Query<(&CreatureModel, &mut Transform)>,
) {
    let blend = 1.0 - (-FOLLOW_SHARPNESS * time.delta_secs()).exp();
    for (creature, mut transform) in &mut creatures {
        transform.translation = transform.translation.lerp(creature.target_position, blend);
        transform.rotation = transform.rotation.slerp(creature.target_rotation, blend);
    }
}

fn play_creature_animations(
    mut commands: Commands,
    time: Res<Time>,
    animations: Res<CreatureAnimations>,
    mut creatures: Query<&mut CreatureModel>,
    mut players: Query<(
        &mut AnimationPlayer,
        Option<&AnimationGraphHandle>,
        Option<&mut AnimationTransitions>,
    )>,
) {
    let delta = time.delta_secs();
    for mut creature in &mut creatures {
        if creature.block_recoil_seconds > 0.0 {
            creature.block_recoil_seconds = (creature.block_recoil_seconds - delta).max(0.0);
        }
        let wanted_pose = if creature.kind == CreatureKind::Deserter
            && creature.pose == CreaturePose::Acting(CreatureAction::Guard)
            && creature.block_recoil_seconds > 0.0
        {
            CreaturePose::BlockImpact
        } else {
            creature.pose
        };
        if creature.playing == Some(wanted_pose) && !creature.restart_block_recoil {
            continue;
        }
        let Some(rig) = creature.rig else {
            continue;
        };
        let Ok((mut player, graph, transitions)) = players.get_mut(rig) else {
            continue;
        };
        let (Some(_), Some(mut transitions)) = (graph, transitions) else {
            let graph = match creature.kind {
                CreatureKind::Lurker => &animations.lurker.graph,
                CreatureKind::Deserter => &animations.deserter.graph,
            };
            commands.entity(rig).insert((
                AnimationGraphHandle(graph.clone()),
                AnimationTransitions::new(),
            ));
            continue;
        };
        match creature.kind {
            CreatureKind::Lurker => {
                player.stop_all();
                play_lurker_pose(&mut player, &animations.lurker, wanted_pose)
            }
            CreatureKind::Deserter => play_deserter_pose(
                &mut player,
                &mut transitions,
                &animations.deserter,
                wanted_pose,
                creature.desperate,
                creature.restart_block_recoil,
            ),
        }
        creature.restart_block_recoil = false;
        creature.playing = Some(wanted_pose);
    }
}

fn play_lurker_pose(
    player: &mut AnimationPlayer,
    animations: &LurkerAnimations,
    pose: CreaturePose,
) {
    match pose {
        CreaturePose::Idle
        | CreaturePose::Acting(_)
        | CreaturePose::BlockImpact
        | CreaturePose::Dying => {
            player.play(animations.idle).repeat();
        }
        CreaturePose::Crawling { speed } if speed >= LURKER_DASH_THRESHOLD => {
            player
                .play(animations.dash)
                .repeat()
                .set_speed(speed / LURKER_DASH_CLIP_SPEED);
        }
        CreaturePose::Crawling { speed } => {
            player
                .play(animations.crawl)
                .repeat()
                .set_speed(speed / LURKER_CRAWL_CLIP_SPEED);
        }
    }
}

fn ticks_to_seconds(ticks: u32) -> f32 {
    ticks as f32 * TICK_SECONDS
}

fn frame_seconds(frame: f32) -> f32 {
    frame / DESERTER_CLIP_FRAMES_PER_SECOND
}

fn lunge_speed(action: CreatureAction) -> f32 {
    let (from, to, ticks) = match action {
        CreatureAction::Crouch => (0.0, DESERTER_LUNGE_LEAP_FRAME, DESERTER_CROUCH_TICKS),
        CreatureAction::Lunge => (
            DESERTER_LUNGE_LEAP_FRAME,
            DESERTER_LUNGE_LAND_FRAME,
            DESERTER_LUNGE_TICKS,
        ),
        _ => (
            DESERTER_LUNGE_LAND_FRAME,
            DESERTER_LUNGE_RISEN_FRAME,
            DESERTER_STUMBLE_TICKS,
        ),
    };
    (frame_seconds(to) - frame_seconds(from)) / ticks_to_seconds(ticks)
}

fn play_deserter_pose(
    player: &mut AnimationPlayer,
    transitions: &mut AnimationTransitions,
    animations: &DeserterAnimations,
    pose: CreaturePose,
    desperate: bool,
    restart_block_recoil: bool,
) {
    if pose == CreaturePose::BlockImpact && restart_block_recoil {
        let animation =
            transitions.play(player, animations.block_impact, DESERTER_BLOCK_IMPACT_BLEND);
        animation.set_speed(1.0).seek_to(0.0);
        return;
    }
    let recovery_speed = (DESERTER_ATTACK_CLIP_SECONDS - DESERTER_ATTACK_CUT_SECONDS)
        / ticks_to_seconds(DESERTER_RECOVERY_TICKS);
    if pose == CreaturePose::Acting(CreatureAction::Recover)
        && let Some(attack) = player.animation_mut(animations.attack)
    {
        attack.set_speed(recovery_speed);
        return;
    }
    if let CreaturePose::Acting(action @ (CreatureAction::Lunge | CreatureAction::Stumble)) = pose
        && let Some(lunge) = player.animation_mut(animations.lunge)
        && lunge.seek_time() < frame_seconds(DESERTER_LUNGE_RISEN_FRAME)
        && (action == CreatureAction::Lunge
            || lunge.seek_time() >= frame_seconds(DESERTER_LUNGE_LEAP_FRAME))
    {
        lunge.set_speed(lunge_speed(action));
        return;
    }
    let clip = deserter_clip(animations, pose, recovery_speed, desperate);
    let blend = if pose == CreaturePose::Acting(CreatureAction::Winded) {
        DESERTER_WINDED_BLEND
    } else {
        DESERTER_POSE_BLEND
    };
    let animation = transitions.play(player, clip.node, blend);
    animation.set_speed(clip.speed).seek_to(clip.start_seconds);
    if clip.looped {
        animation.repeat();
    }
}

struct DeserterClip {
    node: AnimationNodeIndex,
    speed: f32,
    start_seconds: f32,
    looped: bool,
}

fn deserter_clip(
    animations: &DeserterAnimations,
    pose: CreaturePose,
    recovery_speed: f32,
    desperate: bool,
) -> DeserterClip {
    let once = |node, speed| DeserterClip {
        node,
        speed,
        start_seconds: 0.0,
        looped: false,
    };
    let looped = |node, speed| DeserterClip {
        node,
        speed,
        start_seconds: 0.0,
        looped: true,
    };
    match pose {
        CreaturePose::Acting(CreatureAction::Approach) if desperate => looped(
            animations.walk,
            DESERTER_DESPERATE_SPEED / DESERTER_WALK_CLIP_SPEED,
        ),
        CreaturePose::Acting(CreatureAction::Approach) => looped(
            animations.walk,
            DESERTER_GUARD_WALK_SPEED / DESERTER_WALK_CLIP_SPEED,
        ),
        CreaturePose::Acting(CreatureAction::Disarm) => once(
            animations.scream,
            frame_seconds(DESERTER_SCREAM_END_FRAME) / ticks_to_seconds(DESERTER_DISARM_TICKS),
        ),
        CreaturePose::Acting(action @ CreatureAction::Crouch) => {
            once(animations.lunge, lunge_speed(action))
        }
        CreaturePose::Acting(action @ CreatureAction::Lunge) => DeserterClip {
            start_seconds: frame_seconds(DESERTER_LUNGE_LEAP_FRAME),
            ..once(animations.lunge, lunge_speed(action))
        },
        CreaturePose::Acting(CreatureAction::Grab) => DeserterClip {
            start_seconds: frame_seconds(DESERTER_BITE_START_FRAME),
            ..once(
                animations.bite,
                (frame_seconds(DESERTER_BITE_END_FRAME) - frame_seconds(DESERTER_BITE_START_FRAME))
                    / ticks_to_seconds(DESERTER_GRAB_TICKS),
            )
        },
        CreaturePose::Acting(CreatureAction::Shoved) => once(
            animations.shoved,
            frame_seconds(DESERTER_SHOVED_LAST_FRAME) / ticks_to_seconds(DESERTER_SHOVED_TICKS),
        ),
        CreaturePose::Acting(action @ CreatureAction::Stumble) => DeserterClip {
            start_seconds: frame_seconds(DESERTER_LUNGE_LAND_FRAME),
            ..once(animations.lunge, lunge_speed(action))
        },
        CreaturePose::Acting(CreatureAction::WindUp) => once(
            animations.attack,
            DESERTER_ATTACK_CUT_SECONDS / ticks_to_seconds(DESERTER_WINDUP_TICKS),
        ),
        CreaturePose::Acting(CreatureAction::Recover) => DeserterClip {
            start_seconds: DESERTER_ATTACK_CUT_SECONDS,
            ..once(animations.attack, recovery_speed)
        },
        CreaturePose::Acting(CreatureAction::Winded) => looped(animations.winded, 1.0),
        CreaturePose::Acting(CreatureAction::Guard) => looped(animations.block, 1.0),
        CreaturePose::BlockImpact => once(animations.block_impact, 1.0),
        CreaturePose::Acting(CreatureAction::Flinch) => once(
            animations.impact,
            DESERTER_IMPACT_CLIP_SECONDS / ticks_to_seconds(DESERTER_FLINCH_TICKS),
        ),
        CreaturePose::Acting(CreatureAction::GuardBroken) => once(
            animations.impact,
            DESERTER_IMPACT_CLIP_SECONDS / ticks_to_seconds(DESERTER_GUARD_BROKEN_TICKS),
        ),
        CreaturePose::Dying => once(animations.death, 1.0),
        CreaturePose::Acting(CreatureAction::Idle)
        | CreaturePose::Idle
        | CreaturePose::Crawling { .. } => looped(animations.idle, 1.0),
    }
}
