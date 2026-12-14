mod common;

use valefrio_sim::{
    AttackError, Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_GUARD_BROKEN_TICKS,
    DESERTER_MAX_HEALTH, DESERTER_REACTION_TICKS, DESERTER_SHIELD_GUARD, Dice, EquipmentItem,
    GREAT_SWORD_HEAVY_SWING, GREAT_SWORD_SWING, GroundVector, HEAVY_ATTACK_STAMINA_PERCENT,
    ItemInstanceId, ItemKind, PlayerCommand, SHORT_SWORD_HEAVY_SWING, SHORT_SWORD_SWING,
    Simulation, SimulationEvent, Striker, WeaponSwing,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const HEAVY: WeaponSwing = SHORT_SWORD_HEAVY_SWING;
const LIGHT: WeaponSwing = SHORT_SWORD_SWING;
const STEPPING_IN: f32 = 2.2;
const _: () = assert!(HEAVY.damage > LIGHT.damage);
const _: () = assert!(HEAVY.strike_tick > LIGHT.strike_tick);
const _: () = assert!(GREAT_SWORD_HEAVY_SWING.damage > GREAT_SWORD_SWING.damage);
const _: () = assert!(GREAT_SWORD_HEAVY_SWING.strike_tick > GREAT_SWORD_SWING.strike_tick);
const _: () = assert!(LIGHT.stamina_cost_percent == 0 && LIGHT.guard_break_percent == 0);
const _: () =
    assert!(DESERTER_GUARD_BROKEN_TICKS > HEAVY.ticks_left_at_strike() + DESERTER_REACTION_TICKS);
const _: () = assert!(
    DESERTER_GUARD_BROKEN_TICKS
        > GREAT_SWORD_HEAVY_SWING.ticks_left_at_strike() + DESERTER_REACTION_TICKS
);

fn arena(distance: f32, dice: Dice) -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_fighter(Creature::new(FOE, CreatureKind::Deserter, FOE_HOME));
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, distance);
    simulation.player_mut().facing = GroundVector::new(0.0, -1.0);
    simulation.player_mut().health = 10_000;
    simulation.set_dice(dice);
    simulation
}

fn action(simulation: &Simulation) -> Option<CreatureAction> {
    simulation.fighter(FOE).map(|fighter| fighter.action)
}

fn run(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    (0..ticks).flat_map(|_| simulation.tick(&[])).collect()
}

fn strike(
    simulation: &mut Simulation,
    command: PlayerCommand,
    swing: WeaponSwing,
) -> Vec<SimulationEvent> {
    let mut events = simulation.tick(&[command]);
    events.extend(run(simulation, swing.strike_tick));
    events
}

fn finish(simulation: &mut Simulation, swing: WeaponSwing) {
    run(simulation, swing.ticks_left_at_strike());
}

fn guard_broken(events: &[SimulationEvent]) -> bool {
    events.contains(&SimulationEvent::CreatureActionChanged {
        creature_id: FOE,
        action: CreatureAction::GuardBroken,
    })
}

fn blocked(events: &[SimulationEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, SimulationEvent::CreatureBlocked { .. }))
}

fn stamina(simulation: &Simulation) -> f32 {
    simulation.player().stamina.fraction()
}

#[test]
fn the_heavy_attack_is_reported_as_heavy_with_the_equipped_weapon() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::HeavyAttack]);

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerAttacked {
            weapon: ItemKind::ShortSword,
            heavy: true,
            ..
        }
    )));
}

#[test]
fn the_light_attack_is_reported_as_light() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert!(
        events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerAttacked { heavy: false, .. }))
    );
}

#[test]
fn the_heavy_attack_spends_a_third_of_the_stamina() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::HeavyAttack]);

    let expected = 1.0 - HEAVY_ATTACK_STAMINA_PERCENT as f32 / 100.0;
    assert!((stamina(&simulation) - expected).abs() < 0.001);
    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::StaminaChanged {
            exhausted: false,
            ..
        }
    )));
}

