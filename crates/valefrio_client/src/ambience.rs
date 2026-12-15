use std::f32::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::PropKind;

use crate::arena::PlayerAvatar;
use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::refuge_art::is_outdoor;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const DUNGEON_AIR_LOOP: &str = "audio/ambience/dungeon_air_loop.ogg";
const TORCH_LOOP: &str = "audio/ambience/torch_loop.ogg";
const REFUGE_WIND_LOOP: &str = "audio/ambience/refuge_wind_loop.ogg";
const BONFIRE_LOOP: &str = "audio/ambience/bonfire_loop.ogg";
const FORGE_HEARTH_LOOP: &str = "audio/ambience/forge_hearth_loop.ogg";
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
const CROW_SOUNDS: [&str; 2] = ["audio/ambience/crow_0.ogg", "audio/ambience/crow_1.ogg"];
const WOOD_CREAK_SOUNDS: [&str; 2] = [
    "audio/ambience/wood_creak_0.ogg",
    "audio/ambience/wood_creak_1.ogg",
];
const WIND_GUST_SOUNDS: [&str; 2] = [
    "audio/ambience/wind_gust_0.ogg",
    "audio/ambience/wind_gust_1.ogg",
];
const CANVAS_FLAP_SOUNDS: [&str; 2] = [
    "audio/ambience/canvas_flap_0.ogg",
    "audio/ambience/canvas_flap_1.ogg",
];
const EMBER_POP_SOUNDS: [&str; 2] = [
    "audio/ambience/ember_pop_0.ogg",
    "audio/ambience/ember_pop_1.ogg",
];
const BELLOWS_PUFF_SOUNDS: [&str; 2] = [
    "audio/ambience/bellows_puff_0.ogg",
    "audio/ambience/bellows_puff_1.ogg",
];
const ALEMBIC_BUBBLE_SOUNDS: [&str; 2] = [
    "audio/ambience/alembic_bubble_0.ogg",
    "audio/ambience/alembic_bubble_1.ogg",
];
const GLASS_CLINK_SOUNDS: [&str; 4] = [
    "audio/ambience/glass_clink_0.ogg",
    "audio/ambience/glass_clink_1.ogg",
    "audio/ambience/glass_clink_2.ogg",
    "audio/ambience/glass_clink_3.ogg",
];
const PARCHMENT_RUSTLE_SOUNDS: [&str; 2] = [
    "audio/ambience/parchment_rustle_0.ogg",
    "audio/ambience/parchment_rustle_1.ogg",
];
const PARCHMENT_SHUFFLE_SOUNDS: [&str; 2] = [
    "audio/ambience/parchment_shuffle_0.ogg",
    "audio/ambience/parchment_shuffle_1.ogg",
];
const INFIRMARY_COUGH_SOUNDS: [&str; 3] = [
    "audio/ambience/infirmary_cough_0.ogg",
    "audio/ambience/infirmary_cough_1.ogg",
    "audio/ambience/infirmary_cough_2.ogg",
];
const DUNGEON_AIR_VOLUME: f32 = 0.38;
const TORCH_VOLUME: f32 = 0.09;
const REFUGE_WIND_VOLUME: f32 = 0.14;
const BONFIRE_VOLUME: f32 = 0.42;
const FORGE_HEARTH_VOLUME: f32 = 0.65;
const BONFIRE_HEARING_SCALE: f32 = 0.60;
const FORGE_HEARING_SCALE: f32 = 0.65;
const ALEMBIC_HEARING_SCALE: f32 = 0.60;
const WORKSHOP_DETAIL_HEARING_SCALE: f32 = 0.60;
const DRIP_VOLUME: f32 = 0.33;
const PEBBLE_VOLUME: f32 = 0.38;
const CROW_VOLUME: f32 = 0.22;
const WIND_GUST_VOLUME: f32 = 0.26;
const WOOD_CREAK_VOLUME: f32 = 0.45;
const CANVAS_FLAP_VOLUME: f32 = 0.46;
const BONFIRE_CRACKLE_VOLUME: f32 = 0.95;
const EMBER_POP_VOLUME: f32 = 0.85;
const BELLOWS_PUFF_VOLUME: f32 = 0.55;
const ALEMBIC_BUBBLE_VOLUME: f32 = 0.78;
const GLASS_CLINK_VOLUME: f32 = 0.55;
const PARCHMENT_RUSTLE_VOLUME: f32 = 0.42;
const PARCHMENT_SHUFFLE_VOLUME: f32 = 0.46;
const INFIRMARY_COUGH_VOLUME: f32 = 0.62;
const PEBBLE_CHANCE: f32 = 0.3;
const CROW_THRESHOLD: f32 = 0.35;
const WIND_GUST_THRESHOLD: f32 = 0.60;
const WOOD_CREAK_THRESHOLD: f32 = 0.80;
const FIRST_DETAIL_SECONDS: f32 = 5.0;
const FIRST_PROP_DETAIL_SECONDS: f32 = 4.0;
const DETAIL_GAP_SECONDS: (f32, f32) = (8.0, 25.0);
const OUTDOOR_DETAIL_GAP_SECONDS: (f32, f32) = (15.0, 35.0);
const PROP_DETAIL_GAP_SECONDS: (f32, f32) = (6.0, 12.0);
const INFIRMARY_COUGH_GAP_SECONDS: (f32, f32) = (18.0, 25.0);
const PROP_DETAIL_REACH: f32 = 5.5;
const DETAIL_DISTANCE: (f32, f32) = (4.0, 10.0);
const DETAIL_HEIGHT: (f32, f32) = (0.5, 2.5);
const GUST_DISTANCE: (f32, f32) = (8.0, 16.0);
const CREAK_DISTANCE: (f32, f32) = (6.0, 12.0);
const CREAK_HEIGHT: (f32, f32) = (1.0, 2.5);
const CANVAS_DISTANCE: (f32, f32) = (7.0, 14.0);
const DETAIL_PLAYBACK_SPEED: (f32, f32) = (0.9, 1.1);
const HEARING_SCALE: f32 = 0.25;

