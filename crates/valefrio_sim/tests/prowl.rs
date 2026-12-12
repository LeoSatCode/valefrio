use valefrio_sim::{
    CHEST_LID_OPEN_TICKS, CONTAINER_UNLOCK_TICKS, Container, ContainerId, ContainerKind, Creature,
    CreatureId, CreatureKind, Gait, GroundVector, LURKER_PROWL_SPEED, PlayerCommand, Simulation,
    SimulationEvent,
};

const HALL_CHEST: ContainerId = ContainerId(1);
const PROWL_TIMEOUT_TICKS: usize = 3600;
const _: () = assert!(LURKER_PROWL_SPEED < valefrio_sim::PLAYER_RUN_SPEED);

fn hall_chest_position(simulation: &Simulation) -> GroundVector {
    simulation
        .container(HALL_CHEST)
        .expect("the hall chest should exist")
        .position
}

fn beside_hall_chest() -> Simulation {
    let mut simulation = Simulation::new();
    let chest = hall_chest_position(&simulation);
    simulation.player_mut().position = chest + GroundVector::new(1.0, 0.0);
    simulation
}

fn open_chest(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = simulation.tick(&[PlayerCommand::Interact]);
    for _ in 0..CONTAINER_UNLOCK_TICKS + CHEST_LID_OPEN_TICKS {
        events.extend(simulation.tick(&[]));
    }
    events
}

fn prowl_positions(simulation: &mut Simulation) -> Vec<GroundVector> {
    let mut positions = Vec::new();
    for _ in 0..PROWL_TIMEOUT_TICKS {
        let events = simulation.tick(&[]);
        for event in &events {
            match *event {
                SimulationEvent::CreatureMoved {
                    creature_id: CreatureId(2),
                    position,
                    ..
                } => positions.push(position),
                SimulationEvent::CreatureVanished {
                    creature_id: CreatureId(2),
                } => return positions,
                _ => {}
            }
        }
    }
    panic!("the prowl never ended");
}

#[test]
fn the_prowl_starts_inside_the_crack_where_the_crossing_vanished() {
    let simulation = Simulation::new();
    let crack = simulation
        .wall_cracks()
        .iter()
        .find(|crack| crack.position == GroundVector::new(10.0, -2.5))
        .expect("the hall crack should exist");

    let mut simulation = beside_hall_chest();
    let events = open_chest(&mut simulation);

    let start = events
        .iter()
        .find_map(|event| match *event {
            SimulationEvent::CreatureAppeared { position, .. } => Some(position),
            _ => None,
        })
        .expect("the prowl should appear");
    assert!(start.distance_to(crack.position) < 1.0);
}

#[test]
fn an_unseen_lurker_starts_prowling_when_the_hall_chest_lid_starts_to_lift() {
    let mut simulation = beside_hall_chest();

    let events = open_chest(&mut simulation);

    let lid = events
        .iter()
        .position(|event| matches!(event, SimulationEvent::ContainerOpening { .. }))
        .expect("the lid should start to lift");
    let appeared = events
        .iter()
        .position(|event| {
            matches!(
                event,
                SimulationEvent::CreatureAppeared {
                    kind: CreatureKind::Lurker,
                    hidden: true,
                    ..
                }
            )
        })
        .expect("an unseen lurker should appear");
    assert!(appeared > lid);
    assert!(
        simulation
            .creatures()
            .iter()
            .any(|creature| creature.hidden)
    );
}

#[test]
fn opening_another_container_does_not_wake_the_prowl() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::ZERO;
    simulation.spawn_container(
        Container::new(
            ContainerId(40),
            ContainerKind::Chest,
            GroundVector::new(0.6, 0.0),
        )
        .with_lock(),
    );

    let events = open_chest(&mut simulation);

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureAppeared { .. }))
    );
}

#[test]
fn the_prowl_circles_more_than_half_around_the_player_and_walks_away_into_the_dark() {
    let mut simulation = beside_hall_chest();
    open_chest(&mut simulation);
    let player = simulation.player().position;

    let positions = prowl_positions(&mut simulation);

    let bearings: Vec<f32> = positions
        .iter()
        .map(|position| (position.z - player.z).atan2(position.x - player.x))
        .collect();
    let mut swept = 0.0_f32;
    let mut widest_sweep = 0.0_f32;
    for pair in bearings.windows(2) {
        let turn = pair[1] - pair[0];
        swept +=
            (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        widest_sweep = widest_sweep.max(swept.abs());
    }
    assert!(widest_sweep > std::f32::consts::PI);
    assert!(
        positions
            .iter()
            .all(|position| position.distance_to(player) > 3.0)
    );
    let last = positions.last().expect("the prowl should move");
    assert!(last.distance_to(player) > 8.0);
}

#[test]
fn an_unseen_creature_never_blocks_the_player() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::ZERO;
    simulation.spawn_creature(
        Creature::new(
            CreatureId(7),
            CreatureKind::Lurker,
            GroundVector::new(1.5, 0.0),
        )
        .hidden(),
    );

    for _ in 0..60 {
        simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(1.0, 0.0),
            gait: Gait::Walk,
        }]);
    }

    assert!(simulation.player().position.x > 1.5);
}