#[test]
fn the_light_attack_costs_no_stamina() {
    let mut simulation = common::in_main_hall();

    simulation.tick(&[PlayerCommand::Attack]);

    assert!(simulation.player().stamina.is_full());
}

#[test]
fn an_exhausted_hero_cannot_swing_heavily_but_can_still_swing_lightly() {
    let mut simulation = common::in_main_hall();
    for _ in 0..20 {
        if simulation.player().stamina.is_exhausted() {
            break;
        }
        simulation.tick(&[PlayerCommand::HeavyAttack]);
        run(&mut simulation, HEAVY.duration_ticks);
    }
    assert!(simulation.player().stamina.is_exhausted());

    let refused = simulation.tick(&[PlayerCommand::HeavyAttack]);
    assert!(refused.contains(&SimulationEvent::AttackRejected {
        reason: AttackError::Exhausted,
    }));
    assert_eq!(simulation.player().attack_ticks_left, 0);

    let light = simulation.tick(&[PlayerCommand::Attack]);
    assert!(
        light
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerAttacked { heavy: false, .. }))
    );
}

#[test]
fn the_heavy_attack_without_a_weapon_is_refused() {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().loadout = Default::default();

    let events = simulation.tick(&[PlayerCommand::HeavyAttack]);

    assert!(events.contains(&SimulationEvent::AttackRejected {
        reason: AttackError::NoWeaponEquipped,
    }));
    assert!(simulation.player().stamina.is_full());
}

#[test]
fn the_heavy_thrust_lands_later_and_harder() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(false));
    simulation.tick(&[PlayerCommand::HeavyAttack]);

    let early = run(&mut simulation, HEAVY.strike_tick - 1);
    let thrust = run(&mut simulation, 1);

    assert!(
        !early
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
    );
    assert!(thrust.iter().any(|event| matches!(
        event,
        SimulationEvent::WeaponHitBody {
            striker: Striker::Player,
            weapon: ItemKind::ShortSword,
            ..
        }
    )));
    assert!(thrust.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: HEAVY.damage,
        health: DESERTER_MAX_HEALTH - HEAVY.damage,
    }));
}

#[test]
fn the_great_sword_has_its_own_heavy_cut() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(false));
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(70),
        ItemKind::GreatSword,
        1,
    ));

    let events = strike(
        &mut simulation,
        PlayerCommand::HeavyAttack,
        GREAT_SWORD_HEAVY_SWING,
    );

    assert!(events.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: GREAT_SWORD_HEAVY_SWING.damage,
        health: DESERTER_MAX_HEALTH - GREAT_SWORD_HEAVY_SWING.damage,
    }));
}

#[test]
fn a_heavy_blow_can_break_the_raised_shield() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));

    let events = strike(&mut simulation, PlayerCommand::HeavyAttack, HEAVY);

    assert!(blocked(&events));
    assert!(guard_broken(&events));
    assert_eq!(action(&simulation), Some(CreatureAction::GuardBroken));
    assert_eq!(
        simulation.fighter(FOE).map(|fighter| fighter.health),
        Some(DESERTER_MAX_HEALTH - DESERTER_SHIELD_GUARD.damage_through(HEAVY.damage))
    );
}

#[test]
fn a_heavy_blow_on_the_shield_usually_does_not_break_it() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    simulation.tick(&[PlayerCommand::HeavyAttack]);
    run(&mut simulation, DESERTER_REACTION_TICKS);
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));
    simulation.set_dice(Dice::Loaded(false));

    let events = run(&mut simulation, HEAVY.strike_tick - DESERTER_REACTION_TICKS);

    assert!(blocked(&events));
    assert!(!guard_broken(&events));
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));
}

#[test]
fn a_light_blow_never_breaks_the_shield() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));

    let events = strike(&mut simulation, PlayerCommand::Attack, LIGHT);

    assert!(blocked(&events));
    assert!(!guard_broken(&events));
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));
}