#[derive(Message)]
pub struct InfirmaryCoughed;

pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<InfirmaryCoughed>()
            .insert_resource(DetailClock::new(FIRST_DETAIL_SECONDS, 1))
            .insert_resource(PropDetailClock {
                clock: DetailClock::new(FIRST_PROP_DETAIL_SECONDS, 0x9E37_79B9),
                next_apothecary_bubble: true,
                next_scribe_shuffle: false,
                infirmary_cough_cooldown: 0.0,
            })
            .add_systems(Startup, (load_detail_sounds, start_ambient_loops))
            .add_systems(
                Update,
                (start_ambient_loops, reset_detail_clocks)
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(Update, (play_ambient_details, play_prop_details));
    }
}

#[derive(Resource)]
struct DetailSounds {
    drips: Vec<Handle<AudioSource>>,
    pebbles: Vec<Handle<AudioSource>>,
    crows: Vec<Handle<AudioSource>>,
    wood_creaks: Vec<Handle<AudioSource>>,
    wind_gusts: Vec<Handle<AudioSource>>,
    canvas_flaps: Vec<Handle<AudioSource>>,
    ember_pops: Vec<Handle<AudioSource>>,
    bellows_puffs: Vec<Handle<AudioSource>>,
    alembic_bubbles: Vec<Handle<AudioSource>>,
    glass_clinks: Vec<Handle<AudioSource>>,
    parchment_rustles: Vec<Handle<AudioSource>>,
    parchment_shuffles: Vec<Handle<AudioSource>>,
    infirmary_coughs: Vec<Handle<AudioSource>>,
}

#[derive(Resource)]
struct DetailClock {
    seconds_left: f32,
    random_state: u64,
}

#[derive(Resource)]
struct PropDetailClock {
    clock: DetailClock,
    next_apothecary_bubble: bool,
    next_scribe_shuffle: bool,
    infirmary_cough_cooldown: f32,
}

