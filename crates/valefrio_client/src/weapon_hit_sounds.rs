use std::time::Duration;

use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::{CreatureAction, ItemKind, SimulationEvent, Striker};

use crate::audio_mixer::{AudioMixer, FadeOut, SoundCategory};
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet};

pub const SWING_LEAD_SECONDS: f32 = 0.17;
const SWING_PEAK_SECONDS: f32 = 0.30;
const WHOOSH_CUT_SECONDS: f32 = 0.06;
const HEARING_SCALE: f32 = 0.25;
const BODY_HIT_HEIGHT: f32 = 1.2;
const SHORT_SWORD_BODY_HITS: [&str; 3] = [
    "audio/weapons/short_sword_body_hit_0.ogg",
    "audio/weapons/short_sword_body_hit_1.ogg",
    "audio/weapons/short_sword_body_hit_2.ogg",
];
const SHORT_SWORD_BODY_HIT_VOLUME: f32 = 1.0;
const GREAT_SWORD_BODY_HITS: [&str; 3] = [
    "audio/weapons/great_sword_body_hit_0.ogg",
    "audio/weapons/great_sword_body_hit_1.ogg",
    "audio/weapons/great_sword_body_hit_2.ogg",
];
const GREAT_SWORD_BODY_HIT_VOLUME: f32 = 1.0;
const SHORT_SWORD_SHIELD_HITS: [&str; 3] = [
    "audio/weapons/short_sword_shield_hit_0.ogg",
    "audio/weapons/short_sword_shield_hit_1.ogg",
    "audio/weapons/short_sword_shield_hit_2.ogg",
];
const SHORT_SWORD_SHIELD_HIT_VOLUME: f32 = 1.0;
const GREAT_SWORD_SHIELD_HITS: [&str; 3] = [
    "audio/weapons/great_sword_shield_hit_0.ogg",
    "audio/weapons/great_sword_shield_hit_1.ogg",
    "audio/weapons/great_sword_shield_hit_2.ogg",
];
const GREAT_SWORD_SHIELD_HIT_VOLUME: f32 = 1.0;
const SHIELD_HIT_HEIGHT: f32 = 1.3;
const BODY_HIT_PLAYBACK_SPEEDS: [f32; 4] = [1.0, 0.96, 1.04, 0.98];

pub struct WeaponHitSoundsPlugin;

impl Plugin for WeaponHitSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_weapon_hit_sounds)
            .add_systems(FixedUpdate, play_body_hits.after(SimulationSet::Step));
    }
}

#[derive(Component)]
pub struct SwingWhoosh(pub Striker);

pub fn whoosh_settings(settings: PlaybackSettings) -> PlaybackSettings {
    let skipped = (SWING_PEAK_SECONDS - SWING_LEAD_SECONDS * settings.speed).max(0.0);
    PlaybackSettings {
        start_position: Some(Duration::from_secs_f32(skipped)),
        ..settings
    }
}

#[derive(Resource)]
struct WeaponHitSounds {
    short_sword_body: Vec<Handle<AudioSource>>,
    great_sword_body: Vec<Handle<AudioSource>>,
    short_sword_shield: Vec<Handle<AudioSource>>,
    great_sword_shield: Vec<Handle<AudioSource>>,
}

impl WeaponHitSounds {
    fn body_hit(&self, weapon: ItemKind) -> Option<(&[Handle<AudioSource>], f32)> {
        match weapon {
            ItemKind::ShortSword => Some((&self.short_sword_body, SHORT_SWORD_BODY_HIT_VOLUME)),
            ItemKind::GreatSword => Some((&self.great_sword_body, GREAT_SWORD_BODY_HIT_VOLUME)),
            _ => None,
        }
    }

    fn shield_hit(&self, weapon: ItemKind) -> Option<(&[Handle<AudioSource>], f32)> {
        match weapon {
            ItemKind::ShortSword => Some((&self.short_sword_shield, SHORT_SWORD_SHIELD_HIT_VOLUME)),
            ItemKind::GreatSword => Some((&self.great_sword_shield, GREAT_SWORD_SHIELD_HIT_VOLUME)),
            _ => None,
        }
    }
}

