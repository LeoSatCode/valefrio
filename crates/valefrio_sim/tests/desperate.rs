mod common;

use valefrio_sim::{
    Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_BITE_DAMAGE,
    DESERTER_CROUCH_TICKS, DESERTER_DESPERATE_HEALTH, DESERTER_DESPERATE_SPEED,
    DESERTER_DISARM_TICKS, DESERTER_GRAB_HOLD_DISTANCE, DESERTER_GRAB_REACH, DESERTER_GRAB_TICKS,
    DESERTER_GUARD_WALK_SPEED, DESERTER_LUNGE_AIM_LOCK_TICKS, DESERTER_LUNGE_RANGE,
    DESERTER_LUNGE_SPEED, DESERTER_LUNGE_TICKS, DESERTER_MAX_HEALTH, DESERTER_SHOVE_DISTANCE,
    DESERTER_SHOVE_SLIDE_TICKS, DESERTER_SHOVED_TICKS, DESERTER_STRIKES_PER_BREATH, EquipmentItem,
    GREAT_SWORD_SWING, GroundVector, ItemInstanceId, ItemKind, PLAYER_MAX_HEALTH,
    PLAYER_RESPAWN_TICKS, PLAYER_SHOVE_TICKS, PLAYER_WALK_SPEED, PlayerCommand, Simulation,
    SimulationEvent,
};

const FOE: CreatureId = CreatureId(50);
const FOE_HOME: GroundVector = GroundVector::new(0.0, -2.0);
const NORTH: GroundVector = GroundVector::new(0.0, 1.0);
const _: () = assert!(DESERTER_DESPERATE_SPEED > DESERTER_GUARD_WALK_SPEED);
const _: () = assert!(DESERTER_DESPERATE_SPEED < PLAYER_WALK_SPEED);
const _: () =
    assert!(DESERTER_LUNGE_SPEED * DESERTER_LUNGE_TICKS as f32 / 60.0 > DESERTER_LUNGE_RANGE);
const _: () = assert!(DESERTER_GRAB_HOLD_DISTANCE + DESERTER_SHOVE_DISTANCE > DESERTER_LUNGE_RANGE);
const _: () = assert!(DESERTER_GRAB_HOLD_DISTANCE <= DESERTER_GRAB_REACH);
const _: () = assert!(DESERTER_SHOVE_SLIDE_TICKS < DESERTER_SHOVED_TICKS);
const _: () =
    assert!(DESERTER_MAX_HEALTH - 2 * GREAT_SWORD_SWING.damage == DESERTER_DESPERATE_HEALTH);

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

fn run_until(
    simulation: &mut Simulation,
    wanted: CreatureAction,
    commands: &[PlayerCommand],
) -> Vec<SimulationEvent> {
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(simulation.tick(commands));
        if action(simulation) == Some(wanted) {
            return events;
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

fn desperate_arena() -> (Simulation, Vec<SimulationEvent>) {
    let mut simulation = arena();
    let mut events = strike(&mut simulation);
    events.extend(strike(&mut simulation));
    (simulation, events)
}

fn calm_down(simulation: &mut Simulation) {
    place_player(simulation, NORTH * 5.0);
    run_until(simulation, CreatureAction::Approach, &[]);
}

#[test]
fn a_deserter_at_low_health_drops_his_weapons_instead_of_flinching() {
    let (simulation, events) = desperate_arena();

    let fighter = simulation.fighter(FOE).expect("the deserter is alive");
    assert_eq!(fighter.health, DESERTER_DESPERATE_HEALTH);
    assert!(fighter.desperate);
    assert!(events.contains(&SimulationEvent::CreatureActionChanged {
        creature_id: FOE,
        action: CreatureAction::Disarm,
    }));
}

#[test]
fn the_disarm_lasts_before_the_hunt_begins() {
    let mut simulation = arena();
    strike(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.tick(&[PlayerCommand::Attack]);
    run(&mut simulation, GREAT_SWORD_SWING.strike_tick);
    assert_eq!(action(&simulation), Some(CreatureAction::Disarm));

    place_player(&mut simulation, NORTH * 4.0);
    run(&mut simulation, DESERTER_DISARM_TICKS - 2);
    assert_eq!(action(&simulation), Some(CreatureAction::Disarm));

    run(&mut simulation, 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Approach));
}

#[test]
fn a_desperate_deserter_hunts_faster_than_his_guard_walk() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 5.0);
    let before = foe_position(&simulation);

    let events = run(&mut simulation, 1);

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::CreatureMoved { creature_id: FOE, speed, .. }
            if *speed == DESERTER_DESPERATE_SPEED
    )));
    let moved = foe_position(&simulation).distance_to(before);
    assert!((moved - DESERTER_DESPERATE_SPEED / 60.0).abs() < 1e-4);
}

