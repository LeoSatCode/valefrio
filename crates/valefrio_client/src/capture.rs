use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use valefrio_sim::{GroundVector, PlayerCommand};

use crate::simulation_bridge::{PendingCommands, SimulationSet};

const CAPTURE_DIRECTORY_ENV: &str = "VALEFRIO_CAPTURE_DIR";
const START_FRAME: u32 = 60;
const WALK_END_FRAME: u32 = 180;
const MOVED_FRAME: u32 = 150;
const STOPPED_FRAME: u32 = 240;
const EXIT_FRAME: u32 = 280;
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
        })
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
}

impl CaptureScript {
    fn is_walking(&self) -> bool {
        (START_FRAME..WALK_END_FRAME).contains(&self.frame)
    }
}

fn run_capture_script(
    mut commands: Commands,
    mut script: ResMut<CaptureScript>,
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
        EXIT_FRAME => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn walk_during_capture(script: Res<CaptureScript>, mut pending: ResMut<PendingCommands>) {
    if script.is_walking() {
        pending.0.push(PlayerCommand::Move {
            direction: SCRIPTED_WALK,
        });
    }
}
