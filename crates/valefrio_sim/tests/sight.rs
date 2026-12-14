use valefrio_sim::{
    Collider, Creature, CreatureAction, CreatureId, CreatureKind, GroundVector, Obstacle,
    PLAYER_SIGHT_RANGE, Simulation, SimulationEvent,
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

fn wall_between_player_and_deserter(simulation: &mut Simulation) {
    let deserter = deserter(simulation).position;
    let player = simulation.player().position;
    simulation.spawn_obstacle(Obstacle::new(
        (deserter + player) * 0.5,
        0.0,
        Collider::Box {
            half_extents: GroundVector::new(1.5, 0.2),
        },
    ));
}

fn sighted(events: &[SimulationEvent], id: CreatureId) -> bool {
    events.iter().any(|event| {
        matches!(event, SimulationEvent::CreatureSighted { creature_id } if *creature_id == id)
    })
}

fn lost_from_sight(events: &[SimulationEvent], id: CreatureId) -> bool {
    events.iter().any(|event| {
        matches!(event, SimulationEvent::CreatureLostFromSight { creature_id } if *creature_id == id)
    })
}

#[test]
fn a_creature_within_sight_range_with_nothing_between_is_sighted() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    let id = deserter(&simulation).id;

    let events = simulation.tick(&[]);

    assert!(sighted(&events, id));
    assert!(simulation.creature_in_sight(id));
}

#[test]
fn a_creature_is_sighted_only_once_while_it_stays_in_view() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    let id = deserter(&simulation).id;
    simulation.tick(&[]);

    let events = simulation.tick(&[]);

    assert!(!sighted(&events, id));
    assert!(simulation.creature_in_sight(id));
}

#[test]
fn a_creature_beyond_sight_range_is_not_sighted() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, PLAYER_SIGHT_RANGE + 1.0));
    let id = deserter(&simulation).id;

    let events = simulation.tick(&[]);

    assert!(!sighted(&events, id));
    assert!(!simulation.creature_in_sight(id));
}

#[test]
fn a_wall_between_the_player_and_a_creature_hides_it() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    wall_between_player_and_deserter(&mut simulation);
    let id = deserter(&simulation).id;

    let events = simulation.tick(&[]);

    assert!(!sighted(&events, id));
    assert!(!simulation.creature_in_sight(id));
}

#[test]
fn a_creature_that_leaves_sight_range_is_lost_from_sight() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    let id = deserter(&simulation).id;
    simulation.tick(&[]);
    let far_away =
        deserter(&simulation).position + GroundVector::new(0.0, PLAYER_SIGHT_RANGE + 2.0);
    simulation.player_mut().position = far_away;

    let events = simulation.tick(&[]);

    assert!(lost_from_sight(&events, id));
    assert!(!simulation.creature_in_sight(id));
}

#[test]
fn a_hidden_creature_is_never_sighted() {
    let mut simulation = Simulation::new();
    let near = simulation.player().position + GroundVector::new(1.5, 0.0);
    let id = CreatureId(50);
    simulation.spawn_creature(Creature::new(id, CreatureKind::Lurker, near).hidden());

    let events = simulation.tick(&[]);

    assert!(!sighted(&events, id));
    assert!(!simulation.creature_in_sight(id));
}

#[test]
fn a_creature_on_a_scripted_dash_is_sighted_even_out_of_sight_range() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::new(22.0, 7.8);

    let events = simulation.tick(&[]);
    let lurker = events
        .iter()
        .find_map(|event| match event {
            SimulationEvent::CreatureAppeared { creature_id, .. } => Some(*creature_id),
            _ => None,
        })
        .expect("the crossing should start when the player reaches the corridor");
    let position = simulation
        .creature(lurker)
        .expect("the lurker should be on its dash")
        .position;

    assert!(simulation.player().position.distance_to(position) > PLAYER_SIGHT_RANGE);
    assert!(sighted(&events, lurker));
}

#[test]
fn the_deserter_does_not_notice_a_player_behind_a_wall() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    wall_between_player_and_deserter(&mut simulation);
    let id = deserter(&simulation).id;

    for _ in 0..120 {
        simulation.tick(&[]);
    }

    assert_eq!(
        simulation
            .fighter(id)
            .expect("the deserter should fight")
            .action,
        CreatureAction::Idle
    );
}

#[test]
fn the_deserter_notices_a_player_in_plain_view() {
    let mut simulation = player_near_deserter(GroundVector::new(0.0, 4.0));
    let id = deserter(&simulation).id;

    simulation.tick(&[]);

    assert_eq!(
        simulation
            .fighter(id)
            .expect("the deserter should fight")
            .action,
        CreatureAction::Approach
    );
}

#[test]
fn the_dungeon_walls_hide_a_creature_around_a_corner() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::new(11.0, 1.0);
    let around_the_corner = GroundVector::new(8.0, -4.0);
    let in_the_doorway = GroundVector::new(8.0, 1.0);
    let hidden_id = CreatureId(50);
    let visible_id = CreatureId(51);
    simulation.spawn_creature(Creature::new(
        hidden_id,
        CreatureKind::Lurker,
        around_the_corner,
    ));
    simulation.spawn_creature(Creature::new(
        visible_id,
        CreatureKind::Lurker,
        in_the_doorway,
    ));

    simulation.tick(&[]);

    assert!(!simulation.creature_in_sight(hidden_id));
    assert!(simulation.creature_in_sight(visible_id));
}
