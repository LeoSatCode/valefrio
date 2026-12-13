use valefrio_sim::{
    AreaKind, Creature, CreatureId, CreatureKind, GroundVector, LURKER_DASH_SPEED,
    PLAYER_RUN_SPEED, Simulation, SimulationEvent, TICK_SECONDS, Trigger, TriggerAction,
    TriggerCondition, TriggerId, WallCrack,
};

const DASH_TIMEOUT_TICKS: usize = 1200;
const _: () = assert!(LURKER_DASH_SPEED > PLAYER_RUN_SPEED);

struct Area {
    min: GroundVector,
    max: GroundVector,
}

impl Area {
    fn contains(&self, position: GroundVector) -> bool {
        (self.min.x..=self.max.x).contains(&position.x)
            && (self.min.z..=self.max.z).contains(&position.z)
    }
}

fn lurkers(simulation: &Simulation) -> Vec<Creature> {
    simulation
        .creatures()
        .iter()
        .copied()
        .filter(|creature| creature.kind == CreatureKind::Lurker)
        .collect()
}

fn crossing_trigger(simulation: &Simulation) -> &Trigger {
    simulation
        .triggers()
        .iter()
        .find(|trigger| trigger.id == TriggerId(1))
        .expect("the test level should have the lurker crossing")
}

fn crossing_area(simulation: &Simulation) -> Area {
    match crossing_trigger(simulation).condition {
        TriggerCondition::PlayerEnters { min, max } => Area { min, max },
        TriggerCondition::ContainerOpening { .. } => panic!("the crossing waits for the player"),
    }
}

fn crossing_route(simulation: &Simulation) -> Vec<GroundVector> {
    match &crossing_trigger(simulation).action {
        TriggerAction::CreatureDash { route, .. } => route.clone(),
        TriggerAction::UnlockRunning => panic!("the crossing sends the lurker"),
    }
}

fn step_into_crossing(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let area = crossing_area(simulation);
    let inside = (area.min + area.max) * 0.5;
    simulation.player_mut().position = inside;
    simulation.tick(&[])
}

fn run_until_vanished(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..DASH_TIMEOUT_TICKS {
        let tick = simulation.tick(&[]);
        let vanished = tick
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureVanished { .. }));
        events.extend(tick);
        if vanished {
            return events;
        }
    }
    panic!("the creature never vanished");
}

fn nearest_crack(simulation: &Simulation, point: GroundVector) -> WallCrack {
    *simulation
        .wall_cracks()
        .iter()
        .min_by(|first, second| {
            first
                .position
                .distance_to(point)
                .total_cmp(&second.position.distance_to(point))
        })
        .expect("the test level should have wall cracks")
}

#[test]
fn nothing_appears_before_the_player_reaches_the_trigger() {
    let mut simulation = Simulation::new();

    let events = simulation.tick(&[]);

    assert!(events.is_empty());
    assert!(lurkers(&simulation).is_empty());
}

#[test]
fn the_crossing_fires_in_the_corridor_a_few_steps_before_the_middle_room() {
    let simulation = Simulation::new();
    let trigger = crossing_area(&simulation);
    let middle_room = simulation
        .layout()
        .rooms()
        .find(|room| room.contains(GroundVector::new(21.5, 0.0)))
        .expect("the middle room should exist");

    let corridor = simulation
        .layout()
        .areas()
        .iter()
        .find(|area| area.kind == AreaKind::Corridor && area.contains(trigger.min))
        .expect("the trigger should lie in a corridor");
    let steps_before_room = trigger.min.z - middle_room.max.z;

    assert!(!trigger.contains(simulation.player().position));
    assert!(corridor.contains(trigger.max));
    assert!((2.0..=5.0).contains(&steps_before_room));
}

