mod common;

use valefrio_sim::{
    EquipmentSlot, Gait, GroundVector, PLAYER_BACKPEDAL_SPEED_FACTOR, PLAYER_GUARD_TURN_SPEED,
    PLAYER_GUARD_WALK_SPEED, PLAYER_SIDESTEP_SPEED_FACTOR, PLAYER_TURN_SPEED, PLAYER_WALK_SPEED,
    PlayerCommand, Simulation, SimulationEvent, TICK_SECONDS,
};

const TOLERANCE: f32 = 1e-3;
const NORTH: GroundVector = GroundVector::new(0.0, 1.0);
const SOUTH: GroundVector = GroundVector::new(0.0, -1.0);
const EAST: GroundVector = GroundVector::new(1.0, 0.0);
const ONE_SECOND_OF_TICKS: usize = 60;
const _: () = assert!(PLAYER_GUARD_TURN_SPEED < PLAYER_TURN_SPEED);

fn aim(direction: GroundVector) -> PlayerCommand {
    PlayerCommand::Aim { direction }
}

fn walk(direction: GroundVector) -> PlayerCommand {
    PlayerCommand::Move {
        direction,
        gait: Gait::Walk,
    }
}

fn run(direction: GroundVector) -> PlayerCommand {
    PlayerCommand::Move {
        direction,
        gait: Gait::Run,
    }
}

fn angle_between(first: GroundVector, second: GroundVector) -> f32 {
    first
        .normalized()
        .dot(second.normalized())
        .clamp(-1.0, 1.0)
        .acos()
}

fn facing_north() -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().facing = NORTH;
    simulation
}

fn with_shield() -> Simulation {
    let simulation = facing_north();
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::OffHand)
            .is_some()
    );
    simulation
}

#[test]
fn standing_still_the_hero_turns_toward_the_aim_at_a_limited_speed() {
    let mut simulation = facing_north();

    let events = simulation.tick(&[aim(SOUTH)]);

    let turned = angle_between(NORTH, simulation.player().facing);
    assert!((turned - PLAYER_TURN_SPEED * TICK_SECONDS).abs() < TOLERANCE);
    assert!(matches!(
        events.as_slice(),
        [SimulationEvent::PlayerTurned { .. }]
    ));
}

#[test]
fn a_half_turn_takes_a_third_of_a_second() {
    let mut simulation = facing_north();
    let half_turn_ticks = (std::f32::consts::PI / (PLAYER_TURN_SPEED * TICK_SECONDS)).ceil();

    for _ in 0..half_turn_ticks as usize {
        simulation.tick(&[aim(SOUTH)]);
    }

    assert!(angle_between(simulation.player().facing, SOUTH) < TOLERANCE);
    assert!(simulation.tick(&[aim(SOUTH)]).is_empty());
}

#[test]
fn the_raised_shield_turns_slower() {
    let mut simulation = with_shield();

    simulation.tick(&[PlayerCommand::Guard, aim(SOUTH)]);

    assert!(simulation.player().guarding);
    let turned = angle_between(NORTH, simulation.player().facing);
    assert!((turned - PLAYER_GUARD_TURN_SPEED * TICK_SECONDS).abs() < TOLERANCE);
}

#[test]
fn walking_while_aiming_keeps_the_face_on_the_aim() {
    let mut simulation = facing_north();

    for _ in 0..ONE_SECOND_OF_TICKS {
        simulation.tick(&[walk(EAST), aim(NORTH)]);
    }

    assert!(angle_between(simulation.player().facing, NORTH) < TOLERANCE);
    assert!(simulation.player().position.x > 0.0);
    assert!(simulation.player().position.z.abs() < TOLERANCE);
}

#[test]
fn the_move_event_tells_the_heading_apart_from_the_facing() {
    let mut simulation = facing_north();

    let events = simulation.tick(&[walk(SOUTH), aim(NORTH)]);

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerMoved { facing, heading, .. }
            if *facing == NORTH && *heading == SOUTH
    )));
}

#[test]
fn walking_backward_is_slower_and_sideways_in_between() {
    let mut backward = facing_north();
    let mut sideways = facing_north();
    let mut forward = facing_north();

    for _ in 0..ONE_SECOND_OF_TICKS {
        backward.tick(&[walk(SOUTH), aim(NORTH)]);
        sideways.tick(&[walk(EAST), aim(NORTH)]);
        forward.tick(&[walk(NORTH), aim(NORTH)]);
    }

    let one_second_walk = PLAYER_WALK_SPEED * TICK_SECONDS * ONE_SECOND_OF_TICKS as f32;
    let backward_distance = backward.player().position.length();
    let sideways_distance = sideways.player().position.length();
    let forward_distance = forward.player().position.length();
    assert!(
        (backward_distance - one_second_walk * PLAYER_BACKPEDAL_SPEED_FACTOR).abs() < TOLERANCE
    );
    assert!((sideways_distance - one_second_walk * PLAYER_SIDESTEP_SPEED_FACTOR).abs() < TOLERANCE);
    assert!((forward_distance - one_second_walk).abs() < TOLERANCE);
}

#[test]
fn backpedalling_behind_the_shield_is_slower_than_the_guard_walk() {
    let mut simulation = with_shield();

    for _ in 0..ONE_SECOND_OF_TICKS {
        simulation.tick(&[PlayerCommand::Guard, walk(SOUTH), aim(NORTH)]);
    }

    let expected = PLAYER_GUARD_WALK_SPEED
        * PLAYER_BACKPEDAL_SPEED_FACTOR
        * TICK_SECONDS
        * ONE_SECOND_OF_TICKS as f32;
    assert!((simulation.player().position.length() - expected).abs() < TOLERANCE);
}

#[test]
fn running_ignores_the_aim_and_faces_the_way_out() {
    let mut simulation = facing_north();

    simulation.tick(&[run(SOUTH), aim(NORTH)]);

    assert_eq!(simulation.player().facing, SOUTH);
    assert_eq!(simulation.player().gait, Gait::Run);
}

#[test]
fn an_aimed_swing_goes_where_the_hero_faces_not_where_he_walks() {
    let mut simulation = facing_north();

    let events = simulation.tick(&[walk(EAST), aim(NORTH), PlayerCommand::Attack]);

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerAttacked { facing, .. } if *facing == NORTH
    )));
}

#[test]
fn the_hero_cannot_turn_during_a_swing() {
    let mut simulation = facing_north();
    simulation.tick(&[aim(NORTH), PlayerCommand::Attack]);

    for _ in 0..30 {
        simulation.tick(&[aim(SOUTH)]);
    }

    assert_eq!(simulation.player().facing, NORTH);
}

#[test]
fn without_aim_the_hero_faces_where_he_walks() {
    let mut simulation = facing_north();

    simulation.tick(&[walk(EAST)]);

    assert_eq!(simulation.player().facing, EAST);
}
