use bevy::prelude::*;
use valefrio_sim::Simulation;

use crate::simulation_bridge::{PendingCommands, SimulationWorld};

const RESTART_KEY: KeyCode = KeyCode::F5;

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RestartRequested>()
            .add_message::<SessionStarted>()
            .configure_sets(Update, (SessionSet::Restart, SessionSet::Respawn).chain())
            .add_systems(
                Update,
                (request_restart_by_key, restart_session)
                    .chain()
                    .in_set(SessionSet::Restart),
            );
    }
}

#[derive(Component, Default)]
pub struct SessionEntity;

#[derive(Message)]
pub struct RestartRequested;

#[derive(Message)]
pub struct SessionStarted;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SessionSet {
    Restart,
    Respawn,
}

pub fn session_started(mut started: MessageReader<SessionStarted>) -> bool {
    started.read().count() > 0
}

fn request_restart_by_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut requests: MessageWriter<RestartRequested>,
) {
    if keys.just_pressed(RESTART_KEY) {
        requests.write(RestartRequested);
    }
}

fn restart_session(
    mut commands: Commands,
    mut requests: MessageReader<RestartRequested>,
    mut world: ResMut<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
    session_entities: Query<Entity, With<SessionEntity>>,
    mut started: MessageWriter<SessionStarted>,
) {
    if requests.read().count() == 0 {
        return;
    }
    world.0 = Simulation::new();
    pending.0.clear();
    for entity in &session_entities {
        commands.entity(entity).try_despawn();
    }
    started.write(SessionStarted);
}
