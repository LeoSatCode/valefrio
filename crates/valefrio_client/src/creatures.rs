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
const FOLLOW_SHARPNESS: f32 = 25.0;

pub struct CreaturesPlugin;

impl Plugin for CreaturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_creature_assets, spawn_initial_creatures))
            .add_systems(
                Update,
                (
                    build_lurker_animations.run_if(not(resource_exists::<LurkerAnimations>)),
                    (
                        apply_creature_events,
                        follow_creature_targets,
                        play_creature_animations,
                    )
                        .chain()
                        .run_if(resource_exists::<LurkerAnimations>),
                ),
            );
    }
}

#[derive(Resource)]
struct LurkerAssets {
    gltf: Handle<Gltf>,
}

#[derive(Resource)]
struct LurkerAnimations {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    crawl: AnimationNodeIndex,
    dash: AnimationNodeIndex,
}

#[derive(Clone, Copy, PartialEq)]
enum CreaturePose {
    Idle,
    Crawling { speed: f32 },
}

#[derive(Component)]
struct CreatureModel {
    id: CreatureId,
    rig: Option<Entity>,
    target_position: Vec3,
    target_rotation: Quat,
    pose: CreaturePose,
    playing: Option<CreaturePose>,
}

fn load_creature_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(LurkerAssets {
        gltf: asset_server.load(LURKER_MODEL),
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
    };
    let position = ground_point(creature.position);
    let rotation = facing_rotation(creature.facing);
    commands
        .spawn((
            Name::new(format!("Creature{}", creature.id.0)),
            CreatureModel {
                id: creature.id,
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

fn build_lurker_animations(
    mut commands: Commands,
    assets: Res<LurkerAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut clips: ResMut<Assets<AnimationClip>>,
) {
    let Some(gltf) = gltfs.get(&assets.gltf) else {
        return;
    };
    let clip = |name: &str| {
        let clip = gltf.named_animations.get(name).cloned();
        if clip.is_none() {
            error!("Lurker animation clip '{name}' is missing");
        }
        clip
    };
    let (Some(idle), Some(crawl), Some(dash)) = (
        clip(LURKER_IDLE_CLIP),
        clip(LURKER_CRAWL_CLIP),
        clip(LURKER_DASH_CLIP),
    ) else {
        return;
    };
    for (handle, gait) in [(&crawl, LurkerGait::Crawl), (&dash, LurkerGait::Dash)] {
        if let Some(mut animation) = clips.get_mut(handle) {
            add_lurker_step_events(gait, &mut animation);
        }
    }
    let (graph, nodes) = AnimationGraph::from_clips([idle, crawl, dash]);
    commands.insert_resource(LurkerAnimations {
        graph: graphs.add(graph),
        idle: nodes[0],
        crawl: nodes[1],
        dash: nodes[2],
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
                    creature.pose = CreaturePose::Crawling { speed };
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
    animations: Res<LurkerAnimations>,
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
            commands
                .entity(rig)
                .insert(AnimationGraphHandle(animations.graph.clone()));
            continue;
        }
        player.stop_all();
        match creature.pose {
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
        creature.playing = Some(creature.pose);
    }
}