#[test]
fn a_desperate_deserter_crouches_before_lunging() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);

    run_until(&mut simulation, CreatureAction::Crouch, &[]);
    let crouched_at = foe_position(&simulation);
    run(&mut simulation, DESERTER_CROUCH_TICKS - 1);

    assert_eq!(action(&simulation), Some(CreatureAction::Crouch));
    assert_eq!(foe_position(&simulation), crouched_at);
    run(&mut simulation, 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Lunge));
}

#[test]
fn a_lunge_that_reaches_the_player_grabs_and_bites_him() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.player_mut().health = PLAYER_MAX_HEALTH;

    let events = run_until(&mut simulation, CreatureAction::Grab, &[]);
    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerGrabbed {
            creature_id: FOE,
            ..
        }
    )));
    assert_eq!(simulation.player().grabbed_by, Some(FOE));

    let held_at = simulation.player().position;
    let mut events = Vec::new();
    for _ in 0..DESERTER_GRAB_TICKS {
        events.extend(simulation.tick(&[
            PlayerCommand::Move {
                direction: NORTH,
                gait: Default::default(),
            },
            PlayerCommand::Attack,
        ]));
    }

    assert_eq!(simulation.player().position, held_at);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerAttacked { .. }))
    );
    assert!(events.contains(&SimulationEvent::PlayerBitten { creature_id: FOE }));
    assert!(events.contains(&SimulationEvent::PlayerReleased));
    assert_eq!(
        simulation.player().health,
        PLAYER_MAX_HEALTH - DESERTER_BITE_DAMAGE
    );
    assert!(events.contains(&SimulationEvent::CreatureHealed {
        creature_id: FOE,
        amount: DESERTER_BITE_DAMAGE,
        health: DESERTER_DESPERATE_HEALTH + DESERTER_BITE_DAMAGE,
    }));
    assert_eq!(simulation.player().grabbed_by, None);
    assert_eq!(action(&simulation), Some(CreatureAction::Shoved));
}

#[test]
fn the_deserter_holds_the_grabbed_hero_at_arms_length_facing_him() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.player_mut().health = PLAYER_MAX_HEALTH;

    run_until(&mut simulation, CreatureAction::Grab, &[]);
    let player = simulation.player().position;
    let foe = *simulation.creature(FOE).expect("alive");
    let held_at = player.distance_to(foe.position);
    assert!(
        (held_at - DESERTER_GRAB_HOLD_DISTANCE).abs() < 0.01,
        "held at {held_at}"
    );
    let toward = (player - foe.position).normalized();
    assert!(foe.facing.x * toward.x + foe.facing.z * toward.z > 0.99);

    run(&mut simulation, DESERTER_GRAB_TICKS / 2);
    assert_eq!(foe_position(&simulation), foe.position);
}

fn bitten_arena() -> (Simulation, Vec<SimulationEvent>) {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.player_mut().health = PLAYER_MAX_HEALTH;
    run_until(&mut simulation, CreatureAction::Grab, &[]);
    let events = run_until(&mut simulation, CreatureAction::Shoved, &[]);
    (simulation, events)
}

