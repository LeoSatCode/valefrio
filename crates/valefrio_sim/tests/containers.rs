mod common;

use valefrio_sim::{
    CHEST_CAPACITY, CHEST_LID_OPEN_TICKS, CONTAINER_INTERACT_RANGE, CONTAINER_UNLOCK_TICKS,
    Container, ContainerId, ContainerKind, EquipmentError, EquipmentItem, EquipmentSlot, Gait,
    GroundVector, Inventory, ItemInstanceId, ItemKind, LOOT_BAG_CAPACITY, PLAYER_RUN_SPEED,
    PlayerCommand, SHORT_SWORD_SWING, Simulation, SimulationEvent, TICK_SECONDS,
};

fn open_nearest_container(simulation: &mut Simulation) {
    let mut events = simulation.tick(&[PlayerCommand::OpenNearestContainer]);
    for _ in 0..CONTAINER_UNLOCK_TICKS + CHEST_LID_OPEN_TICKS {
        if events
            .iter()
            .any(|event| matches!(event, SimulationEvent::ContainerOpened { .. }))
        {
            return;
        }
        events = simulation.tick(&[]);
    }
    panic!("the container never finished opening");
}

#[test]
fn opening_nearest_container_selects_closest_and_toggles_closed() {
    let mut simulation = common::in_main_hall();
    let far_chest = Container::new(
        ContainerId(10),
        ContainerKind::Chest,
        GroundVector::new(1.5, 0.0),
    );
    let close_bag = Container::new(
        ContainerId(11),
        ContainerKind::LootBag,
        GroundVector::new(0.8, 0.0),
    );
    simulation.spawn_container(far_chest);
    simulation.spawn_container(close_bag);

    let open_events = simulation.tick(&[PlayerCommand::OpenNearestContainer]);
    assert_eq!(
        open_events,
        vec![SimulationEvent::ContainerOpened {
            container_id: ContainerId(11),
            kind: ContainerKind::LootBag,
        }]
    );
    assert_eq!(simulation.open_container_id(), Some(ContainerId(11)));
    assert_eq!(
        simulation
            .open_container()
            .map(|container| container.inventory.capacity()),
        Some(LOOT_BAG_CAPACITY)
    );

    let toggle_events = simulation.tick(&[PlayerCommand::OpenNearestContainer]);
    assert_eq!(
        toggle_events,
        vec![SimulationEvent::ContainerClosed {
            container_id: ContainerId(11),
        }]
    );
    assert!(simulation.open_container_id().is_none());
}

#[test]
fn depositing_and_withdrawing_moves_items_between_inventory_and_container() {
    let mut simulation = common::in_main_hall();
    let mut chest = Container::new(
        ContainerId(20),
        ContainerKind::Chest,
        GroundVector::new(0.5, 0.0),
    );
    let loot_sword = EquipmentItem::new(ItemInstanceId(500), ItemKind::GreatSword, 4);
    chest.inventory.add(loot_sword).unwrap();
    simulation.spawn_container(chest);

    let starter_torso = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Torso)
        .unwrap();
    simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Torso,
    }]);
    open_nearest_container(&mut simulation);

    let withdraw_events = simulation.tick(&[PlayerCommand::WithdrawFromContainer {
        container_id: ContainerId(20),
        item_id: loot_sword.id,
    }]);
    assert_eq!(
        withdraw_events,
        vec![SimulationEvent::ItemWithdrawn {
            container_id: ContainerId(20),
            item: loot_sword,
        }]
    );
    assert_eq!(
        simulation.player().inventory.items(),
        &[starter_torso, loot_sword]
    );
    assert!(
        simulation
            .container(ContainerId(20))
            .unwrap()
            .inventory
            .items()
            .is_empty()
    );

    let deposit_events = simulation.tick(&[PlayerCommand::DepositToContainer {
        container_id: ContainerId(20),
        item_id: starter_torso.id,
    }]);
    assert_eq!(
        deposit_events,
        vec![SimulationEvent::ItemDeposited {
            container_id: ContainerId(20),
            item: starter_torso,
        }]
    );
    assert_eq!(simulation.player().inventory.items(), &[loot_sword]);
    assert_eq!(
        simulation
            .container(ContainerId(20))
            .unwrap()
            .inventory
            .items(),
        &[starter_torso]
    );
    assert_eq!(
        simulation
            .container(ContainerId(20))
            .unwrap()
            .inventory
            .capacity(),
        CHEST_CAPACITY
    );
}