impl DetailClock {
    fn new(first_seconds: f32, salt: u64) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |elapsed| elapsed.as_nanos() as u64);
        Self {
            seconds_left: first_seconds,
            random_state: (seed ^ salt) | 1,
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
        crows: load(&CROW_SOUNDS),
        wood_creaks: load(&WOOD_CREAK_SOUNDS),
        wind_gusts: load(&WIND_GUST_SOUNDS),
        canvas_flaps: load(&CANVAS_FLAP_SOUNDS),
        ember_pops: load(&EMBER_POP_SOUNDS),
        bellows_puffs: load(&BELLOWS_PUFF_SOUNDS),
        alembic_bubbles: load(&ALEMBIC_BUBBLE_SOUNDS),
        glass_clinks: load(&GLASS_CLINK_SOUNDS),
        parchment_rustles: load(&PARCHMENT_RUSTLE_SOUNDS),
        parchment_shuffles: load(&PARCHMENT_SHUFFLE_SOUNDS),
        infirmary_coughs: load(&INFIRMARY_COUGH_SOUNDS),
    });
}

fn reset_detail_clocks(
    mut detail_clock: ResMut<DetailClock>,
    mut prop_clock: ResMut<PropDetailClock>,
) {
    detail_clock.seconds_left = FIRST_DETAIL_SECONDS;
    prop_clock.clock.seconds_left = FIRST_PROP_DETAIL_SECONDS;
    prop_clock.next_apothecary_bubble = true;
    prop_clock.next_scribe_shuffle = false;
    prop_clock.infirmary_cough_cooldown = 0.0;
}

struct PropLoop {
    name: &'static str,
    path: &'static str,
    volume: f32,
    hearing_scale: f32,
    height: f32,
}

const BONFIRE_LOOPS: &[PropLoop] = &[PropLoop {
    name: "BonfireAmbience",
    path: BONFIRE_LOOP,
    volume: BONFIRE_VOLUME,
    hearing_scale: BONFIRE_HEARING_SCALE,
    height: 0.8,
}];
const FORGE_LOOPS: &[PropLoop] = &[PropLoop {
    name: "ForgeHearthAmbience",
    path: FORGE_HEARTH_LOOP,
    volume: FORGE_HEARTH_VOLUME,
    hearing_scale: FORGE_HEARING_SCALE,
    height: 0.9,
}];

fn prop_ambient_loops(kind: PropKind) -> &'static [PropLoop] {
    match kind {
        PropKind::Bonfire => BONFIRE_LOOPS,
        PropKind::Forge => FORGE_LOOPS,
        _ => &[],
    }
}

