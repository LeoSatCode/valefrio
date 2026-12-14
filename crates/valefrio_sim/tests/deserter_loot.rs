mod common;

use valefrio_sim::{
    Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_SHIELD, DESERTER_SWORD,
    EquipmentItem, GREAT_SWORD_SWING, GroundItem, GroundVector, InteractionTarget, ItemInstanceId,
    ItemKind, PLAYER_RESPAWN_TICKS, PlayerCommand, Simulation, SimulationEvent,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const NORTH: GroundVector = GroundVector::new(0.0, 1.0);

fn arena() -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_fighter(Creature::new(FOE, CreatureKind::Deserter, FOE_HOME));
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(70),
        ItemKind::GreatSword,
        1,
    ));
    simulation
}

fn action(simulation: &Simulation) -> Option<CreatureAction> {
    simulation.fighter(FOE).map(|fighter| fighter.action)
}

fn foe_position(simulation: &Simulation) -> GroundVector {
    simulation
        .creature(FOE)
        .expect("the deserter is alive")
        .position
}

fn place_player(simulation: &mut Simulation, offset: GroundVector) {
    let position = foe_position(simulation) + offset;
    simulation.player_mut().position = position;
    simulation.player_mut().facing = (foe_position(simulation) - position).normalized();
}

fn run(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    (0..ticks).flat_map(|_| simulation.tick(&[])).collect()
}

fn run_until(simulation: &mut Simulation, wanted: CreatureAction) {
    for _ in 0..900 {
        simulation.tick(&[]);
        if action(simulation) == Some(wanted) {
            return;
        }
    }
    panic!("the deserter never reached {wanted:?}");
}

fn strike(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    place_player(simulation, NORTH * 2.0);
    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(simulation, GREAT_SWORD_SWING.duration_ticks));
    events
}

fn disarmed() -> Simulation {
    let mut simulation = arena();
    strike(&mut simulation);
    strike(&mut simulation);
    simulation
}

fn kill(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    place_player(simulation, NORTH * 5.0);
    run_until(simulation, CreatureAction::Approach);
    place_player(simulation, NORTH * 2.0);
    run_until(simulation, CreatureAction::Crouch);
    let player = simulation.player().position;
    simulation.player_mut().facing = (foe_position(simulation) - player).normalized();
    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(simulation, GREAT_SWORD_SWING.duration_ticks));
    assert!(simulation.fighter(FOE).is_none(), "the deserter is dead");
    events
}

fn dropped_weapons(simulation: &Simulation) -> [GroundItem; 2] {
    simulation
        .fighter(FOE)
        .and_then(|fighter| fighter.dropped_weapons)
        .expect("the deserter dropped his weapons")
}

fn lies_on_the_ground(simulation: &Simulation, item: EquipmentItem) -> bool {
    simulation
        .ground_items()
        .iter()
        .any(|ground_item| ground_item.item == item)
}

#[test]
fn the_deserter_drops_his_sword_and_shield_beside_him_when_disarmed() {
    let simulation = disarmed();

    let [sword, shield] = dropped_weapons(&simulation);
    let body = foe_position(&simulation);

    assert_eq!(sword.item, DESERTER_SWORD);
    assert_eq!(shield.item, DESERTER_SHIELD);
    assert!(sword.position.distance_to(body) < 1.0);
    assert!(shield.position.distance_to(body) < 1.0);
    assert!(sword.position.distance_to(shield.position) > 0.5);
}

#[test]
fn the_weapons_of_a_living_deserter_cannot_be_picked_up() {
    let simulation = disarmed();

    assert!(!lies_on_the_ground(&simulation, DESERTER_SWORD));
    assert!(!lies_on_the_ground(&simulation, DESERTER_SHIELD));
}

#[test]
fn the_dead_deserter_leaves_his_weapons_where_they_fell() {
    let mut simulation = disarmed();
    let fallen = dropped_weapons(&simulation);

    let events = kill(&mut simulation);

    for weapon in fallen {
        assert!(simulation.ground_items().contains(&weapon));
        assert!(events.iter().any(|event| matches!(
            event,
            SimulationEvent::ItemDropped { item, position, .. }
                if *item == weapon.item && *position == weapon.position
        )));
    }
}

#[test]
fn the_dead_deserters_weapons_fall_from_where_he_died() {
    let mut simulation = disarmed();

    let events = kill(&mut simulation);

    let died_at = events
        .iter()
        .find_map(|event| match event {
            SimulationEvent::CreatureDied { position, .. } => Some(*position),
            _ => None,
        })
        .unwrap();
    let origins: Vec<GroundVector> = events
        .iter()
        .filter_map(|event| match event {
            SimulationEvent::ItemDropped { from, .. } => Some(*from),
            _ => None,
        })
        .collect();
    assert_eq!(origins, vec![died_at, died_at]);
}

#[test]
fn the_hero_picks_up_the_dead_deserters_sword() {
    let mut simulation = disarmed();
    let [sword, _] = dropped_weapons(&simulation);
    kill(&mut simulation);

    simulation.player_mut().position = sword.position + GroundVector::new(0.3, 0.0);
    assert_eq!(
        simulation.interaction_target(),
        Some(InteractionTarget::GroundItem(sword))
    );
    let events = simulation.tick(&[PlayerCommand::Interact]);

    assert!(events.contains(&SimulationEvent::ItemPickedUp {
        item: DESERTER_SWORD,
        position: sword.position,
    }));
    assert!(
        simulation
            .player()
            .inventory
            .find(DESERTER_SWORD.id)
            .is_some()
    );
    assert!(!lies_on_the_ground(&simulation, DESERTER_SWORD));
}

#[test]
fn a_deserter_rearmed_after_the_hero_falls_has_no_weapons_on_the_ground() {
    let mut simulation = disarmed();
    place_player(&mut simulation, NORTH * 1.5);
    for _ in 0..3000 {
        simulation.tick(&[]);
        if !simulation.player_is_alive() {
            break;
        }
    }
    run(&mut simulation, PLAYER_RESPAWN_TICKS);

    let fighter = simulation.fighter(FOE).expect("the deserter is alive");
    assert_eq!(fighter.dropped_weapons, None);
    assert!(!lies_on_the_ground(&simulation, DESERTER_SWORD));
}
