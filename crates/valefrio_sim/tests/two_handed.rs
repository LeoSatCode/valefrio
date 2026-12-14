mod common;

use valefrio_sim::{
    CHEST_LID_OPEN_TICKS, CONTAINER_UNLOCK_TICKS, Container, ContainerId, ContainerKind,
    EquipmentError, EquipmentItem, EquipmentSlot, GroundVector, Inventory, ItemInstanceId,
    ItemKind, PlayerCommand, Simulation, SimulationEvent,
};

const GREAT_SWORD: EquipmentItem = EquipmentItem {
    id: ItemInstanceId(900),
    kind: ItemKind::GreatSword,
    level: 1,
};
const CHEST: ContainerId = ContainerId(70);

fn equipped(simulation: &Simulation, slot: EquipmentSlot) -> Option<EquipmentItem> {
    simulation.player().loadout.equipped(slot)
}

fn carrying(simulation: &mut Simulation, item: EquipmentItem) {
    simulation.player_mut().inventory.add(item).unwrap();
}

fn with_great_sword_in_hand() -> (Simulation, EquipmentItem) {
    let mut simulation = common::in_main_hall();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    carrying(&mut simulation, GREAT_SWORD);
    simulation.tick(&[PlayerCommand::EquipItem {
        item_id: GREAT_SWORD.id,
    }]);
    (simulation, shield)
}

fn open_chest_holding(simulation: &mut Simulation, item: EquipmentItem) {
    let mut chest = Container::new(CHEST, ContainerKind::Chest, GroundVector::new(0.4, 0.0));
    chest.inventory.add(item).unwrap();
    simulation.spawn_container(chest);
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
    panic!("the chest never opened");
}

#[test]
fn only_the_great_sword_needs_both_hands() {
    let two_handed: Vec<ItemKind> = ItemKind::ALL
        .into_iter()
        .filter(|kind| kind.is_two_handed())
        .collect();
    assert_eq!(two_handed, vec![ItemKind::GreatSword]);
}

#[test]
fn taking_up_the_great_sword_puts_the_shield_in_the_alforje() {
    let mut simulation = common::in_main_hall();
    let short_sword = equipped(&simulation, EquipmentSlot::Weapon).unwrap();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    carrying(&mut simulation, GREAT_SWORD);

    let events = simulation.tick(&[PlayerCommand::EquipItem {
        item_id: GREAT_SWORD.id,
    }]);

    assert_eq!(
        events,
        vec![
            SimulationEvent::ItemEquipped {
                slot: EquipmentSlot::Weapon,
                item: GREAT_SWORD,
                replaced: Some(short_sword),
            },
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::OffHand,
                item: shield,
            },
        ]
    );
    assert_eq!(equipped(&simulation, EquipmentSlot::OffHand), None);
    let alforje = simulation.player().inventory.items();
    assert!(alforje.contains(&short_sword) && alforje.contains(&shield));
}

#[test]
fn taking_up_the_shield_puts_the_great_sword_in_the_alforje() {
    let (mut simulation, shield) = with_great_sword_in_hand();

    let events = simulation.tick(&[PlayerCommand::EquipItem { item_id: shield.id }]);

    assert_eq!(
        events,
        vec![
            SimulationEvent::ItemEquipped {
                slot: EquipmentSlot::OffHand,
                item: shield,
                replaced: None,
            },
            SimulationEvent::SlotUnequipped {
                slot: EquipmentSlot::Weapon,
                item: GREAT_SWORD,
            },
        ]
    );
    assert_eq!(equipped(&simulation, EquipmentSlot::Weapon), None);
    assert!(simulation.player().inventory.items().contains(&GREAT_SWORD));
}

#[test]
fn a_one_handed_sword_keeps_the_shield() {
    let mut simulation = common::in_main_hall();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    let better_sword = EquipmentItem::new(ItemInstanceId(901), ItemKind::ShortSword, 2);
    carrying(&mut simulation, better_sword);

    simulation.tick(&[PlayerCommand::EquipItem {
        item_id: better_sword.id,
    }]);

    assert_eq!(equipped(&simulation, EquipmentSlot::OffHand), Some(shield));
}

#[test]
fn the_great_sword_from_a_chest_also_frees_the_off_hand() {
    let mut simulation = common::in_main_hall();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    open_chest_holding(&mut simulation, GREAT_SWORD);

    simulation.tick(&[PlayerCommand::EquipFromContainer {
        container_id: CHEST,
        item_id: GREAT_SWORD.id,
    }]);

    assert_eq!(
        equipped(&simulation, EquipmentSlot::Weapon),
        Some(GREAT_SWORD)
    );
    assert_eq!(equipped(&simulation, EquipmentSlot::OffHand), None);
    assert!(simulation.player().inventory.items().contains(&shield));
}

#[test]
fn with_no_room_in_the_alforje_the_great_sword_is_refused_and_nothing_moves() {
    let mut simulation = common::in_main_hall();
    let short_sword = equipped(&simulation, EquipmentSlot::Weapon).unwrap();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    simulation.player_mut().inventory = Inventory::new(1);
    carrying(&mut simulation, GREAT_SWORD);

    let events = simulation.tick(&[PlayerCommand::EquipItem {
        item_id: GREAT_SWORD.id,
    }]);

    assert_eq!(
        events,
        vec![SimulationEvent::EquipmentActionRejected {
            reason: EquipmentError::InventoryFull,
        }]
    );
    assert_eq!(
        equipped(&simulation, EquipmentSlot::Weapon),
        Some(short_sword)
    );
    assert_eq!(equipped(&simulation, EquipmentSlot::OffHand), Some(shield));
    assert_eq!(simulation.player().inventory.items(), &[GREAT_SWORD]);
}

#[test]
fn an_empty_weapon_hand_leaves_the_great_sword_slot_free_for_the_shield() {
    let mut simulation = common::in_main_hall();
    let shield = equipped(&simulation, EquipmentSlot::OffHand).unwrap();
    simulation
        .player_mut()
        .loadout
        .unequip(EquipmentSlot::Weapon);
    simulation.player_mut().inventory = Inventory::new(1);
    carrying(&mut simulation, GREAT_SWORD);

    simulation.tick(&[PlayerCommand::EquipItem {
        item_id: GREAT_SWORD.id,
    }]);

    assert_eq!(
        equipped(&simulation, EquipmentSlot::Weapon),
        Some(GREAT_SWORD)
    );
    assert_eq!(simulation.player().inventory.items(), &[shield]);
}
