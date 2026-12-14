mod common;

use valefrio_sim::{
    DROP_DISTANCE, EquipmentError, EquipmentItem, EquipmentSlot, GroundItem, GroundVector,
    Inventory, ItemInstanceId, ItemKind, PICKUP_RANGE, PlayerCommand, SHORT_SWORD_SWING,
    SimulationEvent,
};

#[test]
fn dropping_item_moves_it_from_inventory_to_ground_in_front_of_player() {
    let mut simulation = common::in_main_hall();
    let sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();
    simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Weapon,
    }]);

    let events = simulation.tick(&[PlayerCommand::DropItem { item_id: sword.id }]);
    let expected_position = GroundVector::new(0.0, DROP_DISTANCE);

    assert_eq!(
        events,
        vec![SimulationEvent::ItemDropped {
            item: sword,
            position: expected_position,
            from: GroundVector::ZERO,
        }]
    );
    assert!(simulation.player().inventory.items().is_empty());
    assert_eq!(
        simulation.ground_items(),
        &[GroundItem {
            item: sword,
            position: expected_position,
        }]
    );
}

#[test]
fn picking_up_nearest_item_collects_closest_within_range() {
    let mut simulation = common::in_main_hall();
    let far_item = EquipmentItem::new(ItemInstanceId(50), ItemKind::OldPants, 1);
    let close_item = EquipmentItem::new(ItemInstanceId(51), ItemKind::RustyBoots, 2);
    let out_of_range_item = EquipmentItem::new(ItemInstanceId(52), ItemKind::RustyTorso, 1);

    let far_pos = GroundVector::new(PICKUP_RANGE - 0.1, 0.0);
    let close_pos = GroundVector::new(0.4, 0.0);
    let out_pos = GroundVector::new(PICKUP_RANGE + 0.25, 0.0);

    simulation.spawn_ground_item(far_item, far_pos);
    simulation.spawn_ground_item(close_item, close_pos);
    simulation.spawn_ground_item(out_of_range_item, out_pos);

    assert_eq!(
        simulation.nearest_ground_item_in_range(),
        Some(GroundItem {
            item: close_item,
            position: close_pos,
        })
    );

    let first_pickup = simulation.tick(&[PlayerCommand::PickupNearestItem]);
    assert_eq!(
        first_pickup,
        vec![SimulationEvent::ItemPickedUp {
            item: close_item,
            position: close_pos,
        }]
    );
    assert_eq!(simulation.player().inventory.items(), &[close_item]);
    assert_eq!(simulation.ground_items().len(), 2);

    let second_pickup = simulation.tick(&[PlayerCommand::PickupNearestItem]);
    assert_eq!(
        second_pickup,
        vec![SimulationEvent::ItemPickedUp {
            item: far_item,
            position: far_pos,
        }]
    );
    assert_eq!(
        simulation.player().inventory.items(),
        &[close_item, far_item]
    );
    assert_eq!(
        simulation.ground_items(),
        &[GroundItem {
            item: out_of_range_item,
            position: out_pos,
        }]
    );

    let out_of_range_pickup = simulation.tick(&[PlayerCommand::PickupNearestItem]);
    assert_eq!(
        out_of_range_pickup,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::NoItemInRange,
        }]
    );
}

#[test]
fn drop_and_pickup_reject_invalid_states() {
    let mut simulation = common::in_main_hall();

    let missing_drop = simulation.tick(&[PlayerCommand::DropItem {
        item_id: ItemInstanceId(999),
    }]);
    assert_eq!(
        missing_drop,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ItemNotInInventory,
        }]
    );

    let empty_ground_pickup = simulation.tick(&[PlayerCommand::PickupNearestItem]);
    assert_eq!(
        empty_ground_pickup,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::NoItemInRange,
        }]
    );

    let item = EquipmentItem::new(ItemInstanceId(77), ItemKind::RustyGloves, 1);
    simulation.spawn_ground_item(item, GroundVector::new(0.2, 0.0));
    simulation.player_mut().inventory = Inventory::new(0);

    let full_bag_pickup = simulation.tick(&[PlayerCommand::PickupNearestItem]);
    assert_eq!(
        full_bag_pickup,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::InventoryFull,
        }]
    );
    assert_eq!(simulation.ground_items().len(), 1);
}

#[test]
fn drop_and_pickup_are_rejected_during_an_attack() {
    let mut simulation = common::in_main_hall();
    let sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();
    simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Weapon,
    }]);
    let nearby = EquipmentItem::new(ItemInstanceId(88), ItemKind::RustyShoulders, 1);
    simulation.spawn_ground_item(nearby, GroundVector::new(0.3, 0.0));

    simulation.player_mut().attack_ticks_left = SHORT_SWORD_SWING.duration_ticks;
    let events = simulation.tick(&[
        PlayerCommand::DropItem { item_id: sword.id },
        PlayerCommand::PickupNearestItem,
    ]);

    assert_eq!(
        events,
        vec![
            SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            },
            SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            },
        ]
    );
    assert_eq!(simulation.player().inventory.items(), &[sword]);
    assert_eq!(simulation.ground_items().len(), 1);
}

#[test]
fn dropping_equipped_item_unequips_to_ground_even_when_bag_is_full() {
    let mut simulation = common::in_main_hall();
    let sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();
    simulation.player_mut().inventory = Inventory::new(0);

    let events = simulation.tick(&[PlayerCommand::DropEquipped {
        slot: EquipmentSlot::Weapon,
    }]);
    let expected_position = GroundVector::new(0.0, DROP_DISTANCE);
    assert_eq!(
        events,
        vec![
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::Weapon,
                item: sword,
            },
            SimulationEvent::ItemDropped {
                item: sword,
                position: expected_position,
                from: GroundVector::ZERO,
            },
        ]
    );
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Weapon)
            .is_none()
    );
    assert_eq!(
        simulation.ground_items(),
        &[GroundItem {
            item: sword,
            position: expected_position,
        }]
    );

    let empty_slot = simulation.tick(&[PlayerCommand::DropEquipped {
        slot: EquipmentSlot::Head,
    }]);
    assert_eq!(
        empty_slot,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotEmpty,
        }]
    );

    simulation.player_mut().attack_ticks_left = SHORT_SWORD_SWING.duration_ticks;
    let busy = simulation.tick(&[PlayerCommand::DropEquipped {
        slot: EquipmentSlot::Torso,
    }]);
    assert_eq!(
        busy,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Torso)
            .is_some()
    );
}

#[test]
fn a_dropped_item_falls_from_where_the_player_stands() {
    let mut simulation = common::in_main_hall();
    let standing = GroundVector::new(2.0, -3.0);
    simulation.player_mut().position = standing;

    let events = simulation.tick(&[PlayerCommand::DropEquipped {
        slot: EquipmentSlot::Weapon,
    }]);

    let origin = events.iter().find_map(|event| match event {
        SimulationEvent::ItemDropped { from, .. } => Some(*from),
        _ => None,
    });
    assert_eq!(origin, Some(standing));
}
