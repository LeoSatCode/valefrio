mod common;

use valefrio_sim::{
    CHEST_LID_OPEN_TICKS, CONTAINER_UNLOCK_TICKS, Container, ContainerId, ContainerKind,
    EquipmentError, EquipmentSlot, Gait, GroundVector, PlayerCommand, Simulation, SimulationEvent,
};

const CHEST: ContainerId = ContainerId(70);

fn simulation_beside_locked_chest() -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_container(
        Container::new(CHEST, ContainerKind::Chest, GroundVector::new(0.6, 0.0)).with_lock(),
    );
    simulation
}

fn tick_idle(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(simulation.tick(&[]));
    }
    events
}

#[test]
fn the_test_room_chest_starts_locked() {
    let simulation = common::in_main_hall();
    let chest = simulation
        .containers()
        .iter()
        .find(|container| container.kind == ContainerKind::Chest)
        .expect("the test room has a chest");
    assert!(chest.locked);
}

#[test]
fn a_locked_chest_drops_its_lock_then_lifts_the_lid_then_opens() {
    let mut simulation = simulation_beside_locked_chest();

    let started = simulation.tick(&[PlayerCommand::Interact]);
    assert_eq!(
        started,
        vec![SimulationEvent::ContainerUnlocked {
            container_id: CHEST
        }]
    );
    assert!(!simulation.container(CHEST).unwrap().locked);

    assert!(tick_idle(&mut simulation, CONTAINER_UNLOCK_TICKS - 1).is_empty());
    assert_eq!(
        simulation.tick(&[]),
        vec![SimulationEvent::ContainerOpening {
            container_id: CHEST
        }]
    );

    assert!(tick_idle(&mut simulation, CHEST_LID_OPEN_TICKS - 1).is_empty());
    assert!(simulation.open_container_id().is_none());
    assert_eq!(
        simulation.tick(&[]),
        vec![SimulationEvent::ContainerOpened {
            container_id: CHEST,
            kind: ContainerKind::Chest,
        }]
    );
    assert_eq!(simulation.open_container_id(), Some(CHEST));
}

#[test]
fn an_unlocked_chest_only_waits_for_the_lid() {
    let mut simulation = simulation_beside_locked_chest();
    simulation.tick(&[PlayerCommand::Interact]);
    tick_idle(
        &mut simulation,
        CONTAINER_UNLOCK_TICKS + CHEST_LID_OPEN_TICKS,
    );
    simulation.tick(&[PlayerCommand::CloseContainer]);

    let reopened = simulation.tick(&[PlayerCommand::Interact]);
    assert_eq!(
        reopened,
        vec![SimulationEvent::ContainerOpening {
            container_id: CHEST
        }]
    );
    let lid_events = tick_idle(&mut simulation, CHEST_LID_OPEN_TICKS);
    assert_eq!(
        lid_events,
        vec![SimulationEvent::ContainerOpened {
            container_id: CHEST,
            kind: ContainerKind::Chest,
        }]
    );
}

#[test]
fn the_player_is_held_in_place_while_a_chest_opens() {
    let mut simulation = simulation_beside_locked_chest();
    simulation.tick(&[PlayerCommand::Interact]);
    assert!(simulation.is_opening_container());
    assert!(simulation.interaction_target().is_none());

    let start = simulation.player().position;
    let events = simulation.tick(&[
        PlayerCommand::Move {
            direction: GroundVector::new(-1.0, 0.0),
            gait: Gait::Run,
        },
        PlayerCommand::Attack,
        PlayerCommand::UnequipSlot {
            slot: EquipmentSlot::Weapon,
        },
    ]);

    assert_eq!(simulation.player().position, start);
    assert_eq!(simulation.player().attack_ticks_left, 0);
    assert_eq!(
        events,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
}

#[test]
fn a_walking_player_stops_when_starting_to_open_a_chest() {
    let mut simulation = simulation_beside_locked_chest();
    simulation.tick(&[PlayerCommand::Move {
        direction: GroundVector::new(0.0, 1.0),
        gait: Gait::Walk,
    }]);
    let position = simulation.player().position;

    let events = simulation.tick(&[PlayerCommand::Interact]);

    assert_eq!(
        events,
        vec![
            SimulationEvent::ContainerUnlocked {
                container_id: CHEST
            },
            SimulationEvent::PlayerStopped { position },
        ]
    );
    assert!(!simulation.player().moving);
}
