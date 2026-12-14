mod common;

use valefrio_sim::{
    Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_BLOCK_PUSHBACK_DISTANCE,
    DESERTER_BLOCK_PUSHBACK_TICKS, DESERTER_GUARD_LINGER_TICKS, DESERTER_GUARD_TICKS,
    DESERTER_HEAVY_BLOCK_PUSHBACK_DISTANCE, DESERTER_MAX_HEALTH, DESERTER_REACTION_TICKS,
    DESERTER_SHIELD_GUARD, Dice, GroundVector, ItemKind, PlayerCommand, SHORT_SWORD_HEAVY_SWING,
    SHORT_SWORD_SWING, Simulation, SimulationEvent, WeaponSwing,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const SWING: WeaponSwing = SHORT_SWORD_SWING;
const CLOSE: f32 = 1.4;
const STEPPING_IN: f32 = 2.2;
const _: () = assert!(DESERTER_GUARD_TICKS > SWING.strike_tick);
const _: () = assert!(DESERTER_REACTION_TICKS < SWING.strike_tick);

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

fn health(simulation: &Simulation) -> u32 {
    simulation.fighter(FOE).map_or(0, |fighter| fighter.health)
}

fn run(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    (0..ticks).flat_map(|_| simulation.tick(&[])).collect()
}

fn run_until(simulation: &mut Simulation, wanted: CreatureAction) {
    for _ in 0..1200 {
        simulation.tick(&[]);
        if action(simulation) == Some(wanted) {
            return;
        }
    }
    panic!("the deserter never reached {wanted:?}");
}

fn swing(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(simulation, SWING.strike_tick));
    events
}

fn blocked(events: &[SimulationEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, SimulationEvent::CreatureBlocked { .. }))
}

fn guarded_during(events: &[SimulationEvent]) -> bool {
    events.contains(&SimulationEvent::CreatureActionChanged {
        creature_id: FOE,
        action: CreatureAction::Guard,
    })
}

#[test]
fn a_wary_deserter_raises_his_shield_when_he_sees_the_swing_coming() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    simulation.tick(&[PlayerCommand::Attack]);

    run(&mut simulation, DESERTER_REACTION_TICKS - 1);
    assert_ne!(action(&simulation), Some(CreatureAction::Guard));

    run(&mut simulation, 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));
}

#[test]
fn the_swing_he_saw_coming_lands_on_his_shield() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));

    let events = swing(&mut simulation);

    let through = DESERTER_SHIELD_GUARD.damage_through(SWING.damage);
    assert!(events.contains(&SimulationEvent::CreatureBlocked {
        creature_id: FOE,
        weapon: ItemKind::ShortSword,
        position: simulation.creature(FOE).expect("he lives").position,
    }));
    assert!(events.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: through,
        health: DESERTER_MAX_HEALTH - through,
    }));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::WeaponHitBody { .. }))
    );
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));
}

#[test]
fn an_unwary_deserter_takes_the_blow() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(false));

    let events = swing(&mut simulation);

    assert!(!guarded_during(&events));
    assert!(!blocked(&events));
    assert_eq!(health(&simulation), DESERTER_MAX_HEALTH - SWING.damage);
    assert_eq!(action(&simulation), Some(CreatureAction::Flinch));
}

#[test]
fn he_lowers_the_shield_a_moment_after_the_swing_ends() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    simulation.tick(&[PlayerCommand::Attack]);
    run(&mut simulation, DESERTER_REACTION_TICKS);
    let guard_ticks = SWING.duration_ticks - DESERTER_REACTION_TICKS + DESERTER_GUARD_LINGER_TICKS;

    run(&mut simulation, guard_ticks - 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Guard));

    run(&mut simulation, 1);
    assert_ne!(action(&simulation), Some(CreatureAction::Guard));
}

#[test]
fn he_ignores_a_swing_that_could_never_reach_him() {
    let mut simulation = arena(5.0, Dice::Loaded(true));

    let events = swing(&mut simulation);

    assert!(!guarded_during(&events));
}

#[test]
fn he_ignores_a_swing_aimed_elsewhere() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    simulation.player_mut().facing = GroundVector::new(0.0, 1.0);

    let events = swing(&mut simulation);

    assert!(!guarded_during(&events));
}

#[test]
fn a_deserter_winding_up_is_committed_and_cannot_raise_his_shield() {
    let mut simulation = arena(CLOSE, Dice::Loaded(false));
    run_until(&mut simulation, CreatureAction::WindUp);
    simulation.set_dice(Dice::Loaded(true));

    let events = swing(&mut simulation);

    assert!(!guarded_during(&events));
    assert_eq!(health(&simulation), DESERTER_MAX_HEALTH - SWING.damage);
    assert_eq!(action(&simulation), Some(CreatureAction::Flinch));
}

