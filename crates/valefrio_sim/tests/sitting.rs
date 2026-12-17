use valefrio_sim::{
    Gait, GroundVector, InteractionTarget, PLAYER_SIT_DOWN_TICKS, PLAYER_STAND_UP_TICKS,
    PlayerCommand, PropKind, REFUGE_BONFIRE_POSITION, Simulation, SimulationEvent,
};

fn walk_toward(simulation: &mut Simulation, target: GroundVector, max_ticks: usize) {
    for _ in 0..max_ticks {
        let delta = target - simulation.player().position;
        if delta.length() < 0.7 {
            break;
        }
        simulation.tick(&[PlayerCommand::Move {
            direction: delta,
            gait: Gait::Run,
        }]);
    }
}

fn first_seat_index(simulation: &Simulation, kind: PropKind) -> usize {
    simulation
        .props()
        .iter()
        .position(|prop| prop.kind == kind)
        .expect("the refuge has this seat")
}

fn finish_sitting(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..300 {
        let tick_events = simulation.tick(&[]);
        let sat = tick_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerSatDown { .. }));
        events.extend(tick_events);
        if sat {
            break;
        }
    }
    events
}

fn finish_standing(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..PLAYER_STAND_UP_TICKS {
        events.extend(simulation.tick(&[]));
    }
    events
}

#[test]
fn walking_near_a_bonfire_bench_offers_it_as_interaction_target() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat_position = simulation.props()[seat_index].position;

    assert_eq!(simulation.interaction_target(), None);

    walk_toward(&mut simulation, seat_position, 300);

    assert_eq!(
        simulation.interaction_target(),
        Some(InteractionTarget::Seat(seat_index))
    );
}

#[test]
fn interacting_near_a_bench_walks_to_the_front_turns_and_sits_without_sliding() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat = simulation.props()[seat_index];

    walk_toward(&mut simulation, seat.position, 300);
    let mut all_events = simulation.tick(&[PlayerCommand::Interact]);
    assert_eq!(simulation.interaction_target(), None);

    all_events.extend(finish_sitting(&mut simulation));

    let expected_facing = (REFUGE_BONFIRE_POSITION - seat.position).normalized();
    assert!(simulation.is_seated());
    assert_eq!(simulation.player().position, seat.seat_approach_position());
    assert_eq!(simulation.player().facing, expected_facing);
    assert_eq!(
        simulation.interaction_target(),
        Some(InteractionTarget::StandUp)
    );
    assert!(all_events.contains(&SimulationEvent::PlayerSittingDown {
        position: seat.seat_approach_position(),
        facing: expected_facing,
    }));
    assert!(all_events.contains(&SimulationEvent::PlayerSatDown {
        position: seat.seat_approach_position(),
        facing: expected_facing,
    }));
}

#[test]
fn interacting_while_seated_stands_the_hero_up_in_place_after_the_clip_duration() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat = simulation.props()[seat_index];

    walk_toward(&mut simulation, seat.position, 300);
    simulation.tick(&[PlayerCommand::Interact]);
    finish_sitting(&mut simulation);

    let start_events = simulation.tick(&[PlayerCommand::Interact]);
    assert!(simulation.is_seated());
    assert_eq!(simulation.interaction_target(), None);
    assert!(
        start_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerStandingUp { .. }))
    );

    let end_events = finish_standing(&mut simulation);
    assert!(!simulation.is_seated());
    assert_eq!(simulation.player().position, seat.seat_approach_position());
    assert!(
        end_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerStoodUp { .. }))
    );
}

#[test]
fn moving_while_seated_starts_standing_up_and_allows_walking_afterward() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat = simulation.props()[seat_index];

    walk_toward(&mut simulation, seat.position, 300);
    simulation.tick(&[PlayerCommand::Interact]);
    finish_sitting(&mut simulation);

    let start_events = simulation.tick(&[PlayerCommand::Move {
        direction: GroundVector::new(0.0, 1.0),
        gait: Gait::Walk,
    }]);
    assert!(
        start_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerStandingUp { .. }))
    );

    finish_standing(&mut simulation);
    let walk_events = simulation.tick(&[PlayerCommand::Move {
        direction: GroundVector::new(0.0, 1.0),
        gait: Gait::Walk,
    }]);
    assert!(!simulation.is_seated());
    assert!(
        walk_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerMoved { .. }))
    );
}

#[test]
fn attacks_guard_and_aim_are_ignored_while_seated() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat = simulation.props()[seat_index];

    walk_toward(&mut simulation, seat.position, 300);
    simulation.tick(&[PlayerCommand::Interact]);
    finish_sitting(&mut simulation);
    let seated_facing = simulation.player().facing;

    let events = simulation.tick(&[
        PlayerCommand::Aim {
            direction: GroundVector::new(1.0, 0.0),
        },
        PlayerCommand::Guard,
        PlayerCommand::Attack,
        PlayerCommand::HeavyAttack,
    ]);

    assert!(simulation.is_seated());
    assert_eq!(simulation.player().facing, seated_facing);
    assert!(!simulation.player().guarding);
    assert!(
        events
            .iter()
            .all(|event| matches!(event, SimulationEvent::StaminaChanged { .. }))
    );
}

#[test]
fn sitting_down_takes_the_exact_configured_duration_once_in_position() {
    let mut simulation = Simulation::at_refuge();
    let seat_index = first_seat_index(&simulation, PropKind::StumpSeat);
    let seat = simulation.props()[seat_index];

    walk_toward(&mut simulation, seat.position, 300);
    simulation.tick(&[PlayerCommand::Interact]);
    for _ in 0..200 {
        let events = simulation.tick(&[]);
        if events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerSittingDown { .. }))
        {
            break;
        }
    }
    for _ in 0..PLAYER_SIT_DOWN_TICKS - 1 {
        let events = simulation.tick(&[]);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, SimulationEvent::PlayerSatDown { .. }))
        );
    }
    let last_events = simulation.tick(&[]);
    assert!(
        last_events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerSatDown { .. }))
    );
}