#[test]
fn container_actions_reject_invalid_states() {
    let mut simulation = common::in_main_hall();

    let out_of_range = simulation.tick(&[PlayerCommand::OpenNearestContainer]);
    assert_eq!(
        out_of_range,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::NoContainerInRange,
        }]
    );

    let mut full_bag = Container::new(
        ContainerId(30),
        ContainerKind::LootBag,
        GroundVector::new(0.4, 0.0),
    );
    full_bag.inventory = Inventory::new(1);
    let bag_item = EquipmentItem::new(ItemInstanceId(600), ItemKind::OldPants, 1);
    full_bag.inventory.add(bag_item).unwrap();
    simulation.spawn_container(full_bag);

    let not_open = simulation.tick(&[PlayerCommand::WithdrawFromContainer {
        container_id: ContainerId(30),
        item_id: bag_item.id,
    }]);
    assert_eq!(
        not_open,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ContainerNotOpen,
        }]
    );

    open_nearest_container(&mut simulation);

    let missing_item = simulation.tick(&[PlayerCommand::WithdrawFromContainer {
        container_id: ContainerId(30),
        item_id: ItemInstanceId(999),
    }]);
    assert_eq!(
        missing_item,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ItemNotInContainer,
        }]
    );

    simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::Feet,
    }]);
    let boots = simulation.player().inventory.items()[0];

    let full_container = simulation.tick(&[PlayerCommand::DepositToContainer {
        container_id: ContainerId(30),
        item_id: boots.id,
    }]);
    assert_eq!(
        full_container,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ContainerFull,
        }]
    );
    assert_eq!(simulation.player().inventory.items(), &[boots]);

    simulation.player_mut().inventory = Inventory::new(0);
    let full_player = simulation.tick(&[PlayerCommand::WithdrawFromContainer {
        container_id: ContainerId(30),
        item_id: bag_item.id,
    }]);
    assert_eq!(
        full_player,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::InventoryFull,
        }]
    );

    simulation.tick(&[PlayerCommand::Attack]);
    let busy_events = simulation.tick(&[
        PlayerCommand::OpenNearestContainer,
        PlayerCommand::DepositToContainer {
            container_id: ContainerId(30),
            item_id: boots.id,
        },
        PlayerCommand::WithdrawFromContainer {
            container_id: ContainerId(30),
            item_id: bag_item.id,
        },
    ]);
    assert_eq!(
        busy_events,
        vec![
            SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            },
            SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            },
            SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            },
        ]
    );
}

#[test]
fn walking_out_of_range_closes_open_container() {
    let mut simulation = common::in_main_hall();
    simulation.spawn_container(Container::new(
        ContainerId(40),
        ContainerKind::Chest,
        GroundVector::new(CONTAINER_INTERACT_RANGE - 0.1, 0.0),
    ));
    open_nearest_container(&mut simulation);
    assert_eq!(simulation.open_container_id(), Some(ContainerId(40)));

    let ticks_to_leave = ((0.5 / (PLAYER_RUN_SPEED * TICK_SECONDS)).ceil() as usize) + 1;
    let mut closed = false;
    for _ in 0..ticks_to_leave {
        let events = simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(-1.0, 0.0),
            gait: Gait::Run,
        }]);
        if events.contains(&SimulationEvent::ContainerClosed {
            container_id: ContainerId(40),
        }) {
            closed = true;
            break;
        }
    }
    assert!(closed);
    assert!(simulation.open_container_id().is_none());
}

