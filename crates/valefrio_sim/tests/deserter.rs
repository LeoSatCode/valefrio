use valefrio_sim::{
    Creature, CreatureKind, DESERTER_BODY_RADIUS, DESERTER_TURN_SPEED, DESERTER_WATCH_RANGE,
    GroundVector, PLAYER_RADIUS, PlayerCommand, Simulation, SimulationEvent, TICK_SECONDS,
};

fn deserter(simulation: &Simulation) -> Creature {
    simulation
        .creatures()
        .iter()
        .copied()
        .find(|creature| creature.kind == CreatureKind::Deserter)
        .expect("the test level should have a deserter")
}

fn player_near_deserter(offset: GroundVector) -> Simulation {
    let mut simulation = Simulation::new();
    let position = deserter(&simulation).position + offset;
    simulation.player_mut().position = position;
    simulation
}

fn alignment(creature: Creature, point: GroundVector) -> f32 {
    let toward = (point - creature.position).normalized();
    creature.facing.x * toward.x + creature.facing.z * toward.z
}

fn angle_between(first: GroundVector, second: GroundVector) -> f32 {
    (first.x * second.x + first.z * second.z)
        .clamp(-1.0, 1.0)
        .acos()
}

#[test]
fn a_deserter_stands_visible_in_the_main_hall_at_the_start() {
    let simulation = Simulation::new();
    let deserter = deserter(&simulation);
    let hall = simulation
        .layout()
        .rooms()
        .find(|room| room.contains(GroundVector::ZERO))
        .expect("the main hall should exist");

    assert!(hall.contains(deserter.position));
    assert!(!deserter.hidden);
}

#[test]
fn the_deserter_turns_to_face_a_player_who_comes_close() {
    let mut simulation = player_near_deserter(GroundVector::new(-2.0, 3.0));

    for _ in 0..180 {
        simulation.tick(&[]);
    }

    let player = simulation.player().position;
    assert!(alignment(deserter(&simulation), player) > 0.999);
}

#[test]
fn the_deserter_turns_no_faster_than_its_turn_speed() {
    let mut simulation = player_near_deserter(GroundVector::new(-3.0, 0.5));
    let before = deserter(&simulation).facing;

    simulation.tick(&[]);

    let turned = angle_between(before, deserter(&simulation).facing);
    assert!(turned > 0.0);
    assert!(turned <= DESERTER_TURN_SPEED * TICK_SECONDS + 1e-4);
}

#[test]
fn the_deserter_ignores_a_player_beyond_its_watch_range() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, DESERTER_WATCH_RANGE + 1.0));
    let before = deserter(&simulation);

    let events = simulation.tick(&[]);

    assert_eq!(deserter(&simulation), before);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureMoved { .. }))
    );
}

#[test]
fn turning_is_reported_without_moving_the_deserter() {
    let mut simulation = player_near_deserter(GroundVector::new(-2.0, 2.0));
    let before = deserter(&simulation);

    let events = simulation.tick(&[]);

    let after = deserter(&simulation);
    assert_eq!(after.position, before.position);
    assert!(events.contains(&SimulationEvent::CreatureMoved {
        creature_id: after.id,
        position: after.position,
        facing: after.facing,
        speed: 0.0,
    }));
}

#[test]
fn the_player_cannot_walk_through_the_deserter() {
    let mut simulation = player_near_deserter(GroundVector::new(-1.5, 0.0));

    for _ in 0..120 {
        simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(1.0, 0.0),
            gait: Default::default(),
        }]);
    }

    let gap = simulation
        .player()
        .position
        .distance_to(deserter(&simulation).position);
    assert!(gap >= PLAYER_RADIUS + DESERTER_BODY_RADIUS - 1e-3);
}
