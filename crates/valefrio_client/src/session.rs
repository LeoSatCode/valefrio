use bevy::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

use valefrio_sim::{Dice, Simulation};

use crate::capture::is_capturing;

use crate::simulation_bridge::{PendingCommands, SimulationWorld};

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RestartRequested>()
            .add_message::<SessionStarted>()
            .configure_sets(Update, (SessionSet::Restart, SessionSet::Respawn).chain())
            .add_systems(Update, restart_session.in_set(SessionSet::Restart));
    }
}

#[derive(Component, Default)]
pub struct SessionEntity;

#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RestartRequested {
    FromBeginning,
    AtCheckpoint,
    AtRefuge,
}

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

fn restart_session(
    mut commands: Commands,
    mut requests: MessageReader<RestartRequested>,
    mut world: ResMut<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
    session_entities: Query<Entity, With<SessionEntity>>,
    mut started: MessageWriter<SessionStarted>,
) {
    let Some(&request) = requests.read().last() else {
        return;
    };
    world.0 = match request {
        RestartRequested::FromBeginning => Simulation::new(),
        RestartRequested::AtCheckpoint => Simulation::at_checkpoint(),
        RestartRequested::AtRefuge => Simulation::at_refuge(),
    };
    world.0.set_dice(session_dice());
    pending.0.clear();
    for entity in &session_entities {
        commands.entity(entity).try_despawn();
    }
    started.write(SessionStarted);
}

pub fn session_dice() -> Dice {
    if is_capturing() {
        return Dice::default();
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    Dice::seeded(nanos as u64)
}