#[test]
fn entering_the_trigger_makes_the_lurker_burst_out_of_the_middle_room_crack() {
    let mut simulation = Simulation::new();

    let events = step_into_crossing(&mut simulation);

    let appeared = events.iter().find_map(|event| match *event {
        SimulationEvent::CreatureAppeared { kind, position, .. } => Some((kind, position)),
        _ => None,
    });
    let (kind, position) = appeared.expect("the lurker should appear");
    let crack = nearest_crack(&simulation, position);
    assert_eq!(kind, CreatureKind::Lurker);
    assert!(position.distance_to(crack.position) < 0.5);
    assert!(events.contains(&SimulationEvent::TriggerFired {
        trigger_id: TriggerId(1)
    }));
    assert_eq!(lurkers(&simulation).len(), 1);
}

#[test]
fn a_trigger_fires_only_once() {
    let mut simulation = Simulation::new();
    step_into_crossing(&mut simulation);
    run_until_vanished(&mut simulation);

    let events = step_into_crossing(&mut simulation);

    assert!(events.is_empty());
    assert!(lurkers(&simulation).is_empty());
}

#[test]
fn the_lurker_dashes_faster_than_the_player_can_run() {
    let mut simulation = Simulation::new();
    step_into_crossing(&mut simulation);
    let before = lurkers(&simulation)[0].position;

    simulation.tick(&[]);

    let travelled = lurkers(&simulation)[0].position.distance_to(before);
    assert!((travelled - LURKER_DASH_SPEED * TICK_SECONDS).abs() < 1e-4);
}

#[test]
fn the_lurker_crosses_from_right_to_left_in_front_of_the_player() {
    let mut simulation = Simulation::new();
    step_into_crossing(&mut simulation);
    let player = simulation.player().position;

    let events = run_until_vanished(&mut simulation);

    let positions: Vec<GroundVector> = events
        .iter()
        .filter_map(|event| match *event {
            SimulationEvent::CreatureMoved { position, .. } => Some(position),
            _ => None,
        })
        .collect();
    let start = positions.first().expect("the lurker should move");
    assert!(start.x > player.x);
    assert!(positions.iter().any(|position| position.x < player.x - 5.0));
    assert!(positions.iter().all(|position| position.z < player.z));
}

#[test]
fn the_lurker_vanishes_into_the_hall_crack_at_the_end_of_its_route() {
    let mut simulation = Simulation::new();
    step_into_crossing(&mut simulation);
    let route = crossing_route(&simulation);

    let events = run_until_vanished(&mut simulation);

    let last = route.last().copied().expect("the route has an end");
    let crack = nearest_crack(&simulation, last);
    let hall = simulation
        .layout()
        .rooms()
        .find(|room| room.contains(GroundVector::ZERO))
        .expect("the main hall should exist");
    assert!(last.distance_to(crack.position) < 1.0);
    assert!(hall.contains(crack.position));
    assert!(events.contains(&SimulationEvent::CreatureVanished {
        creature_id: CreatureId(1)
    }));
    assert!(lurkers(&simulation).is_empty());
}

#[test]
fn every_wall_crack_opens_from_a_wall_onto_the_floor() {
    let simulation = Simulation::new();

    for crack in simulation.wall_cracks() {
        let in_front = crack.position + crack.facing * 0.5;
        let behind = crack.position - crack.facing * 0.5;
        assert!(simulation.layout().is_walkable(in_front), "{crack:?}");
        assert!(!simulation.layout().is_walkable(behind), "{crack:?}");
    }
}

#[test]
fn a_custom_trigger_can_send_any_creature_along_any_route() {
    let mut simulation = common_hall();
    let route = vec![GroundVector::new(0.0, -2.0), GroundVector::new(0.0, -2.5)];
    simulation.spawn_trigger(Trigger::new(
        TriggerId(9),
        TriggerCondition::player_enters(GroundVector::new(-1.0, -1.0), GroundVector::new(1.0, 1.0)),
        TriggerAction::CreatureDash {
            creature: Creature::new(CreatureId(9), CreatureKind::Lurker, route[0]),
            route: route.clone(),
            speed: 1.0,
        },
    ));

    let events = simulation.tick(&[]);

    assert!(events.contains(&SimulationEvent::TriggerFired {
        trigger_id: TriggerId(9)
    }));
    let lurker = lurkers(&simulation)[0];
    assert!(lurker.facing.z < -0.99);
}

fn common_hall() -> Simulation {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::ZERO;
    simulation
}