#[test]
fn depositing_equipped_item_moves_directly_to_container_even_when_bag_is_full() {
    let mut simulation = common::in_main_hall();
    let mut chest = Container::new(
        ContainerId(60),
        ContainerKind::Chest,
        GroundVector::new(0.4, 0.0),
    );
    chest.inventory = Inventory::new(1);
    simulation.spawn_container(chest);
    simulation.player_mut().inventory = Inventory::new(0);

    let sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();

    let not_open = simulation.tick(&[PlayerCommand::DepositEquippedToContainer {
        container_id: ContainerId(60),
        slot: EquipmentSlot::Weapon,
    }]);
    assert_eq!(
        not_open,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ContainerNotOpen,
        }]
    );

    open_nearest_container(&mut simulation);

    let empty_slot = simulation.tick(&[PlayerCommand::DepositEquippedToContainer {
        container_id: ContainerId(60),
        slot: EquipmentSlot::Head,
    }]);
    assert_eq!(
        empty_slot,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotEmpty,
        }]
    );

    let deposited = simulation.tick(&[PlayerCommand::DepositEquippedToContainer {
        container_id: ContainerId(60),
        slot: EquipmentSlot::Weapon,
    }]);
    assert_eq!(
        deposited,
        vec![
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::Weapon,
                item: sword,
            },
            SimulationEvent::ItemDeposited {
                container_id: ContainerId(60),
                item: sword,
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
        simulation
            .container(ContainerId(60))
            .unwrap()
            .inventory
            .items(),
        &[sword]
    );

    let full_container = simulation.tick(&[PlayerCommand::DepositEquippedToContainer {
        container_id: ContainerId(60),
        slot: EquipmentSlot::Torso,
    }]);
    assert_eq!(
        full_container,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ContainerFull,
        }]
    );
    assert!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Torso)
            .is_some()
    );

    simulation.player_mut().attack_ticks_left = SHORT_SWORD_SWING.duration_ticks;
    let busy = simulation.tick(&[PlayerCommand::DepositEquippedToContainer {
        container_id: ContainerId(60),
        slot: EquipmentSlot::Torso,
    }]);
    assert_eq!(
        busy,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
}

#[test]
fn equipping_from_container_swaps_with_full_container_and_validates_state() {
    let mut simulation = common::in_main_hall();
    let mut chest = Container::new(
        ContainerId(70),
        ContainerKind::Chest,
        GroundVector::new(0.4, 0.0),
    );
    chest.inventory = Inventory::new(1);
    let upgrade_sword = EquipmentItem::new(ItemInstanceId(800), ItemKind::GreatSword, 5);
    chest.inventory.add(upgrade_sword).unwrap();
    simulation.spawn_container(chest);

    let starter_sword = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .unwrap();

    let not_open = simulation.tick(&[PlayerCommand::EquipFromContainer {
        container_id: ContainerId(70),
        item_id: upgrade_sword.id,
    }]);
    assert_eq!(
        not_open,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ContainerNotOpen,
        }]
    );

    open_nearest_container(&mut simulation);

    let missing = simulation.tick(&[PlayerCommand::EquipFromContainer {
        container_id: ContainerId(70),
        item_id: ItemInstanceId(999),
    }]);
    assert_eq!(
        missing,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::ItemNotInContainer,
        }]
    );

    let starter_shield = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::OffHand)
        .unwrap();
    let equipped = simulation.tick(&[PlayerCommand::EquipFromContainer {
        container_id: ContainerId(70),
        item_id: upgrade_sword.id,
    }]);
    assert_eq!(
        equipped,
        vec![
            SimulationEvent::ItemEquipped {
                slot: EquipmentSlot::Weapon,
                item: upgrade_sword,
                replaced: Some(starter_sword),
            },
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::OffHand,
                item: starter_shield,
            },
        ]
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        Some(upgrade_sword)
    );
    assert_eq!(
        simulation
            .container(ContainerId(70))
            .unwrap()
            .inventory
            .items(),
        &[starter_sword]
    );

    simulation.tick(&[PlayerCommand::Attack]);
    let busy = simulation.tick(&[PlayerCommand::EquipFromContainer {
        container_id: ContainerId(70),
        item_id: starter_sword.id,
    }]);
    assert_eq!(
        busy,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::PlayerBusy,
        }]
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        Some(upgrade_sword)
    );
}