#[test]
fn a_recovering_deserter_cannot_raise_his_shield() {
    let mut simulation = arena(CLOSE, Dice::Loaded(false));
    run_until(&mut simulation, CreatureAction::Recover);
    simulation.set_dice(Dice::Loaded(true));

    let events = swing(&mut simulation);

    assert!(!guarded_during(&events));
    assert_eq!(health(&simulation), DESERTER_MAX_HEALTH - SWING.damage);
}

#[test]
fn after_a_strike_he_sometimes_stands_in_guard_before_the_next() {
    let mut cautious = arena(CLOSE, Dice::Loaded(true));
    run_until(&mut cautious, CreatureAction::Recover);
    run_until(&mut cautious, CreatureAction::Guard);
    run(&mut cautious, DESERTER_GUARD_TICKS - 1);
    assert_eq!(action(&cautious), Some(CreatureAction::Guard));
    run(&mut cautious, 2);
    assert_eq!(action(&cautious), Some(CreatureAction::WindUp));

    let mut eager = arena(CLOSE, Dice::Loaded(false));
    run_until(&mut eager, CreatureAction::Recover);
    let mut seen = Vec::new();
    for _ in 0..200 {
        seen.extend(eager.tick(&[]));
        if action(&eager) == Some(CreatureAction::WindUp) {
            break;
        }
    }
    assert!(!guarded_during(&seen));
    assert_eq!(action(&eager), Some(CreatureAction::WindUp));
}

#[test]
fn with_real_dice_he_sometimes_reads_the_swing_and_sometimes_does_not() {
    let outcomes: Vec<bool> = (0..40)
        .map(|seed| {
            let mut simulation = arena(STEPPING_IN, Dice::seeded(seed));
            blocked(&swing(&mut simulation))
        })
        .collect();

    assert!(outcomes.contains(&true));
    assert!(outcomes.contains(&false));
}

#[test]
fn a_blow_from_behind_his_shield_lands_in_full_and_staggers_him() {
    let mut simulation = arena(CLOSE, Dice::Loaded(true));
    run_until(&mut simulation, CreatureAction::Guard);
    simulation.set_dice(Dice::Loaded(false));
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, -CLOSE);
    simulation.player_mut().facing = GroundVector::new(0.0, 1.0);

    let events = swing(&mut simulation);

    assert!(!blocked(&events));
    assert!(events.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: SWING.damage,
        health: DESERTER_MAX_HEALTH - SWING.damage,
    }));
    assert_eq!(action(&simulation), Some(CreatureAction::Flinch));
}

#[test]
fn a_blocked_blow_that_leaves_him_desperate_still_makes_him_drop_his_weapons() {
    let mut simulation = arena(CLOSE, Dice::Loaded(false));
    for _ in 0..2 {
        run_until(&mut simulation, CreatureAction::WindUp);
        swing(&mut simulation);
        run(&mut simulation, SWING.ticks_left_at_strike());
    }
    assert_eq!(health(&simulation), DESERTER_MAX_HEALTH - 2 * SWING.damage);
    simulation.set_dice(Dice::Loaded(true));

    for _ in 0..10 {
        run_until(&mut simulation, CreatureAction::Guard);
        swing(&mut simulation);
        if action(&simulation) == Some(CreatureAction::Disarm) {
            let fighter = simulation.fighter(FOE).expect("the deserter should live");
            assert!(fighter.desperate);
            return;
        }
        assert_eq!(action(&simulation), Some(CreatureAction::Guard));
        run(&mut simulation, SWING.ticks_left_at_strike());
    }
    panic!("the deserter never dropped his weapons");
}

#[test]
fn blocking_a_blow_pushes_the_deserter_slightly_back() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));

    swing(&mut simulation);
    let at_block = simulation.creature(FOE).expect("he lives").position;
    let moved = run(&mut simulation, DESERTER_BLOCK_PUSHBACK_TICKS);
    let after = simulation.creature(FOE).expect("he lives").position;

    let pushed = at_block.z - after.z;
    assert!((pushed - DESERTER_BLOCK_PUSHBACK_DISTANCE).abs() < 0.01);
    assert!(moved.iter().any(|event| matches!(
        event,
        SimulationEvent::CreatureMoved {
            creature_id: FOE,
            ..
        }
    )));
}

#[test]
fn blocking_a_heavy_blow_pushes_the_deserter_farther_back() {
    let mut simulation = arena(STEPPING_IN, Dice::Loaded(true));
    simulation.tick(&[PlayerCommand::HeavyAttack]);
    run(&mut simulation, DESERTER_REACTION_TICKS);
    simulation.set_dice(Dice::Loaded(false));
    run(
        &mut simulation,
        SHORT_SWORD_HEAVY_SWING.strike_tick - DESERTER_REACTION_TICKS,
    );
    let at_block = simulation.creature(FOE).expect("he lives").position;
    run(&mut simulation, DESERTER_BLOCK_PUSHBACK_TICKS);
    let after = simulation.creature(FOE).expect("he lives").position;

    let pushed = at_block.z - after.z;
    assert!((pushed - DESERTER_HEAVY_BLOCK_PUSHBACK_DISTANCE).abs() < 0.01);
}