#[test]
fn the_bite_is_not_a_weapon_hit() {
    let (_, events) = bitten_arena();
    assert!(events.contains(&SimulationEvent::PlayerBitten { creature_id: FOE }));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::WeaponHitBody { .. }))
    );
}

#[test]
fn the_hero_shoves_the_deserter_off_after_the_bite() {
    let (mut simulation, events) = bitten_arena();
    assert!(events.contains(&SimulationEvent::PlayerShoved { creature_id: FOE }));

    let shoved_at = simulation.player().position;
    let mut events = Vec::new();
    for _ in 0..PLAYER_SHOVE_TICKS - 1 {
        events.extend(simulation.tick(&[
            PlayerCommand::Move {
                direction: NORTH,
                gait: Default::default(),
            },
            PlayerCommand::Attack,
        ]));
    }
    assert_eq!(simulation.player().position, shoved_at);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerAttacked { .. }))
    );
    assert!(!events.contains(&SimulationEvent::PlayerShoveFinished));

    let events = simulation.tick(&[]);
    assert!(events.contains(&SimulationEvent::PlayerShoveFinished));
    simulation.tick(&[PlayerCommand::Move {
        direction: NORTH,
        gait: Default::default(),
    }]);
    assert_ne!(simulation.player().position, shoved_at);
}

#[test]
fn the_shove_throws_the_deserter_back_out_of_lunge_range() {
    let (mut simulation, _) = bitten_arena();
    let player = simulation.player().position;
    let bitten_from = foe_position(&simulation);
    let facing = simulation.creature(FOE).expect("alive").facing;

    run(&mut simulation, DESERTER_SHOVE_SLIDE_TICKS);
    let thrown_to = foe_position(&simulation);
    let pushed = bitten_from.distance_to(thrown_to);
    assert!(
        (pushed - DESERTER_SHOVE_DISTANCE).abs() < 0.1,
        "pushed {pushed}"
    );
    assert!(player.distance_to(thrown_to) > DESERTER_LUNGE_RANGE);
    assert_eq!(simulation.creature(FOE).expect("alive").facing, facing);

    run(&mut simulation, 5);
    assert_eq!(foe_position(&simulation), thrown_to);
    assert_eq!(action(&simulation), Some(CreatureAction::Shoved));
}

#[test]
fn the_shoved_deserter_comes_back_for_more() {
    let (mut simulation, _) = bitten_arena();
    run(&mut simulation, DESERTER_SHOVED_TICKS - 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Shoved));
    run(&mut simulation, 1);
    assert_eq!(action(&simulation), Some(CreatureAction::Approach));
}

#[test]
fn a_fatal_bite_leaves_no_one_to_shove() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.player_mut().health = DESERTER_BITE_DAMAGE;
    run_until(&mut simulation, CreatureAction::Grab, &[]);
    let events = run(&mut simulation, DESERTER_GRAB_TICKS);

    assert!(events.contains(&SimulationEvent::PlayerDied));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerShoved { .. }))
    );
    assert_ne!(action(&simulation), Some(CreatureAction::Shoved));
}

#[test]
fn a_hero_grabbed_from_behind_turns_to_face_the_deserter() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    simulation.player_mut().facing = NORTH;
    simulation.player_mut().health = PLAYER_MAX_HEALTH;

    let events = run_until(&mut simulation, CreatureAction::Grab, &[]);
    let toward_foe = (foe_position(&simulation) - simulation.player().position).normalized();
    let facing = simulation.player().facing;
    assert!(facing.x * toward_foe.x + facing.z * toward_foe.z > 0.99);
    assert!(events.contains(&SimulationEvent::PlayerGrabbed {
        creature_id: FOE,
        facing: simulation.player().facing,
    }));
}

