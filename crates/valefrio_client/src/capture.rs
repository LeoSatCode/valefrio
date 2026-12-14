use std::path::PathBuf;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use valefrio_sim::{
    ContainerKind, Creature, CreatureAction, CreatureKind, DESERTER_SWORD, Gait, GroundVector,
    ItemInstanceId, Loadout, PlayerCommand, SHORT_SWORD_SWING, SimulationEvent,
};

use crate::aim_input::ScriptedAim;
use crate::audio_mixer::{AudioMixer, SoundCategory, VolumeControl};
use crate::pause_menu::{PauseMenuScreen, PauseMenuState};
use crate::session::RestartRequested;
use crate::simulation_bridge::{PendingCommands, SimulationOutput, SimulationSet, SimulationWorld};

const CAPTURE_DIRECTORY_ENV: &str = "VALEFRIO_CAPTURE_DIR";
const CAPTURE_MASTER_LEVEL: f32 = 0.85;
const CAPTURE_MUSIC_LEVEL: f32 = 0.7;
const CAPTURE_EFFECTS_LEVEL: f32 = 0.4;
const CHEST_STOP_DISTANCE: f32 = 1.1;
const ARRIVAL_DISTANCE: f32 = 0.4;
const SCRIPTED_WALK: GroundVector = GroundVector::new(1.0, 0.25);
const STEP_TIMEOUT_FRAMES: u32 = 1800;
const GUARD_CLOSE_IN_DISTANCE: f32 = 1.6;
const GROUND_ITEM_STOP_DISTANCE: f32 = 0.8;