fn start_ambient_loops(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mixer: Res<AudioMixer>,
    simulation: Res<SimulationWorld>,
) {
    if is_outdoor(&simulation.0) {
        commands.spawn((
            Name::new("RefugeWind"),
            SessionEntity,
            mixer.mixed_sound(
                asset_server.load(REFUGE_WIND_LOOP),
                SoundCategory::Ambience,
                REFUGE_WIND_VOLUME,
                PlaybackSettings::LOOP,
            ),
        ));
        for prop in simulation.0.props() {
            for sound in prop_ambient_loops(prop.kind) {
                commands.spawn((
                    Name::new(sound.name),
                    SessionEntity,
                    mixer.mixed_sound(
                        asset_server.load(sound.path),
                        SoundCategory::Ambience,
                        sound.volume,
                        PlaybackSettings::LOOP
                            .with_spatial(true)
                            .with_spatial_scale(SpatialScale::new(sound.hearing_scale)),
                    ),
                    Transform::from_xyz(prop.position.x, sound.height, prop.position.z),
                ));
            }
        }
        return;
    }
    for (name, path, volume) in [
        ("DungeonAir", DUNGEON_AIR_LOOP, DUNGEON_AIR_VOLUME),
        ("TorchCrackle", TORCH_LOOP, TORCH_VOLUME),
    ] {
        commands.spawn((
            Name::new(name),
            SessionEntity,
            mixer.mixed_sound(
                asset_server.load(path),
                SoundCategory::Ambience,
                volume,
                PlaybackSettings::LOOP,
            ),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn play_prop_details(
    time: Res<Time>,
    mut clock: ResMut<PropDetailClock>,
    mut commands: Commands,
    mixer: Res<AudioMixer>,
    sounds: Res<DetailSounds>,
    simulation: Res<SimulationWorld>,
    players: Query<&Transform, With<PlayerAvatar>>,
    mut coughed: MessageWriter<InfirmaryCoughed>,
) {
    if !is_outdoor(&simulation.0) {
        return;
    }
    let delta = time.delta_secs();
    clock.infirmary_cough_cooldown = (clock.infirmary_cough_cooldown - delta).max(0.0);
    let Ok(player) = players.single() else {
        return;
    };
    let hero = Vec2::new(player.translation.x, player.translation.z);
    if clock.infirmary_cough_cooldown <= 0.0
        && let Some(infirmary) = simulation.0.props().iter().find(|prop| {
            prop.kind == PropKind::Infirmary
                && hero.distance(Vec2::new(prop.position.x, prop.position.z)) <= PROP_DETAIL_REACH
        })
    {
        clock.infirmary_cough_cooldown = clock.clock.between(INFIRMARY_COUGH_GAP_SECONDS);
        let sound = clock.clock.pick(&sounds.infirmary_coughs).clone();
        let settings = PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(WORKSHOP_DETAIL_HEARING_SCALE))
            .with_speed(clock.clock.between(DETAIL_PLAYBACK_SPEED));
        commands.spawn((
            Name::new("InfirmaryCough"),
            SessionEntity,
            mixer.mixed_sound(
                sound,
                SoundCategory::Ambience,
                INFIRMARY_COUGH_VOLUME,
                settings,
            ),
            Transform::from_xyz(infirmary.position.x, 1.1, infirmary.position.z),
        ));
        coughed.write(InfirmaryCoughed);
    }
    clock.clock.seconds_left -= delta;
    if clock.clock.seconds_left > 0.0 {
        return;
    }
    clock.clock.seconds_left = clock.clock.between(PROP_DETAIL_GAP_SECONDS);
    let nearest = simulation
        .0
        .props()
        .iter()
        .filter(|prop| {
            matches!(
                prop.kind,
                PropKind::Bonfire
                    | PropKind::Forge
                    | PropKind::ApothecaryTent
                    | PropKind::ScribeDesk
                    | PropKind::Infirmary
            )
        })
        .map(|prop| {
            let distance = hero.distance(Vec2::new(prop.position.x, prop.position.z));
            (prop, distance)
        })
        .filter(|&(_, distance)| distance <= PROP_DETAIL_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((prop, _)) = nearest else {
        return;
    };
    let (sound, volume, hearing_scale, height) = match prop.kind {
        PropKind::Bonfire => (
            clock.clock.pick(&sounds.ember_pops).clone(),
            BONFIRE_CRACKLE_VOLUME,
            BONFIRE_HEARING_SCALE,
            0.8,
        ),
        PropKind::Forge => {
            if clock.clock.unit() < 0.5 {
                (
                    clock.clock.pick(&sounds.bellows_puffs).clone(),
                    BELLOWS_PUFF_VOLUME,
                    FORGE_HEARING_SCALE,
                    0.9,
                )
            } else {
                (
                    clock.clock.pick(&sounds.ember_pops).clone(),
                    EMBER_POP_VOLUME,
                    FORGE_HEARING_SCALE,
                    0.9,
                )
            }
        }
        PropKind::ApothecaryTent => {
            let play_bubble = clock.next_apothecary_bubble;
            clock.next_apothecary_bubble = !play_bubble;
            if play_bubble {
                (
                    clock.clock.pick(&sounds.alembic_bubbles).clone(),
                    ALEMBIC_BUBBLE_VOLUME,
                    ALEMBIC_HEARING_SCALE,
                    1.2,
                )
            } else {
                (
                    clock.clock.pick(&sounds.glass_clinks).clone(),
                    GLASS_CLINK_VOLUME,
                    ALEMBIC_HEARING_SCALE,
                    1.2,
                )
            }
        }
        PropKind::ScribeDesk => {
            let play_shuffle = clock.next_scribe_shuffle;
            clock.next_scribe_shuffle = !play_shuffle;
            if play_shuffle {
                (
                    clock.clock.pick(&sounds.parchment_shuffles).clone(),
                    PARCHMENT_SHUFFLE_VOLUME,
                    WORKSHOP_DETAIL_HEARING_SCALE,
                    1.1,
                )
            } else {
                (
                    clock.clock.pick(&sounds.parchment_rustles).clone(),
                    PARCHMENT_RUSTLE_VOLUME,
                    WORKSHOP_DETAIL_HEARING_SCALE,
                    1.1,
                )
            }
        }
        PropKind::Infirmary => (
            clock.clock.pick(&sounds.canvas_flaps).clone(),
            CANVAS_FLAP_VOLUME,
            WORKSHOP_DETAIL_HEARING_SCALE,
            2.1,
        ),
        _ => return,
    };
    let settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(hearing_scale))
        .with_speed(clock.clock.between(DETAIL_PLAYBACK_SPEED));
    commands.spawn((
        Name::new("WorkshopAmbientDetail"),
        SessionEntity,
        mixer.mixed_sound(sound, SoundCategory::Ambience, volume, settings),
        Transform::from_xyz(prop.position.x, height, prop.position.z),
    ));
}

fn play_ambient_details(
    time: Res<Time>,
    mut clock: ResMut<DetailClock>,
    mut commands: Commands,
    mixer: Res<AudioMixer>,
    sounds: Res<DetailSounds>,
    simulation: Res<SimulationWorld>,
    players: Query<&Transform, With<PlayerAvatar>>,
) {
    clock.seconds_left -= time.delta_secs();
    if clock.seconds_left > 0.0 {
        return;
    }
    let outdoor = is_outdoor(&simulation.0);
    clock.seconds_left = clock.between(if outdoor {
        OUTDOOR_DETAIL_GAP_SECONDS
    } else {
        DETAIL_GAP_SECONDS
    });
    let Ok(player) = players.single() else {
        return;
    };
    if outdoor {
        let roll = clock.unit();
        if roll < CROW_THRESHOLD {
            let sound = clock.pick(&sounds.crows).clone();
            let settings =
                PlaybackSettings::DESPAWN.with_speed(clock.between(DETAIL_PLAYBACK_SPEED));
            commands.spawn((
                Name::new("AmbientDetail"),
                SessionEntity,
                mixer.mixed_sound(sound, SoundCategory::Ambience, CROW_VOLUME, settings),
            ));
            return;
        }
        let (sound, volume, distance) = if roll < WIND_GUST_THRESHOLD {
            (
                clock.pick(&sounds.wind_gusts).clone(),
                WIND_GUST_VOLUME,
                clock.between(GUST_DISTANCE),
            )
        } else if roll < WOOD_CREAK_THRESHOLD {
            (
                clock.pick(&sounds.wood_creaks).clone(),
                WOOD_CREAK_VOLUME,
                clock.between(CREAK_DISTANCE),
            )
        } else {
            (
                clock.pick(&sounds.canvas_flaps).clone(),
                CANVAS_FLAP_VOLUME,
                clock.between(CANVAS_DISTANCE),
            )
        };
        let angle = clock.unit() * TAU;
        let height = clock.between(CREAK_HEIGHT);
        let point =
            player.translation + Vec3::new(angle.cos() * distance, height, angle.sin() * distance);
        let settings = PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
            .with_speed(clock.between(DETAIL_PLAYBACK_SPEED));
        commands.spawn((
            Name::new("AmbientDetail"),
            SessionEntity,
            mixer.mixed_sound(sound, SoundCategory::Ambience, volume, settings),
            Transform::from_translation(point),
        ));
        return;
    }
    let (sound, volume, angle, distance, height) = if clock.unit() < PEBBLE_CHANCE {
        (
            clock.pick(&sounds.pebbles).clone(),
            PEBBLE_VOLUME,
            clock.unit() * TAU,
            clock.between(DETAIL_DISTANCE),
            clock.between(DETAIL_HEIGHT),
        )
    } else {
        (
            clock.pick(&sounds.drips).clone(),
            DRIP_VOLUME,
            clock.unit() * TAU,
            clock.between(DETAIL_DISTANCE),
            clock.between(DETAIL_HEIGHT),
        )
    };
    let point =
        player.translation + Vec3::new(angle.cos() * distance, height, angle.sin() * distance);
    let settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
        .with_speed(clock.between(DETAIL_PLAYBACK_SPEED));
    commands.spawn((
        Name::new("AmbientDetail"),
        SessionEntity,
        mixer.mixed_sound(sound, SoundCategory::Ambience, volume, settings),
        Transform::from_translation(point),
    ));
}
