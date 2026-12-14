mod common;

use valefrio_sim::{
    CRACKED_SHIELD_GUARD, Creature, CreatureAction, CreatureId, CreatureKind,
    DESERTER_STRIKE_DAMAGE, DESERTER_WEAPON, EquipmentSlot, GroundVector, PLAYER_GUARD_BREAK_TICKS,
    PLAYER_GUARD_WALK_SPEED, PLAYER_MAX_HEALTH, PLAYER_WALK_SPEED, PlayerCommand,
    STAMINA_RECOVERY_DELAY_TICKS, Simulation, SimulationEvent, TICK_SECONDS,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const BLOCKED_HIT: u32 = CRACKED_SHIELD_GUARD.damage_through(DESERTER_STRIKE_DAMAGE);
const _: () = assert!(PLAYER_GUARD_WALK_SPEED < PLAYER_WALK_SPEED);

fn arena(facing: GroundVector) -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_fighter(Creature::new(FOE, CreatureKind::Deserter, FOE_HOME));
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 1.4);
    simulation.player_mut().facing = facing;
    simulation
}

fn guard_until_struck(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        let tick = simulation.tick(&[PlayerCommand::Guard]);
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

fn damage_taken(events: &[SimulationEvent]) -> Vec<u32> {
    events
        .iter()
        .filter_map(|event| match *event {
            SimulationEvent::PlayerDamaged { amount, .. } => Some(amount),
            _ => None,
        })
        .collect()
}

fn toward_foe() -> GroundVector {
    GroundVector::new(0.0, -1.0)
}

#[test]
fn holding_guard_raises_the_shield() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::Guard]);

    assert!(simulation.player().guarding);
    assert!(events.contains(&SimulationEvent::PlayerGuardChanged { raised: true }));
}

#[test]
fn releasing_guard_lowers_the_shield() {
    let mut simulation = common::in_main_hall();
    simulation.tick(&[PlayerCommand::Guard]);

    let events = simulation.tick(&[]);

    assert!(!simulation.player().guarding);
    assert!(events.contains(&SimulationEvent::PlayerGuardChanged { raised: false }));
}

#[test]
fn there_is_no_guard_without_a_shield_in_the_off_hand() {
    let mut simulation = common::in_main_hall();
    simulation.tick(&[PlayerCommand::UnequipSlot {
        slot: EquipmentSlot::OffHand,
    }]);

    let events = simulation.tick(&[PlayerCommand::Guard]);

    assert!(!simulation.player().guarding);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerGuardChanged { .. }))
    );
}

#[test]
fn the_player_walks_slowly_behind_a_raised_shield() {
    let mut simulation = common::in_main_hall();
    let start = simulation.player().position;
    let direction = GroundVector::new(1.0, 0.0);

    simulation.tick(&[
        PlayerCommand::Guard,
        PlayerCommand::Move {
            direction,
            gait: valefrio_sim::Gait::Run,
        },
    ]);

    let moved = simulation.player().position.distance_to(start);
    assert!((moved - PLAYER_GUARD_WALK_SPEED * TICK_SECONDS).abs() < 1e-5);
}

#[test]
fn a_shield_facing_the_strike_takes_most_of_the_damage_and_some_breath() {
    let mut simulation = arena(toward_foe());

    let events = guard_until_struck(&mut simulation);

    assert!(events.contains(&SimulationEvent::PlayerBlocked {
        creature_id: FOE,
        weapon: Some(DESERTER_WEAPON),
        position: simulation.player().position,
    }));
    assert_eq!(damage_taken(&events), vec![BLOCKED_HIT]);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH - BLOCKED_HIT);
    let left = 1.0 - CRACKED_SHIELD_GUARD.stamina_cost_percent as f32 / 100.0;
    assert!((simulation.player().stamina.fraction() - left).abs() < 1e-5);
}

#[test]
fn a_strike_from_behind_the_shield_lands_in_full() {
    let mut simulation = arena(GroundVector::new(0.0, 1.0));

    let events = guard_until_struck(&mut simulation);

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerBlocked { .. }))
    );
    assert_eq!(damage_taken(&events), vec![DESERTER_STRIKE_DAMAGE]);
}

