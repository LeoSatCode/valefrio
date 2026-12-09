use valefrio_sim::{
    CHEST_CAPACITY, CONTAINER_INTERACT_RANGE, Container, ContainerId, ContainerKind,
    EquipmentError, EquipmentItem, EquipmentSlot, GroundVector, Inventory, ItemInstanceId,
    ItemKind, LOOT_BAG_CAPACITY, PLAYER_MOVE_SPEED, PlayerCommand, Simulation, SimulationEvent,
    TICK_SECONDS,
};

#[test]
fn opening_nearest_container_selects_closest_and_toggles_closed() {
    let mut simulation = Simulation::new();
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
    let mut simulation = Simulation::new();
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
    simulation.tick(&[PlayerCommand::OpenNearestContainer]);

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
    let mut simulation = Simulation::new();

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

    simulation.tick(&[PlayerCommand::OpenNearestContainer]);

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
    let mut simulation = Simulation::new();
    simulation.spawn_container(Container::new(
        ContainerId(40),
        ContainerKind::Chest,
        GroundVector::new(CONTAINER_INTERACT_RANGE - 0.1, 0.0),
    ));
    simulation.tick(&[PlayerCommand::OpenNearestContainer]);
    assert_eq!(simulation.open_container_id(), Some(ContainerId(40)));

    let ticks_to_leave = ((0.5 / (PLAYER_MOVE_SPEED * TICK_SECONDS)).ceil() as usize) + 1;
    let mut closed = false;
    for _ in 0..ticks_to_leave {
        let events = simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(-1.0, 0.0),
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
