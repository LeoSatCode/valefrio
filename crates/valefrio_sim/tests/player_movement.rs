use valefrio_sim::{
    ATTACK_DURATION_TICKS, GroundVector, PLAYER_MOVE_SPEED, PlayerCommand, Simulation,
    SimulationEvent, TICK_SECONDS,
};

const ONE_SECOND_OF_TICKS: usize = 60;
const TOLERANCE: f32 = 1e-3;

fn move_command(x: f32, z: f32) -> PlayerCommand {
    PlayerCommand::Move {
        direction: GroundVector::new(x, z),
    }
}

fn run_ticks(simulation: &mut Simulation, command: PlayerCommand, ticks: usize) {
    for _ in 0..ticks {
        simulation.tick(&[command]);
    }
}

#[test]
fn one_second_of_movement_covers_the_move_speed() {
    let mut simulation = Simulation::new();
    run_ticks(&mut simulation, move_command(1.0, 0.0), ONE_SECOND_OF_TICKS);
    let travelled = simulation.player().position.x;
    let expected = PLAYER_MOVE_SPEED * TICK_SECONDS * ONE_SECOND_OF_TICKS as f32;
    assert!((travelled - expected).abs() < TOLERANCE);
}

#[test]
fn diagonal_input_is_not_faster_than_straight_input() {
    let mut straight = Simulation::new();
    let mut diagonal = Simulation::new();
    run_ticks(&mut straight, move_command(1.0, 0.0), ONE_SECOND_OF_TICKS);
    run_ticks(&mut diagonal, move_command(1.0, 1.0), ONE_SECOND_OF_TICKS);
    let straight_distance = straight.player().position.length();
    let diagonal_distance = diagonal.player().position.length();
    assert!((straight_distance - diagonal_distance).abs() < TOLERANCE);
}

#[test]
fn a_tick_without_commands_keeps_the_player_still_and_silent() {
    let mut simulation = Simulation::new();
    let events = simulation.tick(&[]);
    assert!(events.is_empty());
    assert_eq!(simulation.player().position, GroundVector::ZERO);
}

#[test]
fn moving_turns_the_player_toward_the_direction_and_reports_it() {
    let mut simulation = Simulation::new();
    let events = simulation.tick(&[move_command(-3.0, 0.0)]);
    let facing = simulation.player().facing;
    assert!((facing.x + 1.0).abs() < TOLERANCE);
    assert!(facing.z.abs() < TOLERANCE);
    assert!(matches!(
        events.as_slice(),
        [SimulationEvent::PlayerMoved { .. }]
    ));
}

#[test]
fn releasing_the_input_reports_a_single_stop() {
    let mut simulation = Simulation::new();
    run_ticks(&mut simulation, move_command(1.0, 0.0), 10);
    let stopped_at = simulation.player().position;

    let first_still_tick = simulation.tick(&[]);
    assert_eq!(
        first_still_tick,
        vec![SimulationEvent::PlayerStopped {
            position: stopped_at
        }]
    );
    assert!(!simulation.player().moving);

    assert!(simulation.tick(&[]).is_empty());
    assert_eq!(simulation.player().position, stopped_at);
}

#[test]
fn an_attack_roots_the_player_until_it_finishes() {
    let mut simulation = Simulation::new();
    let started = simulation.tick(&[PlayerCommand::Attack, move_command(-1.0, 0.0)]);
    assert!(matches!(
        started.as_slice(),
        [SimulationEvent::PlayerAttacked { facing }] if (facing.x + 1.0).abs() < TOLERANCE
    ));

    let mut finished = Vec::new();
    for _ in 0..ATTACK_DURATION_TICKS {
        finished = simulation.tick(&[move_command(0.0, 1.0), PlayerCommand::Attack]);
        if !finished.is_empty() {
            break;
        }
        assert_eq!(simulation.player().position, GroundVector::ZERO);
    }
    assert_eq!(finished, vec![SimulationEvent::PlayerAttackFinished]);

    let moved = simulation.tick(&[move_command(0.0, 1.0)]);
    assert!(matches!(
        moved.as_slice(),
        [SimulationEvent::PlayerMoved { .. }]
    ));
}
