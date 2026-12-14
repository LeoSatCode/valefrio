mod common;

use valefrio_sim::{
    Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_AIM_LOCK_TICKS,
    DESERTER_FLINCH_TICKS, DESERTER_GUARD_WALK_SPEED, DESERTER_MAX_HEALTH, DESERTER_RECOVERY_TICKS,
    DESERTER_STRIKE_DAMAGE, DESERTER_STRIKES_PER_BREATH, DESERTER_WINDUP_TICKS, EquipmentItem,
    GREAT_SWORD_SWING, GroundVector, ItemInstanceId, ItemKind, PLAYER_MAX_HEALTH,
    PLAYER_RESPAWN_FACING, PLAYER_RESPAWN_POSITION, PLAYER_RESPAWN_TICKS, PLAYER_WALK_SPEED,
    PlayerCommand, SHORT_SWORD_SWING, Simulation, SimulationEvent, WeaponSwing,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const _: () = assert!(DESERTER_GUARD_WALK_SPEED < PLAYER_WALK_SPEED);
const SWING: WeaponSwing = SHORT_SWORD_SWING;
const _: () = assert!(DESERTER_WINDUP_TICKS > SWING.strike_tick);
const _: () = assert!(SHORT_SWORD_SWING.reach < GREAT_SWORD_SWING.reach);

fn arena(player_offset: f32) -> Simulation {
    let mut simulation = common::in_main_hall();
    simulation.spawn_fighter(Creature::new(FOE, CreatureKind::Deserter, FOE_HOME));
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, player_offset);
    simulation.player_mut().facing = GroundVector::new(0.0, -1.0);
    simulation
}

fn action(simulation: &Simulation) -> Option<CreatureAction> {
    simulation.fighter(FOE).map(|fighter| fighter.action)
}

fn run(simulation: &mut Simulation, ticks: u32) -> Vec<SimulationEvent> {
    (0..ticks).flat_map(|_| simulation.tick(&[])).collect()
}

fn run_until_wind_up(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        events.extend(simulation.tick(&[]));
        if action(simulation) == Some(CreatureAction::WindUp) {
            return events;
        }
    }
    panic!("the deserter never wound up a strike");
}

fn walk(simulation: &mut Simulation, direction: GroundVector, ticks: u32) {
    for _ in 0..ticks {
        simulation.tick(&[PlayerCommand::Move {
            direction,
            gait: Default::default(),
        }]);
    }
}

fn swing(simulation: &mut Simulation) -> Vec<SimulationEvent> {
    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(simulation, SWING.strike_tick));
    events
}

fn struck(events: &[SimulationEvent]) -> Vec<bool> {
    events
        .iter()
        .filter_map(|event| match *event {
            SimulationEvent::CreatureStruck { landed, .. } => Some(landed),
            _ => None,
        })
        .collect()
}

#[test]
fn the_player_starts_with_full_health() {
    assert_eq!(Simulation::new().player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn a_deserter_walks_in_guard_toward_a_player_in_sight() {
    let mut simulation = arena(4.0);

    let events = run(&mut simulation, 30);

    let foe = simulation.creature(FOE).expect("the deserter is alive");
    assert_eq!(action(&simulation), Some(CreatureAction::Approach));
    assert!(foe.position.distance_to(FOE_HOME) > 0.3);
    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::CreatureMoved { creature_id: FOE, speed, .. }
            if *speed == DESERTER_GUARD_WALK_SPEED
    )));
}

#[test]
fn a_deserter_close_enough_winds_up_a_strike() {
    let mut simulation = arena(1.2);

    let events = run(&mut simulation, 2);

    assert_eq!(action(&simulation), Some(CreatureAction::WindUp));
    assert!(events.contains(&SimulationEvent::CreatureActionChanged {
        creature_id: FOE,
        action: CreatureAction::WindUp,
    }));
}

#[test]
fn a_strike_that_lands_hurts_the_player_only_after_the_wind_up() {
    let mut simulation = arena(1.2);
    run_until_wind_up(&mut simulation);

    run(&mut simulation, DESERTER_WINDUP_TICKS - 1);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
    let events = run(&mut simulation, 1);

    assert_eq!(struck(&events), vec![true]);
    assert_eq!(
        simulation.player().health,
        PLAYER_MAX_HEALTH - DESERTER_STRIKE_DAMAGE
    );
    assert!(events.contains(&SimulationEvent::PlayerDamaged {
        amount: DESERTER_STRIKE_DAMAGE,
        health: PLAYER_MAX_HEALTH - DESERTER_STRIKE_DAMAGE,
    }));
    assert_eq!(action(&simulation), Some(CreatureAction::Recover));
}

