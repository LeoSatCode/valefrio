use valefrio_sim::{
    DEFAULT_INVENTORY_CAPACITY, EquipmentError, EquipmentItem, EquipmentSlot, Inventory,
    ItemInstanceId, ItemKind, PlayerCommand, Simulation, SimulationEvent,
};

#[test]
fn starter_loadout_equips_starter_armor_and_greatsword_with_empty_head() {
    let simulation = Simulation::new();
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
        Some(ItemKind::GreatSword)
    );
    assert!(simulation.player().inventory.items().is_empty());
}

#[test]
fn unequipping_and_reequipping_moves_item_between_loadout_and_inventory() {
    let mut simulation = Simulation::new();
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
    let mut simulation = Simulation::new();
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
    let mut simulation = Simulation::new();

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
    let mut simulation = Simulation::new();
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
