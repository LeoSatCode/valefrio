use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use valefrio_sim::{ContainerKind, Gait, GroundVector, PlayerCommand};

use crate::audio_mixer::{AudioMixer, SoundCategory, VolumeControl};
use crate::pause_menu::{PauseMenuScreen, PauseMenuState};
use crate::simulation_bridge::{PendingCommands, SimulationSet, SimulationWorld};

const CAPTURE_DIRECTORY_ENV: &str = "VALEFRIO_CAPTURE_DIR";
const CAPTURE_MASTER_LEVEL: f32 = 0.85;
const CAPTURE_MUSIC_LEVEL: f32 = 0.7;
const CAPTURE_EFFECTS_LEVEL: f32 = 0.4;
const CHEST_STOP_DISTANCE: f32 = 1.1;
const ARRIVAL_DISTANCE: f32 = 0.4;
const SCRIPTED_WALK: GroundVector = GroundVector::new(1.0, 0.25);

#[derive(Clone, Copy)]
enum Step {
    Wait(u32),
    Shot(&'static str),
    Walk(GroundVector, u32),
    Attack,
    WalkTo(GroundVector),
    WalkToChest,
    Interact,
    CloseContainer,
    OpenPauseMenu,
    OpenAudioSettings,
    ClosePauseMenu,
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
    Step::Attack,
    Step::Wait(18),
    Step::Shot("attack.png"),
    Step::Wait(110),
    Step::WalkTo(GroundVector::new(22.0, 13.0)),
    Step::WalkTo(GroundVector::new(22.0, 8.0)),
    Step::Wait(20),
    Step::Shot("corridor_2.png"),
    Step::WalkTo(GroundVector::new(22.0, 1.0)),
    Step::Wait(20),
    Step::Shot("room_b.png"),
    Step::WalkTo(GroundVector::new(14.0, 1.0)),
    Step::Wait(20),
    Step::Shot("corridor.png"),
    Step::WalkTo(GroundVector::new(6.0, 1.0)),
    Step::Wait(20),
    Step::Shot("hall.png"),
    Step::WalkTo(GroundVector::new(7.0, 6.5)),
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
    Step::Wait(10),
    Step::CloseContainer,
    Step::Wait(10),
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
    Step::Exit,
];

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let Ok(directory) = std::env::var(CAPTURE_DIRECTORY_ENV) else {
            return;
        };
        app.insert_resource(CaptureScript {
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

fn keep_saved_audio_settings_untouched(mut mixer: ResMut<AudioMixer>) {
    mixer.forget_settings_file();
}

fn run_capture_script(
    mut commands: Commands,
    mut script: ResMut<CaptureScript>,
    simulation: Res<SimulationWorld>,
    mut pause_menu: ResMut<PauseMenuState>,
    mut mixer: ResMut<AudioMixer>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(step) = script.current() else {
        return;
    };
    script.frames_in_step += 1;
    let finished = match step {
        Step::Wait(frames) | Step::Walk(_, frames) => script.frames_in_step >= frames,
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
        Step::Attack | Step::Interact | Step::CloseContainer => script.command_sent,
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
        Step::Exit => {
            exit.write(AppExit::Success);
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
        _ => None,
    };
    if let Some(direction) = direction {
        pending.0.push(PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        });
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
