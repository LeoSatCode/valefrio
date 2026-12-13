use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{Creature, CreatureId, CreatureKind, GroundVector, SimulationEvent};

use crate::arena::facing_rotation;
use crate::creature_sounds::{LurkerGait, add_lurker_step_events};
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
const DESERTER_SCALE: f32 = 1.0;
const FOLLOW_SHARPNESS: f32 = 25.0;

pub struct CreaturesPlugin;

impl Plugin for CreaturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_creature_assets, spawn_initial_creatures))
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
}

#[derive(Clone, Copy, PartialEq)]
enum CreaturePose {
    Idle,
    Crawling { speed: f32 },
}

#[derive(Component)]
struct CreatureModel {
    id: CreatureId,
    kind: CreatureKind,
    rig: Option<Entity>,
    target_position: Vec3,
    target_rotation: Quat,
    pose: CreaturePose,
    playing: Option<CreaturePose>,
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
    commands
        .spawn((
            Name::new(format!("Creature{}", creature.id.0)),
            CreatureModel {
                id: creature.id,
                kind: creature.kind,
                rig: None,
                target_position: position,
                target_rotation: rotation,
                pose: CreaturePose::Idle,
                playing: None,
            },
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model))),
            Transform::from_translation(position)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(creature_scale(creature.kind))),
        ))
        .observe(find_creature_rig);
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
    let (Some(idle), Some(crawl), Some(dash), Some(deserter_idle)) = (
        named_clip(lurker, LURKER_MODEL, LURKER_IDLE_CLIP),
        named_clip(lurker, LURKER_MODEL, LURKER_CRAWL_CLIP),
        named_clip(lurker, LURKER_MODEL, LURKER_DASH_CLIP),
        named_clip(deserter, DESERTER_MODEL, DESERTER_IDLE_CLIP),
    ) else {
        return;
    };
    for (handle, gait) in [(&crawl, LurkerGait::Crawl), (&dash, LurkerGait::Dash)] {
        if let Some(mut animation) = clips.get_mut(handle) {
            add_lurker_step_events(gait, &mut animation);
        }
    }
    let (lurker_graph, lurker_nodes) = AnimationGraph::from_clips([idle, crawl, dash]);
    let (deserter_graph, deserter_nodes) = AnimationGraph::from_clips([deserter_idle]);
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
        },
    });
}

fn apply_creature_events(
    mut commands: Commands,
    mut events: MessageReader<SimulationOutput>,
    asset_server: Res<AssetServer>,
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
                    creature.pose = if speed > 0.0 {
                        CreaturePose::Crawling { speed }
                    } else {
                        CreaturePose::Idle
                    };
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
    animations: Res<CreatureAnimations>,
    mut creatures: Query<&mut CreatureModel>,
    mut players: Query<(&mut AnimationPlayer, Option<&AnimationGraphHandle>)>,
) {
    for mut creature in &mut creatures {
        if creature.playing == Some(creature.pose) {
            continue;
        }
        let Some(rig) = creature.rig else {
            continue;
        };
        let Ok((mut player, graph)) = players.get_mut(rig) else {
            continue;
        };
        if graph.is_none() {
            let graph = match creature.kind {
                CreatureKind::Lurker => &animations.lurker.graph,
                CreatureKind::Deserter => &animations.deserter.graph,
            };
            commands
                .entity(rig)
                .insert(AnimationGraphHandle(graph.clone()));
            continue;
        }
        player.stop_all();
        match creature.kind {
            CreatureKind::Lurker => {
                play_lurker_pose(&mut player, &animations.lurker, creature.pose)
            }
            CreatureKind::Deserter => {
                player.play(animations.deserter.idle).repeat();
            }
        }
        creature.playing = Some(creature.pose);
    }
}

fn play_lurker_pose(
    player: &mut AnimationPlayer,
    animations: &LurkerAnimations,
    pose: CreaturePose,
) {
    match pose {
        CreaturePose::Idle => {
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