#[test]
fn walking_out_of_reach_during_the_wind_up_dodges_the_strike() {
    let mut simulation = arena(1.2);
    run_until_wind_up(&mut simulation);

    walk(&mut simulation, GroundVector::new(0.0, 1.0), 30);
    let events = run(&mut simulation, DESERTER_WINDUP_TICKS);

    assert_eq!(struck(&events), vec![false]);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn the_deserter_stops_aiming_just_before_the_strike() {
    let mut simulation = arena(1.2);
    run_until_wind_up(&mut simulation);
    run(
        &mut simulation,
        DESERTER_WINDUP_TICKS - DESERTER_AIM_LOCK_TICKS,
    );

    simulation.player_mut().position = FOE_HOME + GroundVector::new(1.2, 0.0);
    let events = run(&mut simulation, DESERTER_AIM_LOCK_TICKS);

    assert_eq!(struck(&events), vec![false]);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn the_deserter_runs_out_of_breath_after_its_strikes() {
    let mut simulation = arena(1.2);
    let mut seen = Vec::new();

    for _ in 0..1200 {
        for event in simulation.tick(&[]) {
            if let SimulationEvent::CreatureActionChanged { action, .. } = event {
                seen.push(action);
            }
        }
        if action(&simulation) == Some(CreatureAction::Winded) {
            break;
        }
    }

    let strikes = seen
        .iter()
        .filter(|action| **action == CreatureAction::WindUp)
        .count();
    assert_eq!(strikes as u32, DESERTER_STRIKES_PER_BREATH);
    assert_eq!(seen.last(), Some(&CreatureAction::Winded));
}

#[test]
fn four_landed_strikes_kill_the_player_who_returns_to_the_hall_entrance() {
    let mut simulation = arena(1.2);
    let mut events = Vec::new();

    for _ in 0..3000 {
        events.extend(simulation.tick(&[]));
        simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 1.2);
        if events.contains(&SimulationEvent::PlayerDied) {
            break;
        }
    }

    assert_eq!(PLAYER_MAX_HEALTH / DESERTER_STRIKE_DAMAGE, 4);
    assert!(events.contains(&SimulationEvent::PlayerDied));
    assert!(!simulation.player_is_alive());
    let events = run(&mut simulation, PLAYER_RESPAWN_TICKS);
    assert!(events.contains(&SimulationEvent::PlayerRespawned {
        position: PLAYER_RESPAWN_POSITION,
        facing: PLAYER_RESPAWN_FACING,
    }));
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
    assert_eq!(simulation.player().position, PLAYER_RESPAWN_POSITION);
    let foe = simulation.creature(FOE).expect("the deserter is alive");
    assert_eq!(foe.position, FOE_HOME);
    assert_eq!(
        simulation.fighter(FOE).map(|fighter| fighter.health),
        Some(DESERTER_MAX_HEALTH)
    );
}

#[test]
fn a_dead_player_ignores_commands_until_respawning() {
    let mut simulation = arena(1.2);
    simulation.player_mut().health = DESERTER_STRIKE_DAMAGE;
    run_until_wind_up(&mut simulation);
    run(&mut simulation, DESERTER_WINDUP_TICKS);
    let corpse = simulation.player().position;

    walk(&mut simulation, GroundVector::new(1.0, 0.0), 30);

    assert_eq!(simulation.player().position, corpse);
}

#[test]
fn the_short_sword_hurts_a_deserter_in_front_and_makes_it_flinch() {
    let mut simulation = arena(1.8);

    let events = swing(&mut simulation);

    assert!(events.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: SWING.damage,
        health: DESERTER_MAX_HEALTH - SWING.damage,
    }));
    assert_eq!(action(&simulation), Some(CreatureAction::Flinch));
}

#[test]
fn the_sword_lands_only_at_the_cut_of_the_swing() {
    let mut simulation = arena(1.8);
    simulation.tick(&[PlayerCommand::Attack]);

    let early = run(&mut simulation, SWING.strike_tick - 1);
    let cut = run(&mut simulation, 1);
    let late = run(&mut simulation, SWING.ticks_left_at_strike());

    let damaged = |events: &[SimulationEvent]| {
        events
            .iter()
            .filter(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
            .count()
    };
    assert_eq!(damaged(&early), 0);
    assert_eq!(damaged(&cut), 1);
    assert_eq!(damaged(&late), 0);
}

#[test]
fn the_sword_misses_a_deserter_behind_the_player() {
    let mut simulation = arena(1.8);
    simulation.player_mut().facing = GroundVector::new(0.0, 1.0);

    let events = swing(&mut simulation);

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
    );
}

