use valefrio_sim::{
    ContainerKind, CreatureKind, DESERTER_MAX_HEALTH, EquipmentSlot, GroundVector,
    HALL_CHEST_GREAT_SWORD, ItemKind, Loadout, PLAYER_MAX_HEALTH, PLAYER_RESPAWN_FACING,
    PLAYER_RESPAWN_POSITION, PlayerCommand, Simulation, SimulationEvent,
};

fn hall_chest(simulation: &Simulation) -> &valefrio_sim::Container {
    simulation
        .containers()
        .iter()
        .find(|container| container.kind == ContainerKind::Chest)
        .expect("the hall should have a chest")
}

#[test]
fn the_checkpoint_puts_the_hero_where_he_comes_back_after_dying() {
    let simulation = Simulation::at_checkpoint();

    assert_eq!(simulation.player().position, PLAYER_RESPAWN_POSITION);
    assert_eq!(simulation.player().facing, PLAYER_RESPAWN_FACING);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn the_checkpoint_hero_wears_the_starter_kit_and_may_run() {
    let simulation = Simulation::at_checkpoint();

    assert_eq!(simulation.player().loadout, Loadout::starter());
    assert_eq!(
        simulation
            .player()
            .loadout
            .equipped(EquipmentSlot::Weapon)
            .map(|item| item.kind),
        Some(ItemKind::ShortSword)
    );
    assert!(simulation.player().running_unlocked);
}

#[test]
fn the_checkpoint_chest_is_unlocked_and_keeps_only_the_great_sword() {
    let simulation = Simulation::at_checkpoint();
    let chest = hall_chest(&simulation);

    assert!(!chest.locked);
    assert_eq!(chest.inventory.items(), [HALL_CHEST_GREAT_SWORD]);
}

#[test]
fn the_checkpoint_deserter_waits_at_home_unhurt() {
    let fresh = Simulation::new();
    let simulation = Simulation::at_checkpoint();

    let deserter = simulation
        .creatures()
        .iter()
        .find(|creature| creature.kind == CreatureKind::Deserter)
        .expect("the deserter should be in the hall");
    let start = fresh
        .creatures()
        .iter()
        .find(|creature| creature.kind == CreatureKind::Deserter)
        .expect("the deserter should be in the hall");
    assert_eq!(deserter, start);
    assert_eq!(simulation.fighters()[0].health, DESERTER_MAX_HEALTH);
}

#[test]
fn no_scripted_event_fires_after_the_checkpoint() {
    let mut simulation = Simulation::at_checkpoint();
    let crossing_room = GroundVector::new(22.0, 7.5);

    simulation.player_mut().position = crossing_room;
    let mut events = Vec::new();
    for _ in 0..60 {
        events.extend(simulation.tick(&[PlayerCommand::Interact]));
    }

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::TriggerFired { .. }))
    );
}
