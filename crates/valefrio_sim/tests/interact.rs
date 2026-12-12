mod common;

use valefrio_sim::{
    Container, ContainerId, ContainerKind, EquipmentItem, GroundVector, ItemInstanceId, ItemKind,
    PlayerCommand, Simulation, SimulationEvent,
};

fn simulation_with_item_and_bag(item_at: f32, bag_at: f32) -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_ground_item(
        EquipmentItem::new(ItemInstanceId(500), ItemKind::RustyBoots, 1),
        GroundVector::new(item_at, 0.0),
    );
    simulation.spawn_container(Container::new(
        ContainerId(50),
        ContainerKind::LootBag,
        GroundVector::new(bag_at, 0.0),
    ));
    simulation
}

#[test]
fn interact_picks_up_the_item_when_it_is_closer_than_the_container() {
    let mut simulation = simulation_with_item_and_bag(0.3, 1.0);
    let events = simulation.tick(&[PlayerCommand::Interact]);
    assert!(matches!(
        events.as_slice(),
        [SimulationEvent::ItemPickedUp { item, .. }] if item.id == ItemInstanceId(500)
    ));
}

#[test]
fn interact_opens_the_container_when_it_is_closer_than_the_item() {
    let mut simulation = simulation_with_item_and_bag(1.0, 0.3);
    let events = simulation.tick(&[PlayerCommand::Interact]);
    assert_eq!(
        events,
        vec![SimulationEvent::ContainerOpened {
            container_id: ContainerId(50),
            kind: ContainerKind::LootBag,
        }]
    );
}
