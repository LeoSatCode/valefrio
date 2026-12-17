mod aim_input;
mod ambience;
mod anvil_sparks;
mod arena;
mod audio_mixer;
mod capture;
mod cart_ruts;
mod cauldron_brew;
mod combat_feedback;
mod containers;
mod creature_sight;
mod creature_sounds;
mod creatures;
mod deserter_sounds;
mod dropped_weapons;
mod dungeon_art;
mod equipment_icons;
mod equipment_sounds;
mod fallen_sword;
mod fire;
mod follow_camera;
mod footprints;
mod ground_items;
mod hero;
mod hero_sounds;
mod hero_voice;
mod inventory_ui;
mod item_fall;
mod occlusion_fade;
mod pause_menu;
mod player_input;
mod post_processing;
mod refuge_art;
mod refuge_ground;
mod refuge_mist;
mod refuge_tufts;
mod session;
mod simulation_bridge;
mod stamina_bar;
mod steam;
mod streaks;
mod surface_relief;
mod terrain;
mod torch_flicker;
mod ui_theme;
mod villagers;
mod weapon_hit_sounds;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use aim_input::AimInputPlugin;
use ambience::AmbiencePlugin;
use anvil_sparks::AnvilSparksPlugin;
use arena::ArenaPlugin;
use audio_mixer::AudioMixerPlugin;
use capture::CapturePlugin;
use cauldron_brew::CauldronBrewPlugin;
use combat_feedback::CombatFeedbackPlugin;
use containers::ContainersPlugin;
use creature_sight::CreatureSightPlugin;
use creature_sounds::CreatureSoundsPlugin;
use creatures::CreaturesPlugin;
use deserter_sounds::DeserterSoundsPlugin;
use dropped_weapons::DroppedWeaponsPlugin;
use dungeon_art::DungeonArtPlugin;
use equipment_sounds::EquipmentSoundsPlugin;
use fallen_sword::FallenSwordPlugin;
use fire::FirePlugin;
use follow_camera::FollowCameraPlugin;
use footprints::FootprintsPlugin;
use ground_items::GroundItemsPlugin;
use hero::HeroPlugin;
use hero_sounds::HeroSoundsPlugin;
use hero_voice::HeroVoicePlugin;
use inventory_ui::InventoryUiPlugin;
use item_fall::ItemFallPlugin;
use occlusion_fade::OcclusionFadePlugin;
use pause_menu::PauseMenuPlugin;
use player_input::PlayerInputPlugin;
use post_processing::PostProcessingPlugin;
use refuge_art::RefugeArtPlugin;
use refuge_ground::RefugeGroundPlugin;
use refuge_mist::RefugeMistPlugin;
use refuge_tufts::RefugeTuftsPlugin;
use session::SessionPlugin;
use simulation_bridge::SimulationBridgePlugin;
use stamina_bar::StaminaBarPlugin;
use steam::SteamPlugin;
use streaks::StreaksPlugin;
use surface_relief::SurfaceReliefPlugin;
use terrain::TerrainPlugin;
use torch_flicker::TorchFlickerPlugin;
use villagers::VillagersPlugin;
use weapon_hit_sounds::WeaponHitSoundsPlugin;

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
            (PlayerInputPlugin, AimInputPlugin),
            (
                ArenaPlugin,
                DungeonArtPlugin,
                (
                    TerrainPlugin,
                    RefugeGroundPlugin,
                    FootprintsPlugin,
                    RefugeTuftsPlugin,
                ),
                SurfaceReliefPlugin,
                RefugeArtPlugin,
                RefugeMistPlugin,
                VillagersPlugin,
                AnvilSparksPlugin,
                StreaksPlugin,
                FirePlugin,
                CauldronBrewPlugin,
                SteamPlugin,
                TorchFlickerPlugin,
            ),
            HeroPlugin,
            (HeroSoundsPlugin, HeroVoicePlugin),
            ContainersPlugin,
            (CreaturesPlugin, DroppedWeaponsPlugin, CreatureSightPlugin),
            CreatureSoundsPlugin,
            (
                (GroundItemsPlugin, ItemFallPlugin, FallenSwordPlugin),
                StaminaBarPlugin,
                AmbiencePlugin,
                CombatFeedbackPlugin,
                DeserterSoundsPlugin,
                WeaponHitSoundsPlugin,
                EquipmentSoundsPlugin,
                SessionPlugin,
            ),
            (FollowCameraPlugin, PostProcessingPlugin),
            OcclusionFadePlugin,
            InventoryUiPlugin,
            AudioMixerPlugin,
            PauseMenuPlugin,
            CapturePlugin,
        ))
        .run()
}