#[test]
fn blocking_without_breath_left_breaks_the_guard_and_staggers_the_player() {
    let mut simulation = arena(toward_foe());
    simulation.player_mut().stamina = short_of_one_block();

    let events = guard_until_struck(&mut simulation);

    assert!(events.contains(&SimulationEvent::PlayerGuardBroken));
    assert!(!simulation.player().guarding);
    assert!(simulation.player().stamina.is_exhausted());
    assert_eq!(
        simulation.player().stagger_ticks_left,
        PLAYER_GUARD_BREAK_TICKS
    );
}

#[test]
fn a_staggered_player_can_neither_move_nor_raise_the_shield() {
    let mut simulation = arena(toward_foe());
    simulation.player_mut().stamina = short_of_one_block();
    guard_until_struck(&mut simulation);
    let position = simulation.player().position;

    let events = simulation.tick(&[
        PlayerCommand::Guard,
        PlayerCommand::Move {
            direction: GroundVector::new(1.0, 0.0),
            gait: Default::default(),
        },
    ]);

    assert_eq!(simulation.player().position, position);
    assert!(!simulation.player().guarding);
    assert!(!events.contains(&SimulationEvent::PlayerGuardChanged { raised: true }));
}

#[test]
fn an_exhausted_player_cannot_raise_the_shield() {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().stamina = exhausted_to(0);

    simulation.tick(&[PlayerCommand::Guard]);

    assert!(!simulation.player().guarding);
}

#[test]
fn attacking_lowers_the_shield() {
    let mut simulation = common::in_main_hall();
    simulation.tick(&[PlayerCommand::Guard]);

    let events = simulation.tick(&[PlayerCommand::Guard, PlayerCommand::Attack]);

    assert!(!simulation.player().guarding);
    assert!(events.contains(&SimulationEvent::PlayerGuardChanged { raised: false }));
}

#[test]
fn breath_does_not_come_back_while_the_shield_is_raised() {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().stamina = short_of_one_block();
    let before = simulation.player().stamina;

    for _ in 0..(STAMINA_RECOVERY_DELAY_TICKS + 120) {
        simulation.tick(&[PlayerCommand::Guard]);
    }

    assert_eq!(simulation.player().stamina.fraction(), before.fraction());
}

#[test]
fn breath_comes_back_a_moment_after_the_shield_is_lowered() {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().stamina = short_of_one_block();
    simulation.tick(&[PlayerCommand::Guard]);
    let lowered = simulation.player().stamina.fraction();

    for _ in 0..STAMINA_RECOVERY_DELAY_TICKS {
        simulation.tick(&[]);
    }
    assert_eq!(simulation.player().stamina.fraction(), lowered);
    simulation.tick(&[]);

    assert!(simulation.player().stamina.fraction() > lowered);
}

#[test]
fn three_blocked_strikes_in_a_row_break_a_fresh_guard() {
    let mut simulation = arena(toward_foe());
    let mut blocks = 0;

    for _ in 0..3600 {
        let events = simulation.tick(&[PlayerCommand::Guard]);
        blocks += events
            .iter()
            .filter(|event| matches!(event, SimulationEvent::PlayerBlocked { .. }))
            .count();
        if events.contains(&SimulationEvent::PlayerGuardBroken) {
            assert_eq!(blocks, 3);
            return;
        }
    }
    panic!("the guard never broke");
}

#[test]
fn the_deserter_keeps_its_rhythm_against_a_raised_shield() {
    let mut simulation = arena(toward_foe());

    guard_until_struck(&mut simulation);

    assert_eq!(
        simulation.fighter(FOE).map(|fighter| fighter.action),
        Some(CreatureAction::Recover)
    );
}

fn short_of_one_block() -> valefrio_sim::Stamina {
    exhausted_to(CRACKED_SHIELD_GUARD.stamina_cost_percent - 10)
}

fn exhausted_to(percent_left: u32) -> valefrio_sim::Stamina {
    let mut simulation = common::in_main_hall();
    let run_ticks = (100 - percent_left) * 240 / 100;
    for _ in 0..run_ticks {
        simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(1.0, 0.0),
            gait: valefrio_sim::Gait::Run,
        }]);
        simulation.player_mut().position = GroundVector::ZERO;
    }
    simulation.player().stamina
}