#[derive(Clone, Copy)]
enum Step {
    Wait(u32),
    Shot(&'static str),
    Walk(GroundVector, u32),
    AimedWalk {
        heading: GroundVector,
        aim: GroundVector,
        frames: u32,
    },
    Attack,
    WalkTo(GroundVector),
    WalkToChest,
    WalkToGroundItem(ItemInstanceId),
    Interact,
    WaitForDeserter(CreatureAction),
    WaitForPlayerDeath,
    WaitForRespawn,
    StrikeDeserter,
    KillDeserter,
    Guard(u32),
    GuardUntilBlocked,
    GuardUntilBroken,
    EquipChestContents,
    CloseContainer,
    OpenPauseMenu,
    OpenAudioSettings,
    ClosePauseMenu,
    Restart,
    Exit,
}

const SCRIPT: &[Step] = &[
    Step::Wait(90),
    Step::Shot("start.png"),
    Step::Walk(SCRIPTED_WALK, 90),
    Step::Shot("moved.png"),
    Step::Walk(SCRIPTED_WALK, 30),
    Step::Wait(60),
    Step::Shot("stopped.png"),
    Step::WalkTo(GroundVector::new(22.0, 13.0)),
    Step::WalkTo(GroundVector::new(22.0, 8.0)),
    Step::Wait(20),
    Step::Shot("corridor_2.png"),
    Step::WalkTo(GroundVector::new(22.0, 7.6)),
    Step::Wait(12),
    Step::Shot("crossing_burst.png"),
    Step::Wait(30),
    Step::Shot("crossing_run.png"),
    Step::Wait(60),
    Step::WalkTo(GroundVector::new(22.0, 1.0)),
    Step::Wait(20),
    Step::Shot("room_b.png"),
    Step::WalkTo(GroundVector::new(14.0, 1.0)),
    Step::Wait(20),
    Step::Shot("corridor.png"),
    Step::WalkTo(GroundVector::new(8.6, 1.0)),
    Step::Wait(20),
    Step::Shot("hall.png"),
    Step::WalkTo(GroundVector::new(8.6, 6.5)),
    Step::Wait(40),
    Step::Shot("wall_fade.png"),
    Step::WalkToChest,
    Step::Interact,
    Step::Wait(25),
    Step::Shot("chest_shake.png"),
    Step::Wait(27),
    Step::Shot("chest_lock_fall.png"),
    Step::Wait(68),
    Step::Shot("chest_open.png"),
    Step::EquipChestContents,
    Step::Wait(30),
    Step::Shot("equipped.png"),
    Step::CloseContainer,
    Step::Walk(GroundVector::new(0.0, 1.0), 24),
    Step::Wait(30),
    Step::Shot("equipped_front.png"),
    Step::AimedWalk {
        heading: GroundVector::new(0.0, 1.0),
        aim: GroundVector::new(0.0, -1.0),
        frames: 50,
    },
    Step::Shot("aim_backpedal.png"),
    Step::AimedWalk {
        heading: GroundVector::new(0.0, 1.0),
        aim: GroundVector::new(0.0, -1.0),
        frames: 10,
    },
    Step::Shot("aim_backpedal_2.png"),
    Step::AimedWalk {
        heading: GroundVector::new(-1.0, 0.0),
        aim: GroundVector::new(0.0, 1.0),
        frames: 40,
    },
    Step::Shot("aim_strafe.png"),
    Step::Wait(20),
    Step::Attack,
    Step::Wait(18),
    Step::Shot("attack.png"),
    Step::Wait(110),
    Step::WalkTo(GroundVector::new(-1.0, -3.0)),
    Step::Wait(40),
    Step::Wait(40),
    Step::Shot("deserter_guard.png"),
    Step::WaitForDeserter(CreatureAction::WindUp),
    Step::Wait(35),
    Step::Shot("deserter_windup.png"),
    Step::WaitForDeserter(CreatureAction::Recover),
    Step::Wait(4),
    Step::Shot("wounded.png"),
    Step::Wait(10),
    Step::Shot("hero_hit.png"),
    Step::WaitForDeserter(CreatureAction::Winded),
    Step::Wait(60),
    Step::Shot("deserter_winded.png"),
    Step::WaitForPlayerDeath,
    Step::Wait(40),
    Step::Shot("hero_dying.png"),
    Step::Wait(50),
    Step::Shot("hero_fallen_body.png"),
    Step::Wait(60),
    Step::Shot("fallen.png"),
    Step::WaitForRespawn,
    Step::Wait(30),
    Step::Shot("respawned.png"),
    Step::Guard(45),
    Step::Shot("guard_walk.png"),
    Step::Guard(9),
    Step::Shot("guard_walk_2.png"),
    Step::WalkTo(GroundVector::new(-1.0, -3.0)),
    Step::GuardUntilBlocked,
    Step::Guard(14),
    Step::Shot("shield_block.png"),
    Step::GuardUntilBroken,
    Step::Wait(6),
    Step::Shot("guard_broken.png"),
    Step::WaitForDeserter(CreatureAction::WindUp),
    Step::StrikeDeserter,
    Step::Wait(48),
    Step::Shot("deserter_flinch.png"),
    Step::StrikeDeserter,
    Step::StrikeDeserter,
    Step::WaitForDeserter(CreatureAction::Disarm),
    Step::Wait(20),
    Step::Shot("deserter_scream.png"),
    Step::Wait(40),
    Step::Shot("deserter_disarm.png"),
    Step::WaitForDeserter(CreatureAction::Crouch),
    Step::Wait(24),
    Step::Shot("deserter_crouch.png"),
    Step::WaitForDeserter(CreatureAction::Lunge),
    Step::Wait(10),
    Step::Shot("deserter_lunge.png"),
    Step::WaitForDeserter(CreatureAction::Grab),
    Step::Wait(14),
    Step::Shot("deserter_grab.png"),
    Step::Wait(30),
    Step::Shot("deserter_bite.png"),
    Step::WaitForDeserter(CreatureAction::Shoved),
    Step::Wait(5),
    Step::Shot("hero_shove.png"),
    Step::Wait(17),
    Step::Shot("deserter_shoved.png"),
    Step::Wait(40),
    Step::KillDeserter,
    Step::Wait(90),
    Step::Shot("deserter_dead.png"),
    Step::WalkToGroundItem(DESERTER_SWORD.id),
    Step::Wait(20),
    Step::Shot("deserter_loot.png"),
    Step::Interact,
    Step::Wait(30),
    Step::Shot("deserter_loot_taken.png"),
    Step::OpenPauseMenu,
    Step::Wait(12),
    Step::Shot("pause_menu.png"),
    Step::Wait(8),
    Step::OpenAudioSettings,
    Step::Wait(15),
    Step::Shot("audio_settings.png"),
    Step::Wait(10),
    Step::ClosePauseMenu,
    Step::Wait(20),
    Step::Restart,
    Step::Wait(90),
    Step::Shot("restarted.png"),
    Step::Wait(20),
    Step::Exit,
];

pub struct CapturePlugin;

pub fn is_capturing() -> bool {
    std::env::var_os(CAPTURE_DIRECTORY_ENV).is_some()
}

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let Ok(directory) = std::env::var(CAPTURE_DIRECTORY_ENV) else {
            return;
        };
        app.insert_resource(ScriptedAim)
            .insert_resource(CaptureScript {
                directory: PathBuf::from(directory),
                step: 0,
                frames_in_step: 0,
                command_sent: false,
            })
            .add_systems(Startup, keep_saved_audio_settings_untouched)
            .add_systems(Update, run_capture_script)
            .add_systems(
                FixedUpdate,
                send_capture_commands.in_set(SimulationSet::GatherCommands),
            );
    }
}

