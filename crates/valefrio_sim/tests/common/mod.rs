use valefrio_sim::{GroundVector, Simulation};

pub fn in_main_hall() -> Simulation {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::ZERO;
    simulation.player_mut().facing = GroundVector::new(0.0, 1.0);
    simulation
}