#[test]
fn a_hit_during_the_wind_up_cancels_the_strike() {
    let mut simulation = arena(1.4);
    run_until_wind_up(&mut simulation);

    let mut events = swing(&mut simulation);
    events.extend(run(&mut simulation, DESERTER_FLINCH_TICKS));

    assert!(struck(&events).is_empty());
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn the_deserter_death_tells_where_he_fell() {
    let mut simulation = arena(1.8);
    let mut events = Vec::new();
    let mut last_position = FOE_HOME;

    for _ in 0..4 {
        if let Some(foe) = simulation.creature(FOE) {
            last_position = foe.position;
        }
        simulation.player_mut().position = last_position + GroundVector::new(0.0, 1.8);
        simulation.player_mut().facing = GroundVector::new(0.0, -1.0);
        simulation.player_mut().health = PLAYER_MAX_HEALTH;
        events.extend(swing(&mut simulation));
        events.extend(run(&mut simulation, SWING.ticks_left_at_strike()));
    }

    let fallen_at = events.iter().find_map(|event| match event {
        SimulationEvent::CreatureDied {
            creature_id,
            position,
        } if *creature_id == FOE => Some(*position),
        _ => None,
    });
    let fallen_at = fallen_at.expect("the deserter should have died");
    assert!(fallen_at.distance_to(last_position) < 0.5);
    assert!(fallen_at.distance_to(GroundVector::ZERO) > 1.0);
}

#[test]
fn four_short_sword_hits_kill_a_deserter_and_free_the_way() {
    let mut simulation = arena(1.8);
    let mut events = Vec::new();

    for _ in 0..4 {
        simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 1.8);
        simulation.player_mut().facing = GroundVector::new(0.0, -1.0);
        simulation.player_mut().health = PLAYER_MAX_HEALTH;
        events.extend(swing(&mut simulation));
        events.extend(run(&mut simulation, SWING.ticks_left_at_strike()));
    }

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::CreatureDied { creature_id, .. } if *creature_id == FOE
    )));
    assert!(simulation.creature(FOE).is_none());
    assert!(simulation.fighter(FOE).is_none());
    assert_eq!(DESERTER_MAX_HEALTH.div_ceil(SWING.damage), 4);
}

#[test]
fn a_deserter_recovers_slowly_after_each_strike() {
    let mut simulation = arena(1.2);
    run_until_wind_up(&mut simulation);
    run(&mut simulation, DESERTER_WINDUP_TICKS);

    run(&mut simulation, DESERTER_RECOVERY_TICKS - 1);

    assert_eq!(action(&simulation), Some(CreatureAction::Recover));
}

#[test]
fn a_breathless_deserter_catches_its_breath_instead_of_striking() {
    let mut simulation = arena(4.0);
    for _ in 0..DESERTER_STRIKES_PER_BREATH {
        simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 1.2);
        run_until_wind_up(&mut simulation);
        simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 4.0);
        run(
            &mut simulation,
            DESERTER_WINDUP_TICKS + DESERTER_RECOVERY_TICKS,
        );
    }
    simulation.player_mut().position = FOE_HOME + GroundVector::new(0.0, 1.8);
    simulation.player_mut().facing = GroundVector::new(0.0, -1.0);
    swing(&mut simulation);

    let events = run(&mut simulation, DESERTER_FLINCH_TICKS + 30);

    assert!(!events.contains(&SimulationEvent::CreatureActionChanged {
        creature_id: FOE,
        action: CreatureAction::WindUp,
    }));
}

#[test]
fn the_great_sword_keeps_its_slower_heavier_swing() {
    let mut simulation = arena(2.2);
    simulation.player_mut().loadout.equip(EquipmentItem::new(
        ItemInstanceId(70),
        ItemKind::GreatSword,
        1,
    ));
    simulation.tick(&[PlayerCommand::Attack]);

    let early = run(&mut simulation, GREAT_SWORD_SWING.strike_tick - 1);
    let cut = run(&mut simulation, 1);
    let rest = run(&mut simulation, GREAT_SWORD_SWING.ticks_left_at_strike());

    assert!(
        !early
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
    );
    assert!(cut.contains(&SimulationEvent::CreatureDamaged {
        creature_id: FOE,
        amount: GREAT_SWORD_SWING.damage,
        health: DESERTER_MAX_HEALTH - GREAT_SWORD_SWING.damage,
    }));
    assert!(rest.contains(&SimulationEvent::PlayerAttackFinished));
    assert_eq!(simulation.player().attack_ticks_left, 0);
}

#[test]
fn the_short_sword_cannot_reach_as_far_as_the_great_sword() {
    let mut simulation = arena(3.0);

    let events = swing(&mut simulation);

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::CreatureDamaged { .. }))
    );
}