#[derive(Resource)]
struct CaptureScript {
    directory: PathBuf,
    step: usize,
    frames_in_step: u32,
    command_sent: bool,
}

impl CaptureScript {
    fn current(&self) -> Option<Step> {
        SCRIPT.get(self.step).copied()
    }

    fn advance(&mut self) {
        self.step += 1;
        self.frames_in_step = 0;
        self.command_sent = false;
    }
}

#[derive(SystemParam)]
struct SessionRequests<'w> {
    exit: MessageWriter<'w, AppExit>,
    restart: MessageWriter<'w, RestartRequested>,
}

fn keep_saved_audio_settings_untouched(mut mixer: ResMut<AudioMixer>) {
    mixer.forget_settings_file();
}

fn run_capture_script(
    mut commands: Commands,
    mut script: ResMut<CaptureScript>,
    simulation: Res<SimulationWorld>,
    mut pause_menu: ResMut<PauseMenuState>,
    mut mixer: ResMut<AudioMixer>,
    mut outputs: MessageReader<SimulationOutput>,
    mut requests: SessionRequests,
) {
    let mut blocked = false;
    for SimulationOutput(event) in outputs.read() {
        blocked |= matches!(event, SimulationEvent::PlayerBlocked { .. });
    }
    let Some(step) = script.current() else {
        return;
    };
    script.frames_in_step += 1;
    if script.frames_in_step > STEP_TIMEOUT_FRAMES {
        error!("capture step {} never finished", script.step);
        requests.exit.write(AppExit::error());
        return;
    }
    let finished = match step {
        Step::Wait(frames)
        | Step::Walk(_, frames)
        | Step::AimedWalk { frames, .. }
        | Step::Guard(frames) => script.frames_in_step >= frames,
        Step::GuardUntilBlocked => blocked,
        Step::GuardUntilBroken => simulation.0.player().stagger_ticks_left > 0,
        Step::Shot(name) => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(script.directory.join(name)));
            true
        }
        Step::WalkTo(target) => {
            simulation.0.player().position.distance_to(target) <= ARRIVAL_DISTANCE
        }
        Step::WalkToChest => direction_to_chest(&simulation).is_none(),
        Step::WalkToGroundItem(id) => direction_to_ground_item(&simulation, id).is_none(),
        Step::WaitForDeserter(action) => hall_deserter(&simulation).is_some_and(|deserter| {
            simulation
                .0
                .fighter(deserter.id)
                .is_some_and(|fighter| fighter.action == action)
        }),
        Step::WaitForPlayerDeath => !simulation.0.player_is_alive(),
        Step::WaitForRespawn => simulation.0.player_is_alive(),
        Step::StrikeDeserter => script.command_sent || hall_deserter(&simulation).is_none(),
        Step::KillDeserter => hall_deserter(&simulation).is_none(),
        Step::Attack | Step::Interact | Step::CloseContainer | Step::EquipChestContents => {
            script.command_sent
        }
        Step::OpenPauseMenu => {
            pause_menu.show(Some(PauseMenuScreen::Main));
            true
        }
        Step::OpenAudioSettings => {
            mixer.set_level(
                VolumeControl::Category(SoundCategory::Music),
                CAPTURE_MUSIC_LEVEL,
            );
            mixer.set_level(
                VolumeControl::Category(SoundCategory::Effects),
                CAPTURE_EFFECTS_LEVEL,
            );
            mixer.set_level(VolumeControl::Master, CAPTURE_MASTER_LEVEL);
            pause_menu.show(Some(PauseMenuScreen::AudioSettings));
            true
        }
        Step::ClosePauseMenu => {
            pause_menu.show(None);
            true
        }
        Step::Restart => {
            requests.restart.write(RestartRequested::FromBeginning);
            true
        }
        Step::Exit => {
            requests.exit.write(AppExit::Success);
            true
        }
    };
    if finished {
        script.advance();
    }
}

