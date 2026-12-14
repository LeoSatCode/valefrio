mod common;

use valefrio_sim::{
    Creature, CreatureId, CreatureKind, DESERTER_WEAPON, EquipmentItem, GREAT_SWORD_SWING,
    GroundVector, ItemInstanceId, ItemKind, PlayerCommand, SHORT_SWORD_SWING, Simulation,
    SimulationEvent, Striker,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const TOWARD_FOE: GroundVector = GroundVector::new(0.0, -1.0);
const AWAY_FROM_FOE: GroundVector = GroundVector::new(0.0, 1.0);

fn arena(player_offset: f32, facing: GroundVector) -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_fighter(Creature::new(FOE, CreatureKind::Deserter, FOE_HOME));
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, player_offset);
    simulation.player_mut().facing = facing;
    simulation
}

fn run(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    (0..ticks).flat_map(|_| simulation.tick(&[])).collect()
}

fn body_hits(events: &[SimulationEvent]) -> Vec<(Striker, ItemKind, GroundVector)> {
    events
        .iter()
        .filter_map(|event| match *event {
            SimulationEvent::WeaponHitBody {
                striker,
                weapon,
                position,
            } => Some((striker, weapon, position)),
            _ => None,
        })
        .collect()
}

fn hold_until_struck(
    simulation: &mut Simulation,
    commands: &[PlayerCommand],
) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        let tick = simulation.tick(commands);
        let struck = tick
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureStruck { .. }));
        events.extend(tick);
        if struck {
            return events;
        }
    }
    panic!("the deserter never struck");
}

#[test]
fn the_short_sword_cutting_the_deserter_is_a_short_sword_hit_on_his_body() {
    let mut simulation = arena(1.4, TOWARD_FOE);

    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(&mut simulation, SHORT_SWORD_SWING.strike_tick));

    let foe_position = simulation.creature(FOE).expect("alive").position;
    assert_eq!(
        body_hits(&events),
        vec![(Striker::Player, ItemKind::ShortSword, foe_position)]
    );
}

#[test]
fn the_great_sword_cutting_the_deserter_is_a_great_sword_hit() {
    let mut simulation = arena(2.0, TOWARD_FOE);
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(70),
        ItemKind::GreatSword,
        1,
    ));

    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(&mut simulation, GREAT_SWORD_SWING.strike_tick));

    let hits = body_hits(&events);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, Striker::Player);
    assert_eq!(hits[0].1, ItemKind::GreatSword);
}

#[test]
fn a_swing_that_misses_hits_no_body() {
    let mut simulation = arena(4.0, AWAY_FROM_FOE);

    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(&mut simulation, SHORT_SWORD_SWING.duration_ticks));

    assert!(body_hits(&events).is_empty());
}

#[test]
fn the_deserter_cutting_the_player_is_a_hit_of_his_sword_on_the_player() {
    let mut simulation = arena(1.4, AWAY_FROM_FOE);

    let events = hold_until_struck(&mut simulation, &[]);

    assert_eq!(
        body_hits(&events),
        vec![(
            Striker::Creature(FOE),
            DESERTER_WEAPON,
            simulation.player().position
        )]
    );
    let hit = events
        .iter()
        .position(|event| matches!(event, SimulationEvent::WeaponHitBody { .. }));
    let damage = events
        .iter()
        .position(|event| matches!(event, SimulationEvent::PlayerDamaged { .. }));
    assert!(hit < damage);
}

#[test]
fn a_strike_caught_on_the_shield_hits_no_body() {
    let mut simulation = arena(1.4, TOWARD_FOE);

    let events = hold_until_struck(&mut simulation, &[PlayerCommand::Guard]);

    assert!(
        events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerBlocked { .. }))
    );
    assert!(body_hits(&events).is_empty());
}
