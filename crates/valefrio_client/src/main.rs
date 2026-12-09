mod arena;
mod capture;
mod containers;
mod equipment_icons;
mod follow_camera;
mod ground_items;
mod hero;
mod inventory_ui;
mod player_input;
mod simulation_bridge;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use arena::ArenaPlugin;
use capture::CapturePlugin;
use containers::ContainersPlugin;
use follow_camera::FollowCameraPlugin;
use ground_items::GroundItemsPlugin;
use hero::HeroPlugin;
use inventory_ui::InventoryUiPlugin;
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
            ContainersPlugin,
            GroundItemsPlugin,
            FollowCameraPlugin,
            InventoryUiPlugin,
            CapturePlugin,
        ))
        .run()
}