fn send_capture_commands(
    mut script: ResMut<CaptureScript>,
    simulation: Res<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
) {
    let Some(step) = script.current() else {
        return;
    };
    let direction = match step {
        Step::Walk(direction, _) => Some(direction),
        Step::WalkTo(target) => Some((target - simulation.0.player().position).normalized()),
        Step::WalkToChest => direction_to_chest(&simulation),
        Step::WalkToGroundItem(id) => direction_to_ground_item(&simulation, id),
        _ => None,
    };
    if let Some(direction) = direction {
        pending.0.push(PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        });
    }
    if let Step::AimedWalk { heading, aim, .. } = step {
        pending.0.push(PlayerCommand::Move {
            direction: heading,
            gait: Gait::Walk,
        });
        pending.0.push(PlayerCommand::Aim { direction: aim });
    }
    let once = match step {
        Step::Attack => Some(PlayerCommand::Attack),
        Step::Interact => Some(PlayerCommand::Interact),
        Step::CloseContainer => Some(PlayerCommand::CloseContainer),
        _ => None,
    };
    if let Some(command) = once
        && !script.command_sent
    {
        pending.0.push(command);
        script.command_sent = true;
    }
    let strikes_now = match step {
        Step::StrikeDeserter => !script.command_sent,
        Step::KillDeserter => simulation.0.player().grabbed_by.is_none(),
        _ => false,
    };
    if strikes_now
        && simulation.0.player_is_alive()
        && simulation.0.player().attack_ticks_left == 0
        && let Some(deserter) = hall_deserter(&simulation)
    {
        let offset = deserter.position - simulation.0.player().position;
        pending.0.push(PlayerCommand::Move {
            direction: offset.normalized(),
            gait: Gait::Walk,
        });
        let in_reach = offset.length() <= SHORT_SWORD_SWING.reach + deserter.kind.body_radius();
        if in_reach || matches!(step, Step::StrikeDeserter) {
            pending.0.push(PlayerCommand::Attack);
            script.command_sent = true;
        }
    }
    if matches!(
        step,
        Step::Guard(_) | Step::GuardUntilBlocked | Step::GuardUntilBroken
    ) {
        pending.0.extend(guard_facing_deserter(&simulation));
    }
    if matches!(step, Step::EquipChestContents) && !script.command_sent {
        let equips = equip_chest_contents(&simulation);
        script.command_sent = !equips.is_empty();
        pending.0.extend(equips);
    }
}

fn equip_chest_contents(simulation: &SimulationWorld) -> Vec<PlayerCommand> {
    let Some(chest) = simulation.0.open_container() else {
        return Vec::new();
    };
    chest
        .inventory
        .items()
        .iter()
        .filter(|item| Loadout::starter_kit().contains(item))
        .map(|item| PlayerCommand::EquipFromContainer {
            container_id: chest.id,
            item_id: item.id,
        })
        .collect()
}

fn guard_facing_deserter(simulation: &SimulationWorld) -> Vec<PlayerCommand> {
    let mut commands = vec![PlayerCommand::Guard];
    let player = simulation.0.player().position;
    if let Some(deserter) = hall_deserter(simulation)
        && deserter.position.distance_to(player) > GUARD_CLOSE_IN_DISTANCE
    {
        commands.push(PlayerCommand::Move {
            direction: (deserter.position - player).normalized(),
            gait: Gait::Walk,
        });
    }
    commands
}

fn hall_deserter(simulation: &SimulationWorld) -> Option<Creature> {
    simulation
        .0
        .creatures()
        .iter()
        .copied()
        .find(|creature| creature.kind == CreatureKind::Deserter)
}

fn direction_to_ground_item(
    simulation: &SimulationWorld,
    id: ItemInstanceId,
) -> Option<GroundVector> {
    let item = simulation
        .0
        .ground_items()
        .iter()
        .find(|ground_item| ground_item.item.id == id)?;
    let offset = item.position - simulation.0.player().position;
    (offset.length() > GROUND_ITEM_STOP_DISTANCE).then(|| offset.normalized())
}

fn direction_to_chest(simulation: &SimulationWorld) -> Option<GroundVector> {
    let player = simulation.0.player().position;
    let chest = simulation
        .0
        .containers()
        .iter()
        .find(|container| container.kind == ContainerKind::Chest)?;
    let offset = chest.position - player;
    (offset.length() > CHEST_STOP_DISTANCE).then(|| offset.normalized())
}
