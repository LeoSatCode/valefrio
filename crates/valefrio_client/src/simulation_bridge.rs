use bevy::prelude::*;
use valefrio_sim::{PlayerCommand, Simulation, SimulationEvent, TICK_SECONDS};

use crate::capture::is_capturing;
use crate::session::session_dice;

pub struct SimulationBridgePlugin;

impl Plugin for SimulationBridgePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_seconds(f64::from(TICK_SECONDS)))
            .insert_resource(SimulationWorld(new_simulation()))
            .init_resource::<PendingCommands>()
            .add_message::<SimulationOutput>()
            .configure_sets(
                FixedUpdate,
                (SimulationSet::GatherCommands, SimulationSet::Step).chain(),
            )
            .add_systems(FixedUpdate, step_simulation.in_set(SimulationSet::Step));
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimulationSet {
    GatherCommands,
    Step,
}

fn new_simulation() -> Simulation {
    let mut simulation = if is_capturing() {
        Simulation::new()
    } else {
        Simulation::at_refuge()
    };
    simulation.set_dice(session_dice());
    simulation
}

#[derive(Resource)]
pub struct SimulationWorld(pub Simulation);

#[derive(Resource, Default)]
pub struct PendingCommands(pub Vec<PlayerCommand>);

#[derive(Message)]
pub struct SimulationOutput(pub SimulationEvent);

fn step_simulation(
    mut world: ResMut<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
    mut output: MessageWriter<SimulationOutput>,
) {
    let events = world.0.tick(&pending.0);
    pending.0.clear();
    for event in events {
        output.write(SimulationOutput(event));
    }
}
