use std::f32::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::audio::SpatialScale;
use bevy::prelude::*;

use crate::arena::PlayerAvatar;
use crate::audio_mixer::{AudioMixer, SoundCategory};

const DUNGEON_AIR_LOOP: &str = "audio/ambience/dungeon_air_loop.ogg";
const TORCH_LOOP: &str = "audio/ambience/torch_loop.ogg";
const DRIP_SOUNDS: [&str; 6] = [
    "audio/ambience/drip_0.ogg",
    "audio/ambience/drip_1.ogg",
    "audio/ambience/drip_2.ogg",
    "audio/ambience/drip_3.ogg",
    "audio/ambience/drip_4.ogg",
    "audio/ambience/drip_5.ogg",
];
const PEBBLE_SOUNDS: [&str; 3] = [
    "audio/ambience/pebbles_0.ogg",
    "audio/ambience/pebbles_1.ogg",
    "audio/ambience/pebbles_2.ogg",
];
const DUNGEON_AIR_VOLUME: f32 = 0.38;
const TORCH_VOLUME: f32 = 0.09;
const DRIP_VOLUME: f32 = 0.33;
const PEBBLE_VOLUME: f32 = 0.38;
const PEBBLE_CHANCE: f32 = 0.3;
const FIRST_DETAIL_SECONDS: f32 = 5.0;
const DETAIL_GAP_SECONDS: (f32, f32) = (8.0, 25.0);
const DETAIL_DISTANCE: (f32, f32) = (4.0, 10.0);
const DETAIL_HEIGHT: (f32, f32) = (0.5, 2.5);
const DETAIL_PLAYBACK_SPEED: (f32, f32) = (0.9, 1.1);
const HEARING_SCALE: f32 = 0.25;

pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DetailClock::new())
            .add_systems(Startup, (load_detail_sounds, start_ambient_loops))
            .add_systems(Update, play_ambient_details);
    }
}

#[derive(Resource)]
struct DetailSounds {
    drips: Vec<Handle<AudioSource>>,
    pebbles: Vec<Handle<AudioSource>>,
}

#[derive(Resource)]
struct DetailClock {
    seconds_left: f32,
    random_state: u64,
}

impl DetailClock {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |elapsed| elapsed.as_nanos() as u64);
        Self {
            seconds_left: FIRST_DETAIL_SECONDS,
            random_state: seed | 1,
        }
    }

    fn unit(&mut self) -> f32 {
        self.random_state ^= self.random_state << 13;
        self.random_state ^= self.random_state >> 7;
        self.random_state ^= self.random_state << 17;
        (self.random_state >> 40) as f32 / (1u64 << 24) as f32
    }

    fn between(&mut self, (low, high): (f32, f32)) -> f32 {
        low + (high - low) * self.unit()
    }

    fn pick<'a>(&mut self, sounds: &'a [Handle<AudioSource>]) -> &'a Handle<AudioSource> {
        let index = (self.unit() * sounds.len() as f32) as usize;
        &sounds[index.min(sounds.len() - 1)]
    }
}

fn load_detail_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let load = |paths: &[&'static str]| -> Vec<Handle<AudioSource>> {
        paths.iter().map(|path| asset_server.load(*path)).collect()
    };
    commands.insert_resource(DetailSounds {
        drips: load(&DRIP_SOUNDS),
        pebbles: load(&PEBBLE_SOUNDS),
    });
}

fn start_ambient_loops(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mixer: Res<AudioMixer>,
) {
    for (name, path, volume) in [
        ("DungeonAir", DUNGEON_AIR_LOOP, DUNGEON_AIR_VOLUME),
        ("TorchCrackle", TORCH_LOOP, TORCH_VOLUME),
    ] {
        commands.spawn((
            Name::new(name),
            mixer.mixed_sound(
                asset_server.load(path),
                SoundCategory::Ambience,
                volume,
                PlaybackSettings::LOOP,
            ),
        ));
    }
}

fn play_ambient_details(
    time: Res<Time>,
    mut clock: ResMut<DetailClock>,
    mut commands: Commands,
    mixer: Res<AudioMixer>,
    sounds: Res<DetailSounds>,
    players: Query<&Transform, With<PlayerAvatar>>,
) {
    clock.seconds_left -= time.delta_secs();
    if clock.seconds_left > 0.0 {
        return;
    }
    clock.seconds_left = clock.between(DETAIL_GAP_SECONDS);
    let Ok(player) = players.single() else {
        return;
    };
    let (sound, volume) = if clock.unit() < PEBBLE_CHANCE {
        (clock.pick(&sounds.pebbles).clone(), PEBBLE_VOLUME)
    } else {
        (clock.pick(&sounds.drips).clone(), DRIP_VOLUME)
    };
    let angle = clock.unit() * TAU;
    let distance = clock.between(DETAIL_DISTANCE);
    let point = player.translation
        + Vec3::new(
            angle.cos() * distance,
            clock.between(DETAIL_HEIGHT),
            angle.sin() * distance,
        );
    let settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
        .with_speed(clock.between(DETAIL_PLAYBACK_SPEED));
    commands.spawn((
        Name::new("AmbientDetail"),
        mixer.mixed_sound(sound, SoundCategory::Ambience, volume, settings),
        Transform::from_translation(point),
    ));
}