#[test]
fn a_broken_guard_leaves_him_open_to_the_next_blow() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    strike(&mut simulation, PlayerCommand::HeavyAttack, HEAVY);
    finish(&mut simulation, HEAVY);
    let health = simulation.fighter(FOE).map_or(0, |fighter| fighter.health);

    let events = strike(&mut simulation, PlayerCommand::Attack, LIGHT);

    assert!(!blocked(&events));
    assert!(events.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: LIGHT.damage,
        health: health - LIGHT.damage,
    }));
}

#[test]
fn he_recovers_from_a_broken_guard() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    strike(&mut simulation, PlayerCommand::HeavyAttack, HEAVY);
    simulation.set_dice(Dice::Loaded(false));

    run(&mut simulation, DESERTER_GUARD_BROKEN_TICKS - 2);
    assert_eq!(action(&simulation), Some(CreatureAction::GuardBroken));

    run(&mut simulation, 1);
    assert_ne!(action(&simulation), Some(CreatureAction::GuardBroken));
}

fn lunged_positions(events: &[SimulationEvent]) -> Vec<GroundVector> {
    events
        .iter()
        .filter_map(|event| match event {
            SimulationEvent::PlayerLunged { position } => Some(*position),
            _ => None,
        })
        .collect()
}

#[test]
fn the_heavy_thrust_carries_the_hero_forward() {
    let mut simulation = arena(6.0, Dice::Loaded(false));
    let start = simulation.player().position;

    let mut events = simulation.tick(&[PlayerCommand::HeavyAttack]);
    events.extend(run(&mut simulation, HEAVY.duration_ticks));

    let travelled = start.z - simulation.player().position.z;
    assert!((travelled - HEAVY.lunge.distance).abs() < 0.01);
    assert!((simulation.player().position.x - start.x).abs() < 0.001);
    let steps = lunged_positions(&events);
    assert_eq!(
        steps.len() as u32,
        HEAVY.lunge.end_tick - HEAVY.lunge.start_tick
    );
    assert_eq!(steps.last(), Some(&simulation.player().position));
}

#[test]
fn the_thrust_lunge_happens_before_the_blade_lands() {
    let mut simulation = arena(6.0, Dice::Loaded(false));
    let start = simulation.player().position;
    simulation.tick(&[PlayerCommand::HeavyAttack]);

    run(&mut simulation, HEAVY.lunge.start_tick - 1);
    assert_eq!(simulation.player().position, start);

    run(&mut simulation, HEAVY.strike_tick - HEAVY.lunge.start_tick);
    assert!(start.z - simulation.player().position.z > HEAVY.lunge.distance * 0.8);
}

#[test]
fn the_thrust_reaches_a_foe_the_light_blow_cannot() {
    let distance = LIGHT.reach + 1.0;
    let mut light = arena(distance, Dice::Loaded(false));
    let light_events = strike(&mut light, PlayerCommand::Attack, LIGHT);
    let mut heavy = arena(distance, Dice::Loaded(false));
    let heavy_events = strike(&mut heavy, PlayerCommand::HeavyAttack, HEAVY);

    let hit = |events: &[SimulationEvent]| {
        events
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
    };
    assert!(!hit(&light_events));
    assert!(hit(&heavy_events));
}

#[test]
fn the_thrust_lunge_stops_against_the_foe() {
    let mut simulation = arena(1.2, Dice::Loaded(false));
    simulation.tick(&[PlayerCommand::HeavyAttack]);
    run(&mut simulation, HEAVY.duration_ticks);

    let gap = simulation.player().position.z - FOE_HOME.z;
    assert!(gap > 0.5);
}

#[test]
fn the_light_blow_and_the_great_sword_cut_stand_their_ground() {
    let mut simulation = arena(6.0, Dice::Loaded(false));
    let start = simulation.player().position;
    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(&mut simulation, LIGHT.duration_ticks));
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(70),
        ItemKind::GreatSword,
        1,
    ));
    events.extend(simulation.tick(&[PlayerCommand::HeavyAttack]));
    events.extend(run(&mut simulation, GREAT_SWORD_HEAVY_SWING.duration_ticks));

    assert!(lunged_positions(&events).is_empty());
    assert_eq!(simulation.player().position, start);
}
