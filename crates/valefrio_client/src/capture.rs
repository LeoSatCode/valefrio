use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use valefrio_sim::{ContainerKind, Gait, GroundVector, PlayerCommand};

use crate::audio_mixer::{AudioMixer, SoundCategory, VolumeControl};
use crate::pause_menu::{PauseMenuScreen, PauseMenuState};
use crate::simulation_bridge::{PendingCommands, SimulationSet, SimulationWorld};

const CAPTURE_DIRECTORY_ENV: &str = "VALEFRIO_CAPTURE_DIR";
const START_FRAME: u32 = 60;
const WALK_END_FRAME: u32 = 180;
const MOVED_FRAME: u32 = 150;
const STOPPED_FRAME: u32 = 240;
const ATTACK_FRAME: u32 = 250;
const ATTACK_SHOT_FRAME: u32 = 268;
const CHEST_WALK_START_FRAME: u32 = 390;
const CHEST_INTERACT_FRAME: u32 = 560;
const CHEST_SHAKE_SHOT_FRAME: u32 = 585;
const CHEST_FALL_SHOT_FRAME: u32 = 612;
const CHEST_OPEN_SHOT_FRAME: u32 = 680;
const CHEST_CLOSE_FRAME: u32 = 690;
const PAUSE_MENU_OPEN_FRAME: u32 = 700;
const PAUSE_MENU_SHOT_FRAME: u32 = 712;
const AUDIO_SETTINGS_OPEN_FRAME: u32 = 720;
const AUDIO_SETTINGS_SHOT_FRAME: u32 = 735;
const EXIT_FRAME: u32 = 750;
const CAPTURE_MASTER_LEVEL: f32 = 0.85;
const CAPTURE_MUSIC_LEVEL: f32 = 0.7;
const CAPTURE_EFFECTS_LEVEL: f32 = 0.4;
const CHEST_STOP_DISTANCE: f32 = 1.1;
const SCRIPTED_WALK: GroundVector = GroundVector::new(1.0, 0.25);

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        let Ok(directory) = std::env::var(CAPTURE_DIRECTORY_ENV) else {
            return;
        };
        app.insert_resource(CaptureScript {
            directory: PathBuf::from(directory),
            frame: 0,
            attack_sent: false,
            interact_sent: false,
            close_sent: false,
        })
        .add_systems(Startup, keep_saved_audio_settings_untouched)
        .add_systems(Update, run_capture_script)
        .add_systems(
            FixedUpdate,
            walk_during_capture.in_set(SimulationSet::GatherCommands),
        );
    }
}

#[derive(Resource)]
struct CaptureScript {
    directory: PathBuf,
    frame: u32,
    attack_sent: bool,
    interact_sent: bool,
    close_sent: bool,
}

impl CaptureScript {
    fn is_walking(&self) -> bool {
        (START_FRAME..WALK_END_FRAME).contains(&self.frame)
    }
}

fn keep_saved_audio_settings_untouched(mut mixer: ResMut<AudioMixer>) {
    mixer.forget_settings_file();
}

fn run_capture_script(
    mut commands: Commands,
    mut script: ResMut<CaptureScript>,
    mut pause_menu: ResMut<PauseMenuState>,
    mut mixer: ResMut<AudioMixer>,
    mut exit: MessageWriter<AppExit>,
) {
    script.frame += 1;
    let mut screenshot = |name: &str| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(script.directory.join(name)));
    };
    match script.frame {
        START_FRAME => screenshot("start.png"),
        MOVED_FRAME => screenshot("moved.png"),
        STOPPED_FRAME => screenshot("stopped.png"),
        ATTACK_SHOT_FRAME => screenshot("attack.png"),
        CHEST_SHAKE_SHOT_FRAME => screenshot("chest_shake.png"),
        CHEST_FALL_SHOT_FRAME => screenshot("chest_lock_fall.png"),
        CHEST_OPEN_SHOT_FRAME => screenshot("chest_open.png"),
        PAUSE_MENU_OPEN_FRAME => pause_menu.show(Some(PauseMenuScreen::Main)),
        PAUSE_MENU_SHOT_FRAME => screenshot("pause_menu.png"),
        AUDIO_SETTINGS_OPEN_FRAME => {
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
        }
        AUDIO_SETTINGS_SHOT_FRAME => screenshot("audio_settings.png"),
        EXIT_FRAME => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn walk_during_capture(
    mut script: ResMut<CaptureScript>,
    simulation: Res<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
) {
    if script.is_walking() {
        pending.0.push(PlayerCommand::Move {
            direction: SCRIPTED_WALK,
            gait: Gait::Run,
        });
    }
    if script.frame >= ATTACK_FRAME && !script.attack_sent {
        script.attack_sent = true;
        pending.0.push(PlayerCommand::Attack);
    }
    if (CHEST_WALK_START_FRAME..CHEST_INTERACT_FRAME).contains(&script.frame)
        && let Some(direction) = direction_to_chest(&simulation)
    {
        pending.0.push(PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        });
    }
    if script.frame >= CHEST_INTERACT_FRAME && !script.interact_sent {
        script.interact_sent = true;
        pending.0.push(PlayerCommand::Interact);
    }
    if script.frame >= CHEST_CLOSE_FRAME && !script.close_sent {
        script.close_sent = true;
        pending.0.push(PlayerCommand::CloseContainer);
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
