mod common;

use valefrio_sim::{
    AttackError, EquipmentSlot, Gait, GroundVector, ItemKind, PlayerCommand, Simulation,
    SimulationEvent,
};

fn unarmed_simulation() -> Simulation {
    let mut simulation = common::in_main_hall();
    let unequipped = simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Weapon,
    }]);
    assert!(matches!(
        unequipped.as_slice(),
        [SimulationEvent::SlotUnequipped {
            slot: EquipmentSlot::Weapon,
            ..
        }]
    ));
    simulation
}

#[test]
fn attacking_without_a_weapon_is_rejected() {
    let mut simulation = unarmed_simulation();

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert_eq!(
        events,
        vec![SimulationEvent::AttackRejected {
            reason: AttackError::NoWeaponEquipped
        }]
    );
    assert_eq!(simulation.player().attack_ticks_left, 0);
}

#[test]
fn a_rejected_attack_does_not_stop_the_player_from_walking() {
    let mut simulation = unarmed_simulation();
    let direction = GroundVector::new(1.0, 0.0);

    let events = simulation.tick(&[
        PlayerCommand::Attack,
        PlayerCommand::Move {
            direction,
            gait: Gait::Walk,
        },
    ]);

    assert!(matches!(
        events.as_slice(),
        [
            SimulationEvent::AttackRejected { .. },
            SimulationEvent::PlayerMoved { .. }
        ]
    ));
    assert!(simulation.player().moving);
}

#[test]
fn re_equipping_the_weapon_allows_attacking_again() {
    let mut simulation = unarmed_simulation();
    let sword = simulation
        .player()
        .inventory
        .items()
        .first()
        .map(|item| item.id)
        .expect("the sword went to the bag");
    simulation.tick(&[PlayerCommand::EquipItem { item_id: sword }]);

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert!(
        events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerAttacked { .. }))
    );
}

#[test]
fn the_attack_reports_the_equipped_weapon() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerAttacked {
            weapon: ItemKind::ShortSword,
            ..
        }
    )));
}