fn load_weapon_hit_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let load_all = |paths: &[&'static str]| -> Vec<Handle<AudioSource>> {
        paths.iter().map(|path| asset_server.load(*path)).collect()
    };
    commands.insert_resource(WeaponHitSounds {
        short_sword_body: load_all(&SHORT_SWORD_BODY_HITS),
        great_sword_body: load_all(&GREAT_SWORD_BODY_HITS),
        short_sword_shield: load_all(&SHORT_SWORD_SHIELD_HITS),
        great_sword_shield: load_all(&GREAT_SWORD_SHIELD_HITS),
    });
}

fn play_body_hits(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    mixer: Res<AudioMixer>,
    sounds: Res<WeaponHitSounds>,
    whooshes: Query<(Entity, &SwingWhoosh)>,
    mut hit_cycle: Local<usize>,
) {
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::PlayerBlocked {
                creature_id,
                weapon,
                position,
            } => {
                cut_whoosh(&mut commands, &whooshes, Striker::Creature(creature_id));
                let Some((variants, volume)) = weapon.and_then(|weapon| sounds.shield_hit(weapon))
                else {
                    continue;
                };
                *hit_cycle += 1;
                let point = Vec3::new(position.x, SHIELD_HIT_HEIGHT, position.z);
                spawn_hit(
                    &mut commands,
                    &mixer,
                    "WeaponShieldHit",
                    variants,
                    volume,
                    point,
                    *hit_cycle,
                );
            }
            SimulationEvent::CreatureActionChanged {
                creature_id,
                action: CreatureAction::Flinch,
            } => {
                cut_whoosh(&mut commands, &whooshes, Striker::Creature(creature_id));
            }
            SimulationEvent::WeaponHitBody {
                striker,
                weapon,
                position,
            } => {
                cut_whoosh(&mut commands, &whooshes, striker);
                let Some((variants, volume)) = sounds.body_hit(weapon) else {
                    continue;
                };
                *hit_cycle += 1;
                let point = Vec3::new(position.x, BODY_HIT_HEIGHT, position.z);
                spawn_hit(
                    &mut commands,
                    &mixer,
                    "WeaponBodyHit",
                    variants,
                    volume,
                    point,
                    *hit_cycle,
                );
            }
            SimulationEvent::CreatureBlocked {
                weapon, position, ..
            } => {
                cut_whoosh(&mut commands, &whooshes, Striker::Player);
                let Some((variants, volume)) = sounds.shield_hit(weapon) else {
                    continue;
                };
                *hit_cycle += 1;
                let point = Vec3::new(position.x, SHIELD_HIT_HEIGHT, position.z);
                spawn_hit(
                    &mut commands,
                    &mixer,
                    "WeaponShieldHit",
                    variants,
                    volume,
                    point,
                    *hit_cycle,
                );
            }
            _ => {}
        }
    }
}

fn spawn_hit(
    commands: &mut Commands,
    mixer: &AudioMixer,
    name: &'static str,
    variants: &[Handle<AudioSource>],
    volume: f32,
    point: Vec3,
    cycle: usize,
) {
    let speed = BODY_HIT_PLAYBACK_SPEEDS[cycle % BODY_HIT_PLAYBACK_SPEEDS.len()];
    let settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
        .with_speed(speed);
    commands.spawn((
        Name::new(name),
        SessionEntity,
        mixer.mixed_sound(
            variants[cycle % variants.len()].clone(),
            SoundCategory::Effects,
            volume,
            settings,
        ),
        Transform::from_translation(point),
    ));
}

fn cut_whoosh(commands: &mut Commands, whooshes: &Query<(Entity, &SwingWhoosh)>, striker: Striker) {
    for (entity, whoosh) in whooshes {
        if whoosh.0 == striker {
            commands
                .entity(entity)
                .remove::<SwingWhoosh>()
                .insert(FadeOut::over(WHOOSH_CUT_SECONDS));
        }
    }
}
