mod common;

use valefrio_sim::{
    EXHAUSTION_RECOVERY_PERCENT, Gait, GroundVector, PlayerCommand, SPRINT_DURATION_TICKS,
    STAMINA_RECOVERY_DELAY_TICKS, STAMINA_REFILL_TICKS, Simulation, SimulationEvent,
    TriggerCondition, TriggerId,
};

const CROSSING_TRIGGER: TriggerId = TriggerId(1);

fn run_command() -> PlayerCommand {
    PlayerCommand::Move {
        direction: GroundVector::new(1.0, 0.0),
        gait: Gait::Run,
    }
}

fn walk_command() -> PlayerCommand {
    PlayerCommand::Move {
        direction: GroundVector::new(1.0, 0.0),
        gait: Gait::Walk,
    }
}

fn repeat(simulation: &mut Simulation, commands: &[PlayerCommand], ticks: u32) {
    for _ in 0..ticks {
        simulation.tick(commands);
    }
}

fn gait_of(events: &[SimulationEvent]) -> Option<Gait> {
    events.iter().find_map(|event| match event {
        SimulationEvent::PlayerMoved { gait, .. } => Some(*gait),
        _ => None,
    })
}

fn exhausted_in_main_hall() -> Simulation {
    let mut simulation = common::in_main_hall();
    repeat(&mut simulation, &[run_command()], SPRINT_DURATION_TICKS);
    simulation
}

fn crossing_center(simulation: &Simulation) -> GroundVector {
    let trigger = simulation
        .triggers()
        .iter()
        .find(|trigger| trigger.id == CROSSING_TRIGGER)
        .expect("the test level should have the lurker crossing");
    match trigger.condition {
        TriggerCondition::PlayerEnters { min, max } => (min + max) * 0.5,
        TriggerCondition::ContainerOpening { .. } => panic!("the crossing waits for the player"),
    }
}

#[test]
fn the_player_cannot_run_before_seeing_the_lurker() {
    let mut simulation = Simulation::new();

    let events = simulation.tick(&[run_command()]);

    assert_eq!(gait_of(&events), Some(Gait::Walk));
    assert!(simulation.player().stamina.is_full());
}

#[test]
fn the_lurker_crossing_unlocks_running_for_good() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = crossing_center(&simulation);

    let unlocked = simulation.tick(&[]);
    assert!(unlocked.contains(&SimulationEvent::RunningUnlocked));
    assert!(unlocked.contains(&SimulationEvent::TriggerFired {
        trigger_id: CROSSING_TRIGGER
    }));

    simulation.player_mut().position = simulation.layout().player_start();
    let events = simulation.tick(&[run_command()]);
    assert_eq!(gait_of(&events), Some(Gait::Run));
}

#[test]
fn a_full_stamina_lasts_four_seconds_of_running() {
    let mut simulation = common::in_main_hall();

    for _ in 0..SPRINT_DURATION_TICKS {
        let events = simulation.tick(&[run_command()]);
        assert_eq!(gait_of(&events), Some(Gait::Run));
    }

    assert!(simulation.player().stamina.is_exhausted());
    let events = simulation.tick(&[run_command()]);
    assert_eq!(gait_of(&events), Some(Gait::Walk));
}

#[test]
fn walking_does_not_spend_stamina() {
    let mut simulation = common::in_main_hall();

    repeat(
        &mut simulation,
        &[walk_command()],
        SPRINT_DURATION_TICKS * 2,
    );

    assert!(simulation.player().stamina.is_full());
}

#[test]
fn stamina_waits_a_second_before_recovering() {
    let mut simulation = common::in_main_hall();
    repeat(&mut simulation, &[run_command()], 60);
    let spent = simulation.player().stamina.fraction();

    repeat(&mut simulation, &[], STAMINA_RECOVERY_DELAY_TICKS);
    assert_eq!(simulation.player().stamina.fraction(), spent);

    simulation.tick(&[]);
    assert!(simulation.player().stamina.fraction() > spent);
}

#[test]
fn stamina_recovers_while_walking() {
    let mut simulation = common::in_main_hall();
    repeat(&mut simulation, &[run_command()], 60);
    let spent = simulation.player().stamina.fraction();

    repeat(
        &mut simulation,
        &[walk_command()],
        STAMINA_RECOVERY_DELAY_TICKS + 60,
    );

    assert!(simulation.player().stamina.fraction() > spent);
}

#[test]
fn empty_stamina_refills_in_five_seconds_after_the_pause() {
    let mut simulation = exhausted_in_main_hall();

    repeat(
        &mut simulation,
        &[],
        STAMINA_RECOVERY_DELAY_TICKS + STAMINA_REFILL_TICKS - 1,
    );
    assert!(!simulation.player().stamina.is_full());

    simulation.tick(&[]);
    assert!(simulation.player().stamina.is_full());
}

#[test]
fn an_exhausted_player_cannot_run_until_forty_percent() {
    let mut simulation = exhausted_in_main_hall();
    let recovery_ticks = STAMINA_REFILL_TICKS * EXHAUSTION_RECOVERY_PERCENT / 100;

    repeat(
        &mut simulation,
        &[],
        STAMINA_RECOVERY_DELAY_TICKS + recovery_ticks - 1,
    );
    assert!(simulation.player().stamina.is_exhausted());
    assert!(!simulation.player().stamina.allows_running());

    simulation.tick(&[]);
    assert!(!simulation.player().stamina.is_exhausted());
    let events = simulation.tick(&[run_command()]);
    assert_eq!(gait_of(&events), Some(Gait::Run));
}

#[test]
fn tapping_run_keeps_postponing_the_recovery() {
    let mut simulation = common::in_main_hall();

    for _ in 0..10 {
        repeat(&mut simulation, &[run_command()], 10);
        repeat(&mut simulation, &[], STAMINA_RECOVERY_DELAY_TICKS - 1);
    }

    let running_ticks = 10 * 10;
    let expected = 1.0 - running_ticks as f32 / SPRINT_DURATION_TICKS as f32;
    assert!((simulation.player().stamina.fraction() - expected).abs() < 1e-6);
}

#[test]
fn stamina_changes_are_reported_and_a_full_rest_is_silent() {
    let mut simulation = common::in_main_hall();

    let resting = simulation.tick(&[]);
    assert!(
        !resting
            .iter()
            .any(|event| matches!(event, SimulationEvent::StaminaChanged { .. }))
    );

    let running = simulation.tick(&[run_command()]);
    assert!(running.iter().any(|event| matches!(
        event,
        SimulationEvent::StaminaChanged {
            stamina,
            exhausted: false
        } if *stamina < 1.0
    )));
}

#[test]
fn running_out_reports_exhaustion() {
    let mut simulation = common::in_main_hall();
    repeat(&mut simulation, &[run_command()], SPRINT_DURATION_TICKS - 1);

    let events = simulation.tick(&[run_command()]);

    assert!(events.contains(&SimulationEvent::StaminaChanged {
        stamina: 0.0,
        exhausted: true
    }));
}
