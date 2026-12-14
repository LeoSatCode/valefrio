use bevy::prelude::*;
use valefrio_sim::SimulationEvent;

use crate::audio_mixer::{AudioMixer, SoundCategory, StartDelay};
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet};

const HURT_SOUNDS: [&str; 4] = [
    "audio/hero/hurt_0.ogg",
    "audio/hero/hurt_1.ogg",
    "audio/hero/hurt_2.ogg",
    "audio/hero/hurt_3.ogg",
];
const BITTEN_SOUNDS: [&str; 2] = ["audio/hero/bitten_0.ogg", "audio/hero/bitten_1.ogg"];
const DEATH_SOUND: &str = "audio/hero/death_0.ogg";
const HURT_VOLUME: f32 = 0.48;
const BITTEN_VOLUME: f32 = 0.62;
const DEATH_VOLUME: f32 = 0.85;
const VOICE_AFTER_IMPACT_SECONDS: f32 = 0.1;

pub struct HeroVoicePlugin;

impl Plugin for HeroVoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoiceCycle>()
            .add_systems(Startup, load_voice_sounds)
            .add_systems(FixedUpdate, cry_out_in_pain.after(SimulationSet::Step));
    }
}

#[derive(Resource)]
struct VoiceSounds {
    hurt: Vec<Handle<AudioSource>>,
    bitten: Vec<Handle<AudioSource>>,
    death: Handle<AudioSource>,
}

#[derive(Resource, Default)]
struct VoiceCycle(usize);

#[derive(Component)]
struct HeroVoice;

enum Cry {
    Hurt,
    Bitten,
    Death,
}

fn load_voice_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(VoiceSounds {
        hurt: HURT_SOUNDS
            .iter()
            .map(|path| asset_server.load(*path))
            .collect(),
        bitten: BITTEN_SOUNDS
            .iter()
            .map(|path| asset_server.load(*path))
            .collect(),
        death: asset_server.load(DEATH_SOUND),
    });
}

fn strongest_cry(events: impl Iterator<Item = SimulationEvent>) -> Option<Cry> {
    let mut damaged = false;
    let mut blocked = false;
    let mut bitten = false;
    for event in events {
        match event {
            SimulationEvent::PlayerDied => return Some(Cry::Death),
            SimulationEvent::PlayerBitten { .. } => bitten = true,
            SimulationEvent::PlayerBlocked { .. } => blocked = true,
            SimulationEvent::PlayerDamaged { health, .. } if health > 0 => damaged = true,
            _ => {}
        }
    }
    if bitten {
        Some(Cry::Bitten)
    } else if damaged && !blocked {
        Some(Cry::Hurt)
    } else {
        None
    }
}

fn cry_out_in_pain(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    sounds: Res<VoiceSounds>,
    mut cycle: ResMut<VoiceCycle>,
    mixer: Res<AudioMixer>,
    voices: Query<Entity, With<HeroVoice>>,
) {
    let Some(cry) = strongest_cry(outputs.read().map(|SimulationOutput(event)| *event)) else {
        return;
    };
    for voice in &voices {
        commands.entity(voice).despawn();
    }
    cycle.0 += 1;
    let (sound, volume) = match cry {
        Cry::Hurt => (&sounds.hurt[cycle.0 % sounds.hurt.len()], HURT_VOLUME),
        Cry::Bitten => (&sounds.bitten[cycle.0 % sounds.bitten.len()], BITTEN_VOLUME),
        Cry::Death => (&sounds.death, DEATH_VOLUME),
    };
    let (start_delay, settings) =
        StartDelay::delayed(VOICE_AFTER_IMPACT_SECONDS, PlaybackSettings::DESPAWN);
    commands.spawn((
        Name::new("HeroVoice"),
        HeroVoice,
        SessionEntity,
        start_delay,
        mixer.mixed_sound(sound.clone(), SoundCategory::Effects, volume, settings),
    ));
}
