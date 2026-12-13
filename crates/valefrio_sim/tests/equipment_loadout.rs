mod common;

use valefrio_sim::{
    DEFAULT_INVENTORY_CAPACITY, EquipmentError, EquipmentItem, EquipmentSlot, Inventory,
    ItemInstanceId, ItemKind, PlayerCommand, SimulationEvent,
};

#[test]
fn starter_loadout_equips_starter_armor_sword_and_shield_with_empty_head() {
    let simulation = common::in_main_hall();
    let loadout = &simulation.player().loadout;

    assert!(loadout.equipped(EquipmentSlot::Head).is_none());
    assert_eq!(
        loadout.equipped(EquipmentSlot::Torso).map(|item| item.kind),
        Some(ItemKind::RustyTorso)
    );
    assert_eq!(
        loadout
            .equipped(EquipmentSlot::Shoulders)
            .map(|item| item.kind),
        Some(ItemKind::RustyShoulders)
    );
    assert_eq!(
        loadout.equipped(EquipmentSlot::Hands).map(|item| item.kind),
        Some(ItemKind::RustyGloves)
    );
    assert_eq!(
        loadout.equipped(EquipmentSlot::Legs).map(|item| item.kind),
        Some(ItemKind::OldPants)
    );
    assert_eq!(
        loadout.equipped(EquipmentSlot::Feet).map(|item| item.kind),
        Some(ItemKind::RustyBoots)
    );
    assert_eq!(
        loadout
            .equipped(EquipmentSlot::Weapon)
            .map(|item| item.kind),
        Some(ItemKind::ShortSword)
    );
    assert_eq!(
        loadout
            .equipped(EquipmentSlot::OffHand)
            .map(|item| item.kind),
        Some(ItemKind::CrackedShield)
    );
    assert!(simulation.player().inventory.items().is_empty());
}

#[test]
fn unequipping_and_reequipping_moves_item_between_loadout_and_inventory() {
    let mut simulation = common::in_main_hall();
    let torso = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Torso)
        .unwrap();

    let unequip_events = simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Torso,
    }]);
    assert_eq!(
        unequip_events,
        vec![SimulationEvent::SlotUnequipped {
            slot: EquipmentSlot::Torso,
            item: torso,
        }]
    );
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Torso)
            .is_none()
    );
    assert_eq!(simulation.player().inventory.items(), &[torso]);

    let equip_events = simulation.tick(&[PlayerCommand::EquipItem { item_id: torso.id }]);
    assert_eq!(
        equip_events,
        vec![SimulationEvent::ItemEquipped {
            slot: EquipmentSlot::Torso,
            item: torso,
            replaced: None,
        }]
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Torso),
        Some(torso)
    );
    assert!(simulation.player().inventory.items().is_empty());
}

#[test]
fn equipping_into_occupied_slot_swaps_with_inventory_even_when_full() {
    let mut simulation = common::in_main_hall();
    let starter_weapon = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();
    let upgraded_weapon = EquipmentItem::new(ItemInstanceId(99), ItemKind::GreatSword, 3);

    simulation.player_mut().inventory = Inventory::new(1);
    simulation
        .player_mut()
        .inventory
        .add(upgraded_weapon)
        .unwrap();

    let events = simulation.tick(&[PlayerCommand::EquipItem {
        item_id: upgraded_weapon.id,
    }]);
    assert_eq!(
        events,
        vec![SimulationEvent::ItemEquipped {
            slot: EquipmentSlot::Weapon,
            item: upgraded_weapon,
            replaced: Some(starter_weapon),
        }]
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        Some(upgraded_weapon)
    );
    assert_eq!(simulation.player().inventory.items(), &[starter_weapon]);
}

#[test]
fn invalid_equipment_commands_are_rejected() {
    let mut simulation = common::in_main_hall();

    let empty_head = simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Head,
    }]);
    assert_eq!(
        empty_head,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotEmpty,
        }]
    );

    let missing_item = simulation.tick(&[PlayerCommand::EquipItem {
        item_id: ItemInstanceId(999),
    }]);
    assert_eq!(
        missing_item,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ItemNotInInventory,
        }]
    );

    simulation.player_mut().inventory = Inventory::new(0);
    let full_inventory = simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Feet,
    }]);
    assert_eq!(
        full_inventory,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::InventoryFull,
        }]
    );
}

#[test]
fn equipment_changes_are_rejected_during_an_attack() {
    let mut simulation = common::in_main_hall();
    simulation.tick(&[PlayerCommand::Attack]);

    let events = simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Weapon,
    }]);
    assert_eq!(
        events,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Weapon)
            .is_some()
    );
    assert_eq!(
        simulation.player().inventory.capacity(),
        DEFAULT_INVENTORY_CAPACITY
    );
}

