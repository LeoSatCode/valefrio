mod common;

use valefrio_sim::{
    EquipmentItem, GREAT_SWORD_ATTACK_STAMINA_PERCENT, GREAT_SWORD_SWING, ItemInstanceId, ItemKind,
    PlayerCommand, SHORT_SWORD_ATTACK_STAMINA_PERCENT, SHORT_SWORD_SWING,
    STAMINA_RECOVERY_DELAY_TICKS, Simulation, SimulationEvent,
};

const _: () = assert!(SHORT_SWORD_SWING.stamina_cost_percent == SHORT_SWORD_ATTACK_STAMINA_PERCENT);
const _: () = assert!(GREAT_SWORD_SWING.stamina_cost_percent == GREAT_SWORD_ATTACK_STAMINA_PERCENT);
const _: () = assert!(SHORT_SWORD_ATTACK_STAMINA_PERCENT < GREAT_SWORD_ATTACK_STAMINA_PERCENT);

fn stamina(simulation: &Simulation) -> f32 {
    simulation.player().stamina.fraction()
}

fn spent_fraction(percent: u32) -> f32 {
    1.0 - percent as f32 / 100.0
}

fn holding_great_sword() -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(900),
        ItemKind::GreatSword,
        1,
    ));
    simulation
}

#[test]
fn the_short_sword_attack_spends_stamina() {
    let mut simulation = common::in_main_hall();

    let events = simulation.tick(&[PlayerCommand::Attack]);

    assert!(
        (stamina(&simulation) - spent_fraction(SHORT_SWORD_ATTACK_STAMINA_PERCENT)).abs() < 0.001
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, SimulationEvent::StaminaChanged { .. }))
    );
}

#[test]
fn the_great_sword_attack_spends_more_stamina() {
    let mut simulation = holding_great_sword();

    simulation.tick(&[PlayerCommand::Attack]);

    assert!(
        (stamina(&simulation) - spent_fraction(GREAT_SWORD_ATTACK_STAMINA_PERCENT)).abs() < 0.001
    );
}

#[test]
fn stamina_waits_before_recovering_after_an_attack() {
    let mut simulation = common::in_main_hall();
    simulation.tick(&[PlayerCommand::Attack]);
    let after_swing = stamina(&simulation);

    for _ in 0..STAMINA_RECOVERY_DELAY_TICKS - 1 {
        simulation.tick(&[]);
    }
    assert_eq!(stamina(&simulation), after_swing);

    for _ in 0..10 {
        simulation.tick(&[]);
    }
    assert!(stamina(&simulation) > after_swing);
}

#[test]
fn a_refused_attack_spends_no_stamina() {
    let mut simulation = common::in_main_hall();
    simulation.player_mut().loadout = Default::default();

    simulation.tick(&[PlayerCommand::Attack]);

    assert!(simulation.player().stamina.is_full());
}

#[test]
fn chained_attacks_end_in_exhaustion() {
    let mut simulation = common::in_main_hall();

    for _ in 0..40 {
        if simulation.player().stamina.is_exhausted() {
            break;
        }
        simulation.tick(&[PlayerCommand::Attack]);
        for _ in 0..SHORT_SWORD_SWING.duration_ticks {
            simulation.tick(&[]);
        }
    }

    assert!(simulation.player().stamina.is_exhausted());
}
