use valefrio_sim::{
    AreaKind, AttackError, ContainerKind, EquipmentSlot, GroundVector, HALL_CHEST_GREAT_SWORD,
    Loadout, PlayerCommand, Simulation, SimulationEvent,
};

fn hall_chest(simulation: &Simulation) -> &valefrio_sim::Container {
    simulation
        .containers()
        .iter()
        .find(|container| container.kind == ContainerKind::Chest)
        .expect("the main hall should have a chest")
}

fn hall_entrance(simulation: &Simulation) -> GroundVector {
    let corridor = simulation
        .layout()
        .areas()
        .iter()
        .filter(|area| area.kind == AreaKind::Corridor)
        .min_by(|first, second| first.min.x.total_cmp(&second.min.x))
        .expect("a corridor should lead into the main hall");
    GroundVector::new(corridor.min.x, corridor.center().z)
}

#[test]
fn the_player_starts_with_nothing_equipped_and_an_empty_bag() {
    let simulation = Simulation::new();
    let player = simulation.player();

    assert!(
        EquipmentSlot::ALL
            .iter()
            .all(|&slot| player.loadout.equipped(slot).is_none())
    );
    assert!(player.inventory.items().is_empty());
}

#[test]
fn the_player_starts_unable_to_attack() {
    let mut simulation = Simulation::new();

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert_eq!(
        events,
        vec![SimulationEvent::AttackRejected {
            reason: AttackError::NoWeaponEquipped
        }]
    );
}

#[test]
fn the_hall_chest_holds_the_whole_starter_kit_behind_a_lock() {
    let simulation = Simulation::new();
    let chest = hall_chest(&simulation);

    assert!(chest.locked);
    let mut expected = Loadout::starter_kit().to_vec();
    expected.push(HALL_CHEST_GREAT_SWORD);
    assert_eq!(chest.inventory.items(), expected.as_slice());
}

#[test]
fn the_hall_chest_faces_the_corridor_the_player_arrives_from() {
    let simulation = Simulation::new();
    let chest = hall_chest(&simulation);
    let entrance = hall_entrance(&simulation);
    let front = GroundVector::new(chest.yaw.sin(), chest.yaw.cos());
    let toward_entrance = (entrance - chest.position).normalized();

    assert!(front.x * toward_entrance.x + front.z * toward_entrance.z > 0.95);
    assert!(chest.position.distance_to(entrance) < 4.0);
    assert!(
        simulation
            .layout()
            .rooms()
            .any(|room| room.contains(chest.position) && room.contains(GroundVector::ZERO))
    );
}