#[test]
fn sorting_inventory_orders_items_by_equipment_type_and_level() {
    let mut simulation = common::in_main_hall();
    let sword = EquipmentItem::new(ItemInstanceId(10), ItemKind::GreatSword, 2);
    let boots = EquipmentItem::new(ItemInstanceId(11), ItemKind::RustyBoots, 1);
    let torso_low = EquipmentItem::new(ItemInstanceId(12), ItemKind::RustyTorso, 1);
    let gloves = EquipmentItem::new(ItemInstanceId(13), ItemKind::RustyGloves, 3);
    let torso_high = EquipmentItem::new(ItemInstanceId(14), ItemKind::RustyTorso, 4);
    let pants = EquipmentItem::new(ItemInstanceId(15), ItemKind::OldPants, 2);

    for item in [sword, boots, torso_low, gloves, torso_high, pants] {
        simulation.player_mut().inventory.add(item).unwrap();
    }

    let events = simulation.tick(&[PlayerCommand::SortInventory]);
    assert_eq!(events, vec![SimulationEvent::InventorySorted]);
    assert_eq!(
        simulation.player().inventory.items(),
        vec![sword, torso_high, torso_low, gloves, pants, boots]
    );

    simulation.tick(&[PlayerCommand::Attack]);
    let busy = simulation.tick(&[PlayerCommand::SortInventory]);
    assert_eq!(
        busy,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
}

#[test]
fn moving_and_unequipping_to_specific_inventory_slots_preserves_positions() {
    let mut simulation = common::in_main_hall();
    let sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();
    let boots = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Feet)
        .unwrap();

    let unequip_boots = simulation.tick(&[PlayerCommand::UnequipToSlot {
        slot: EquipmentSlot::Feet,
        target_slot: 5,
    }]);
    assert_eq!(
        unequip_boots,
        vec![SimulationEvent::SlotUnequipped {
            slot: EquipmentSlot::Feet,
            item: boots,
        }]
    );
    assert_eq!(simulation.player().inventory.get(0), None);
    assert_eq!(simulation.player().inventory.get(5), Some(boots));

    let move_to_empty = simulation.tick(&[PlayerCommand::MoveInventorySlot { from: 5, to: 11 }]);
    assert_eq!(
        move_to_empty,
        vec![SimulationEvent::InventorySlotMoved { from: 5, to: 11 }]
    );
    assert_eq!(simulation.player().inventory.get(5), None);
    assert_eq!(simulation.player().inventory.get(11), Some(boots));

    simulation.tick(&[PlayerCommand::UnequipToSlot {
        slot: EquipmentSlot::Weapon,
        target_slot: 2,
    }]);
    assert_eq!(simulation.player().inventory.get(2), Some(sword));

    let swap_slots = simulation.tick(&[PlayerCommand::MoveInventorySlot { from: 11, to: 2 }]);
    assert_eq!(
        swap_slots,
        vec![SimulationEvent::InventorySlotMoved { from: 11, to: 2 }]
    );
    assert_eq!(simulation.player().inventory.get(2), Some(boots));
    assert_eq!(simulation.player().inventory.get(11), Some(sword));

    let upgrade_sword = EquipmentItem::new(ItemInstanceId(901), ItemKind::GreatSword, 4);
    simulation
        .player_mut()
        .inventory
        .place_at(7, upgrade_sword)
        .unwrap();
    simulation.tick(&[PlayerCommand::EquipItem {
        item_id: upgrade_sword.id,
    }]);
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        Some(upgrade_sword)
    );

    let swap_equipped_with_slot = simulation.tick(&[PlayerCommand::UnequipToSlot {
        slot: EquipmentSlot::Weapon,
        target_slot: 11,
    }]);
    assert_eq!(
        swap_equipped_with_slot,
        vec![SimulationEvent::ItemEquipped {
            slot: EquipmentSlot::Weapon,
            item: sword,
            replaced: Some(upgrade_sword),
        }]
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        Some(sword)
    );
    assert_eq!(simulation.player().inventory.get(11), Some(upgrade_sword));

    let incompatible_occupied = simulation.tick(&[PlayerCommand::UnequipToSlot {
        slot: EquipmentSlot::Weapon,
        target_slot: 2,
    }]);
    assert_eq!(
        incompatible_occupied,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotOccupied,
        }]
    );

    let invalid_slot = simulation.tick(&[PlayerCommand::MoveInventorySlot {
        from: 0,
        to: DEFAULT_INVENTORY_CAPACITY,
    }]);
    assert_eq!(
        invalid_slot,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::InvalidSlot,
        }]
    );

    let empty_origin = simulation.tick(&[PlayerCommand::MoveInventorySlot { from: 0, to: 1 }]);
    assert_eq!(
        empty_origin,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotEmpty,
        }]
    );

    simulation.tick(&[PlayerCommand::Attack]);
    let busy = simulation.tick(&[PlayerCommand::MoveInventorySlot { from: 2, to: 0 }]);
    assert_eq!(
        busy,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
}

#[test]
fn the_shield_goes_to_the_off_hand_and_leaves_the_sword_in_place() {
    let mut simulation = common::in_main_hall();
    let shield = simulation
        .player_mut()
        .loadout
        .unequip(EquipmentSlot::OffHand)
        .expect("the starter kit carries a shield");
    simulation
        .player_mut()
        .inventory
        .add(shield)
        .expect("the saddlebag has room");

    let events = simulation.tick(&[PlayerCommand::EquipItem { item_id: shield.id }]);

    assert!(matches!(
        events.as_slice(),
        [SimulationEvent::ItemEquipped { .. }]
    ));
    let loadout = &simulation.player().loadout;
    assert_eq!(
        loadout
            .equipped(EquipmentSlot::OffHand)
            .map(|item| item.kind),
        Some(ItemKind::CrackedShield)
    );
    assert_eq!(
        loadout
            .equipped(EquipmentSlot::Weapon)
            .map(|item| item.kind),
        Some(ItemKind::ShortSword)
    );
    assert_eq!(ItemKind::CrackedShield.slot(), EquipmentSlot::OffHand);
}
