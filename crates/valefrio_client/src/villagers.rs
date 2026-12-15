use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::VillagerKind;

use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const IDLE_CLIP_INDEX: usize = 0;

#[derive(Component)]
struct VillagerIdle {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
}

pub struct VillagersPlugin;

impl Plugin for VillagersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_villagers).add_systems(
            Update,
            spawn_villagers
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        );
    }
}

fn model_path(kind: VillagerKind) -> &'static str {
    match kind {
        VillagerKind::Blacksmith => "models/refuge/blacksmith.glb",
    }
}

fn spawn_villagers(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    simulation: Res<SimulationWorld>,
) {
    for villager in simulation.0.villagers() {
        let path = model_path(villager.kind);
        let clip = asset_server.load(GltfAssetLabel::Animation(IDLE_CLIP_INDEX).from_asset(path));
        let (graph, idle) = AnimationGraph::from_clip(clip);
        commands
            .spawn((
                Name::new(format!("{:?}", villager.kind)),
                SessionEntity,
                VillagerIdle {
                    graph: graphs.add(graph),
                    idle,
                },
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                Transform::from_xyz(villager.position.x, 0.0, villager.position.z)
                    .with_rotation(Quat::from_rotation_y(villager.yaw)),
                Visibility::default(),
            ))
            .observe(play_idle);
    }
}

fn play_idle(
    ready: On<WorldInstanceReady>,
    villagers: Query<&VillagerIdle>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut commands: Commands,
) {
    let root = ready.event_target();
    let Ok(villager) = villagers.get(root) else {
        return;
    };
    for descendant in children.iter_descendants(root) {
        if let Ok(mut player) = players.get_mut(descendant) {
            player.play(villager.idle).repeat();
            commands
                .entity(descendant)
                .insert(AnimationGraphHandle(villager.graph.clone()));
        }
    }
}
