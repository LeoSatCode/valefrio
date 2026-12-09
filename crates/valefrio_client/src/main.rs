mod arena;
mod capture;
mod follow_camera;
mod hero;
mod player_input;
mod simulation_bridge;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use arena::ArenaPlugin;
use capture::CapturePlugin;
use follow_camera::FollowCameraPlugin;
use hero::HeroPlugin;
use player_input::PlayerInputPlugin;
use simulation_bridge::SimulationBridgePlugin;

fn main() -> AppExit {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Valefrio".into(),
                resolution: WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            SimulationBridgePlugin,
            PlayerInputPlugin,
            ArenaPlugin,
            HeroPlugin,
            FollowCameraPlugin,
            CapturePlugin,
        ))
        .run()
}
