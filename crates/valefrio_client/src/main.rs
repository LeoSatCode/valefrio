mod ambience;
mod arena;
mod audio_mixer;
mod capture;
mod combat_feedback;
mod containers;
mod creature_sounds;
mod creatures;
mod deserter_sounds;
mod dropped_weapons;
mod dungeon_art;
mod equipment_icons;
mod follow_camera;
mod ground_items;
mod hero;
mod hero_sounds;
mod inventory_ui;
mod occlusion_fade;
mod pause_menu;
mod player_input;
mod simulation_bridge;
mod stamina_bar;
mod ui_theme;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use ambience::AmbiencePlugin;
use arena::ArenaPlugin;
use audio_mixer::AudioMixerPlugin;
use capture::CapturePlugin;
use combat_feedback::CombatFeedbackPlugin;
use containers::ContainersPlugin;
use creature_sounds::CreatureSoundsPlugin;
use creatures::CreaturesPlugin;
use deserter_sounds::DeserterSoundsPlugin;
use dropped_weapons::DroppedWeaponsPlugin;
use dungeon_art::DungeonArtPlugin;
use follow_camera::FollowCameraPlugin;
use ground_items::GroundItemsPlugin;
use hero::HeroPlugin;
use hero_sounds::HeroSoundsPlugin;
use inventory_ui::InventoryUiPlugin;
use occlusion_fade::OcclusionFadePlugin;
use pause_menu::PauseMenuPlugin;
use player_input::PlayerInputPlugin;
use simulation_bridge::SimulationBridgePlugin;
use stamina_bar::StaminaBarPlugin;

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
            (ArenaPlugin, DungeonArtPlugin),
            HeroPlugin,
            HeroSoundsPlugin,
            ContainersPlugin,
            (CreaturesPlugin, DroppedWeaponsPlugin),
            CreatureSoundsPlugin,
            (
                GroundItemsPlugin,
                StaminaBarPlugin,
                AmbiencePlugin,
                CombatFeedbackPlugin,
                DeserterSoundsPlugin,
            ),
            FollowCameraPlugin,
            OcclusionFadePlugin,
            InventoryUiPlugin,
            AudioMixerPlugin,
            PauseMenuPlugin,
            CapturePlugin,
        ))
        .run()
}
