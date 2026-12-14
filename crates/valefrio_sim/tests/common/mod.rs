use valefrio_sim::{Dice, GroundVector, Loadout, Simulation};

pub fn in_main_hall() -> Simulation {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::ZERO;
    simulation.player_mut().facing = GroundVector::new(0.0, 1.0);
    simulation.player_mut().loadout = Loadout::starter();
    simulation.player_mut().running_unlocked = true;
    simulation.set_dice(Dice::Loaded(false));
    simulation
}