#[test]
fn stepping_aside_after_the_aim_locks_makes_the_lunge_miss() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Crouch, &[]);
    run(
        &mut simulation,
        DESERTER_CROUCH_TICKS - DESERTER_LUNGE_AIM_LOCK_TICKS,
    );

    let side = GroundVector::new(1.0, 0.0);
    let mut events = Vec::new();
    for _ in 0..(DESERTER_LUNGE_AIM_LOCK_TICKS + DESERTER_LUNGE_TICKS + 1) {
        events.extend(simulation.tick(&[PlayerCommand::Move {
            direction: side,
            gait: valefrio_sim::Gait::Run,
        }]));
    }

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerGrabbed { .. }))
    );
    assert_eq!(action(&simulation), Some(CreatureAction::Stumble));
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
}

#[test]
fn a_deserter_who_missed_lunges_again() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Lunge, &[]);
    simulation.player_mut().position = foe_position(&simulation) + GroundVector::new(4.0, 0.0);
    run_until(&mut simulation, CreatureAction::Stumble, &[]);

    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Crouch, &[]);
}

#[test]
fn a_raised_shield_stops_the_grab_and_costs_stamina() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Crouch, &[]);

    let mut events = Vec::new();
    for _ in 0..(DESERTER_CROUCH_TICKS + DESERTER_LUNGE_TICKS) {
        let player = simulation.player().position;
        simulation.player_mut().facing = (foe_position(&simulation) - player).normalized();
        events.extend(simulation.tick(&[PlayerCommand::Guard]));
        if action(&simulation) == Some(CreatureAction::Stumble) {
            break;
        }
    }

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::PlayerBlocked {
            creature_id: FOE,
            weapon: None,
            ..
        }
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerGrabbed { .. }))
    );
    assert!(simulation.player().stamina.fraction() < 1.0);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
    assert_eq!(action(&simulation), Some(CreatureAction::Stumble));
}

#[test]
fn a_desperate_deserter_pants_after_his_lunges() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);

    for _ in 0..DESERTER_STRIKES_PER_BREATH {
        place_player(&mut simulation, NORTH * 2.0);
        run_until(&mut simulation, CreatureAction::Lunge, &[]);
        simulation.player_mut().position = foe_position(&simulation) + GroundVector::new(4.0, 0.0);
        run_until(&mut simulation, CreatureAction::Stumble, &[]);
    }

    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Winded, &[]);
}

#[test]
fn a_swing_started_as_he_crouches_lands_during_the_lunge_and_stops_it() {
    let (mut simulation, _) = desperate_arena();
    calm_down(&mut simulation);
    place_player(&mut simulation, NORTH * 2.0);
    run_until(&mut simulation, CreatureAction::Crouch, &[]);
    let player = simulation.player().position;
    simulation.player_mut().facing = (foe_position(&simulation) - player).normalized();

    let mut events = simulation.tick(&[PlayerCommand::Attack]);
    events.extend(run(&mut simulation, GREAT_SWORD_SWING.strike_tick));

    assert!(events.iter().any(|event| matches!(
        event,
        SimulationEvent::CreatureDied { creature_id, .. } if *creature_id == FOE
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, SimulationEvent::PlayerGrabbed { .. }))
    );
}

#[test]
fn the_player_respawning_brings_the_deserter_back_armed() {
    let (mut simulation, _) = desperate_arena();
    place_player(&mut simulation, NORTH * 1.5);
    for _ in 0..3000 {
        simulation.tick(&[]);
        if !simulation.player_is_alive() {
            break;
        }
    }
    assert!(!simulation.player_is_alive());

    run(&mut simulation, PLAYER_RESPAWN_TICKS);

    let fighter = simulation.fighter(FOE).expect("the deserter is alive");
    assert!(!fighter.desperate);
    assert_eq!(fighter.health, DESERTER_MAX_HEALTH);
    assert_eq!(simulation.player().grabbed_by, None);
}