#[test]
fn moving_and_transferring_items_by_specific_slot_preserves_positions_and_swaps() {
    let mut simulation = common::in_main_hall();
    let mut chest = Container::new(
        ContainerId(80),
        ContainerKind::Chest,
        GroundVector::new(0.4, 0.0),
    );
    chest.inventory = Inventory::new(4);
    let chest_sword = EquipmentItem::new(ItemInstanceId(810), ItemKind::GreatSword, 3);
    chest.inventory.place_at(2, chest_sword).unwrap();
    simulation.spawn_container(chest);

    simulation.player_mut().inventory = Inventory::new(4);
    let bag_boots = EquipmentItem::new(ItemInstanceId(811), ItemKind::RustyBoots, 2);
    simulation
        .player_mut()
        .inventory
        .place_at(3, bag_boots)
        .unwrap();

    open_nearest_container(&mut simulation);

    let moved_inside_chest = simulation.tick(&[PlayerCommand::MoveContainerSlot {
        container_id: ContainerId(80),
        from: 2,
        to: 0,
    }]);
    assert_eq!(
        moved_inside_chest,
        vec![SimulationEvent::ContainerSlotMoved {
            container_id: ContainerId(80),
            from: 2,
            to: 0,
        }]
    );
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(0),
        Some(chest_sword)
    );
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(2),
        None
    );

    let deposit_swap = simulation.tick(&[PlayerCommand::DepositToContainerSlot {
        container_id: ContainerId(80),
        item_id: bag_boots.id,
        target_slot: 0,
    }]);
    assert_eq!(
        deposit_swap,
        vec![
            SimulationEvent::ItemDeposited {
                container_id: ContainerId(80),
                item: bag_boots,
            },
            SimulationEvent::ItemWithdrawn {
                container_id: ContainerId(80),
                item: chest_sword,
            },
        ]
    );
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(0),
        Some(bag_boots)
    );
    assert_eq!(simulation.player().inventory.get(3), Some(chest_sword));

    let withdraw_to_empty = simulation.tick(&[PlayerCommand::WithdrawFromContainerSlot {
        container_id: ContainerId(80),
        item_id: bag_boots.id,
        target_slot: 1,
    }]);
    assert_eq!(
        withdraw_to_empty,
        vec![SimulationEvent::ItemWithdrawn {
            container_id: ContainerId(80),
            item: bag_boots,
        }]
    );
    assert_eq!(simulation.player().inventory.get(1), Some(bag_boots));
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(0),
        None
    );

    let starter_torso = simulation
        .player()
        .loadout
        .equipped(EquipmentSlot::Torso)
        .unwrap();
    let deposit_equipped = simulation.tick(&[PlayerCommand::DepositEquippedToContainerSlot {
        container_id: ContainerId(80),
        slot: EquipmentSlot::Torso,
        target_slot: 3,
    }]);
    assert_eq!(
        deposit_equipped,
        vec![
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::Torso,
                item: starter_torso,
            },
            SimulationEvent::ItemDeposited {
                container_id: ContainerId(80),
                item: starter_torso,
            },
        ]
    );
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(3),
        Some(starter_torso)
    );

    let upgrade_torso = EquipmentItem::new(ItemInstanceId(812), ItemKind::RustyTorso, 5);
    simulation.tick(&[PlayerCommand::DepositToContainerSlot {
        container_id: ContainerId(80),
        item_id: chest_sword.id,
        target_slot: 2,
    }]);
    simulation
        .player_mut()
        .inventory
        .place_at(0, upgrade_torso)
        .unwrap();
    simulation.tick(&[PlayerCommand::EquipItem {
        item_id: upgrade_torso.id,
    }]);

    let swap_equipped_with_container =
        simulation.tick(&[PlayerCommand::DepositEquippedToContainerSlot {
            container_id: ContainerId(80),
            slot: EquipmentSlot::Torso,
            target_slot: 3,
        }]);
    assert_eq!(
        swap_equipped_with_container,
        vec![SimulationEvent::ItemEquipped {
            slot: EquipmentSlot::Torso,
            item: starter_torso,
            replaced: Some(upgrade_torso),
        }]
    );
    assert_eq!(
        simulation
            .container(ContainerId(80))
            .unwrap()
            .inventory
            .get(3),
        Some(upgrade_torso)
    );

    let incompatible_slot = simulation.tick(&[PlayerCommand::DepositEquippedToContainerSlot {
        container_id: ContainerId(80),
        slot: EquipmentSlot::Torso,
        target_slot: 2,
    }]);
    assert_eq!(
        incompatible_slot,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::SlotOccupied,
        }]
    );
}
