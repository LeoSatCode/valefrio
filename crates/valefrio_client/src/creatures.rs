use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{Creature, CreatureKind};

use crate::arena::facing_rotation;
use crate::simulation_bridge::SimulationWorld;

const LURKER_MODEL: &str = "models/creatures/the_thing.glb";
const LURKER_IDLE_CLIP: &str = "lurk_idle";
const LURKER_SCALE: f32 = 1.4;

pub struct CreaturesPlugin;

impl Plugin for CreaturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_creature_assets, spawn_creatures))
            .add_systems(
                Update,
                (
                    build_lurker_animations.run_if(not(resource_exists::<LurkerAnimations>)),
                    start_lurker_idle.run_if(resource_exists::<LurkerAnimations>),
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
}

#[derive(Component)]
struct CreatureModel {
    rig: Option<Entity>,
    idle_started: bool,
}

fn load_creature_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(LurkerAssets {
        gltf: asset_server.load(LURKER_MODEL),
    });
}

fn spawn_creatures(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
) {
    for creature in simulation.0.creatures() {
        commands
            .spawn(creature_bundle(creature, &asset_server))
            .observe(find_creature_rig);
    }
}

fn creature_bundle(creature: &Creature, asset_server: &AssetServer) -> impl Bundle {
    let (model, scale) = match creature.kind {
        CreatureKind::Lurker => (LURKER_MODEL, LURKER_SCALE),
    };
    (
        Name::new(format!("Creature{}", creature.id.0)),
        CreatureModel {
            rig: None,
            idle_started: false,
        },
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model))),
        Transform::from_xyz(creature.position.x, 0.0, creature.position.z)
            .with_rotation(facing_rotation(creature.facing))
            .with_scale(Vec3::splat(scale)),
    )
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
) {
    let Some(gltf) = gltfs.get(&assets.gltf) else {
        return;
    };
    let Some(clip) = gltf.named_animations.get(LURKER_IDLE_CLIP) else {
        error!("Lurker animation clip '{LURKER_IDLE_CLIP}' is missing");
        return;
    };
    let (graph, idle) = AnimationGraph::from_clip(clip.clone());
    commands.insert_resource(LurkerAnimations {
        graph: graphs.add(graph),
        idle,
    });
}

fn start_lurker_idle(
    mut commands: Commands,
    animations: Res<LurkerAnimations>,
    mut creatures: Query<&mut CreatureModel>,
    mut players: Query<(&mut AnimationPlayer, Option<&AnimationGraphHandle>)>,
) {
    for mut creature in &mut creatures {
        if creature.idle_started {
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
        player.play(animations.idle).repeat();
        creature.idle_started = true;
    }
}
