use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::{CreatureAction, CreatureId, SimulationEvent, Striker, TICK_SECONDS};

use crate::audio_mixer::{AudioMixer, SoundCategory, StartDelay};
use crate::dropped_weapons::DroppedWeapon;
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};
use crate::weapon_hit_sounds::{SWING_LEAD_SECONDS, SwingWhoosh, whoosh_settings};

const HEARING_SCALE: f32 = 0.25;
const HEAD_HEIGHT: f32 = 1.5;
const FLOOR_HEIGHT: f32 = 0.1;
const STRIKE_SOUND: &str = "audio/weapons/great_sword_swing.ogg";
const STRIKE_VOLUME: f32 = 0.3;
const VOICE_AFTER_IMPACT_SECONDS: f32 = 0.1;
const STRIKE_PLAYBACK_SPEED: f32 = 0.78;
const PANTING_SOUND: &str = "audio/creatures/deserter_panting_0.ogg";
const PANTING_VOLUME: f32 = 0.75;
const SCREAM_SOUND: &str = "audio/creatures/deserter_scream_0.ogg";
const SCREAM_VOLUME: f32 = 0.7;
const WEAPONS_DROP_SOUND: &str = "audio/weapons/deserter_weapons_drop_0.ogg";
const WEAPONS_DROP_VOLUME: f32 = 0.55;
const LUNGE_SOUND: &str = "audio/creatures/deserter_lunge_0.ogg";
const LUNGE_VOLUME: f32 = 0.55;
const BITE_GROWL_SOUND: &str = "audio/creatures/deserter_bite_growl_0.ogg";
const BITE_GROWL_VOLUME: f32 = 0.5;
const BITE_SOUND: &str = "audio/creatures/deserter_bite_0.ogg";
const BITE_VOLUME: f32 = 1.0;
const SHOVE_THUD_SOUND: &str = "audio/weapons/shield_block.ogg";
const SHOVE_THUD_VOLUME: f32 = 0.8;
const SHOVE_THUD_PLAYBACK_SPEED: f32 = 0.75;
const SHOVED_GRUNT_PLAYBACK_SPEED: f32 = 0.8;
const BLOCK_EFFORT_VOLUME: f32 = 0.36;
const BLOCK_EFFORT_PLAYBACK_SPEED: f32 = 1.05;
const CHEST_HEIGHT: f32 = 1.2;
const GUARD_BREAK_SOUND: &str = "audio/weapons/shield_guard_break.ogg";
const GUARD_BREAK_VOLUME: f32 = 1.0;
const DEATH_SOUND: &str = "audio/creatures/deserter_death_0.ogg";
const DEATH_VOLUME: f32 = 0.38;
const HURT_SOUNDS: [&str; 3] = [
    "audio/creatures/deserter_hurt_0.ogg",
    "audio/creatures/deserter_hurt_1.ogg",
    "audio/creatures/deserter_hurt_2.ogg",
];
const HURT_VOLUME: f32 = 0.72;

pub struct DeserterSoundsPlugin;

impl Plugin for DeserterSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_deserter_sounds)
            .add_systems(FixedUpdate, play_deserter_sounds.after(SimulationSet::Step))
            .add_systems(Update, play_weapons_drop);
    }
}

#[derive(Resource)]
struct DeserterSounds {
    strike: Handle<AudioSource>,
    panting: Handle<AudioSource>,
    scream: Handle<AudioSource>,
    weapons_drop: Handle<AudioSource>,
    lunge: Handle<AudioSource>,
    bite_growl: Handle<AudioSource>,
    bite: Handle<AudioSource>,
    shove_thud: Handle<AudioSource>,
    guard_break: Handle<AudioSource>,
    death: Handle<AudioSource>,
    hurt: Vec<Handle<AudioSource>>,
}

#[derive(Component)]
struct DeserterVoice(CreatureId);

struct DeserterSound {
    name: &'static str,
    source: Handle<AudioSource>,
    volume: f32,
    height: f32,
    speed: f32,
    voice: bool,
    whoosh: bool,
    delay: f32,
}

impl DeserterSound {
    fn new(name: &'static str, source: &Handle<AudioSource>, volume: f32, height: f32) -> Self {
        Self {
            name,
            source: source.clone(),
            volume,
            height,
            speed: 1.0,
            voice: false,
            whoosh: false,
            delay: 0.0,
        }
    }

    fn swung_whoosh(self) -> Self {
        Self {
            whoosh: true,
            ..self
        }
    }

    fn after_the_impact(self) -> Self {
        Self {
            delay: VOICE_AFTER_IMPACT_SECONDS,
            ..self
        }
    }

    fn with_speed(self, speed: f32) -> Self {
        Self { speed, ..self }
    }

    fn voiced(self) -> Self {
        Self {
            voice: true,
            ..self
        }
    }
}

fn load_deserter_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(DeserterSounds {
        strike: asset_server.load(STRIKE_SOUND),
        panting: asset_server.load(PANTING_SOUND),
        scream: asset_server.load(SCREAM_SOUND),
        weapons_drop: asset_server.load(WEAPONS_DROP_SOUND),
        lunge: asset_server.load(LUNGE_SOUND),
        bite_growl: asset_server.load(BITE_GROWL_SOUND),
        bite: asset_server.load(BITE_SOUND),
        shove_thud: asset_server.load(SHOVE_THUD_SOUND),
        guard_break: asset_server.load(GUARD_BREAK_SOUND),
        death: asset_server.load(DEATH_SOUND),
        hurt: HURT_SOUNDS
            .iter()
            .map(|path| asset_server.load(*path))
            .collect(),
    });
}

fn play_deserter_sounds(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    simulation: Res<SimulationWorld>,
    mixer: Res<AudioMixer>,
    sounds: Res<DeserterSounds>,
    voices: Query<(Entity, &DeserterVoice)>,
    mut hurt_cycle: Local<usize>,
) {
    let events: Vec<SimulationEvent> = outputs
        .read()
        .map(|SimulationOutput(event)| *event)
        .collect();
    let lead_ticks = (SWING_LEAD_SECONDS / TICK_SECONDS).round() as u32;
    for fighter in simulation.0.fighters() {
        if fighter.action != CreatureAction::WindUp || fighter.ticks_left != lead_ticks {
            continue;
        }
        let Some(creature) = simulation.0.creature(fighter.creature_id) else {
            continue;
        };
        let sound = DeserterSound::new(
            "DeserterStrike",
            &sounds.strike,
            STRIKE_VOLUME,
            CHEST_HEIGHT,
        )
        .with_speed(STRIKE_PLAYBACK_SPEED)
        .swung_whoosh();
        let point = Vec3::new(creature.position.x, sound.height, creature.position.z);
        let entity = spawn_spatial_sound(&mut commands, &mixer, &sound, point);
        commands
            .entity(entity)
            .insert(SwingWhoosh(Striker::Creature(fighter.creature_id)));
    }
    for event in &events {
        let (creature_id, played) = match *event {
            SimulationEvent::CreatureDamaged {
                creature_id,
                health,
                ..
            } if health > 0
                && !screams_this_tick(&events, creature_id)
                && blocks_this_tick(&events, creature_id) =>
            {
                *hurt_cycle += 1;
                (
                    creature_id,
                    vec![
                        DeserterSound::new(
                            "DeserterBlockEffort",
                            &sounds.hurt[*hurt_cycle % sounds.hurt.len()],
                            BLOCK_EFFORT_VOLUME,
                            HEAD_HEIGHT,
                        )
                        .with_speed(BLOCK_EFFORT_PLAYBACK_SPEED)
                        .voiced()
                        .after_the_impact(),
                    ],
                )
            }
            SimulationEvent::CreatureDamaged {
                creature_id,
                health,
                ..
            } if health > 0 && !screams_this_tick(&events, creature_id) => {
                *hurt_cycle += 1;
                (
                    creature_id,
                    vec![
                        DeserterSound::new(
                            "DeserterHurt",
                            &sounds.hurt[*hurt_cycle % sounds.hurt.len()],
                            HURT_VOLUME,
                            HEAD_HEIGHT,
                        )
                        .voiced()
                        .after_the_impact(),
                    ],
                )
            }
            SimulationEvent::PlayerBitten { creature_id } => (
                creature_id,
                vec![DeserterSound::new(
                    "DeserterBite",
                    &sounds.bite,
                    BITE_VOLUME,
                    HEAD_HEIGHT,
                )],
            ),
            SimulationEvent::PlayerShoved { creature_id } => {
                silence_voices(&mut commands, &voices, creature_id);
                (
                    creature_id,
                    vec![
                        DeserterSound::new(
                            "ShoveThud",
                            &sounds.shove_thud,
                            SHOVE_THUD_VOLUME,
                            CHEST_HEIGHT,
                        )
                        .with_speed(SHOVE_THUD_PLAYBACK_SPEED),
                        DeserterSound::new(
                            "DeserterShovedGrunt",
                            &sounds.lunge,
                            LUNGE_VOLUME,
                            HEAD_HEIGHT,
                        )
                        .with_speed(SHOVED_GRUNT_PLAYBACK_SPEED),
                    ],
                )
            }
            SimulationEvent::CreatureActionChanged {
                creature_id,
                action,
            } => {
                let sound = match action {
                    CreatureAction::Winded => DeserterSound::new(
                        "DeserterPanting",
                        &sounds.panting,
                        PANTING_VOLUME,
                        HEAD_HEIGHT,
                    )
                    .voiced(),
                    CreatureAction::Disarm => DeserterSound::new(
                        "DeserterScream",
                        &sounds.scream,
                        SCREAM_VOLUME,
                        HEAD_HEIGHT,
                    )
                    .voiced(),
                    CreatureAction::Lunge => DeserterSound::new(
                        "DeserterLunge",
                        &sounds.lunge,
                        LUNGE_VOLUME,
                        HEAD_HEIGHT,
                    ),
                    CreatureAction::Grab => DeserterSound::new(
                        "DeserterBiteGrowl",
                        &sounds.bite_growl,
                        BITE_GROWL_VOLUME,
                        HEAD_HEIGHT,
                    )
                    .voiced(),
                    CreatureAction::GuardBroken => DeserterSound::new(
                        "DeserterGuardBroken",
                        &sounds.guard_break,
                        GUARD_BREAK_VOLUME,
                        CHEST_HEIGHT,
                    ),
                    CreatureAction::Flinch => {
                        silence_voices(&mut commands, &voices, creature_id);
                        continue;
                    }
                    _ => continue,
                };
                (creature_id, vec![sound])
            }
            SimulationEvent::CreatureDied { creature_id, .. } => {
                silence_voices(&mut commands, &voices, creature_id);
                (
                    creature_id,
                    vec![
                        DeserterSound::new(
                            "DeserterDeath",
                            &sounds.death,
                            DEATH_VOLUME,
                            HEAD_HEIGHT,
                        )
                        .voiced()
                        .after_the_impact(),
                    ],
                )
            }
            _ => continue,
        };
        let position = match *event {
            SimulationEvent::CreatureDied { position, .. } => Some(position),
            _ => simulation
                .0
                .creature(creature_id)
                .map(|creature| creature.position),
        };
        let Some(position) = position else {
            continue;
        };
        for sound in played {
            let point = Vec3::new(position.x, sound.height, position.z);
            let entity = spawn_spatial_sound(&mut commands, &mixer, &sound, point);
            if sound.voice {
                commands.entity(entity).insert(DeserterVoice(creature_id));
            }
        }
    }
}

fn blocks_this_tick(events: &[SimulationEvent], creature_id: CreatureId) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            SimulationEvent::CreatureBlocked { creature_id: blocker, .. } if *blocker == creature_id
        )
    })
}

fn screams_this_tick(events: &[SimulationEvent], creature_id: CreatureId) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            SimulationEvent::CreatureActionChanged {
                creature_id: id,
                action: CreatureAction::Disarm,
            } if *id == creature_id
        )
    })
}

fn play_weapons_drop(
    mut commands: Commands,
    mixer: Res<AudioMixer>,
    sounds: Res<DeserterSounds>,
    dropped: Query<(&DroppedWeapon, &Transform), Added<DroppedWeapon>>,
) {
    let mut sounded: Vec<CreatureId> = Vec::new();
    for (weapon, transform) in &dropped {
        if sounded.contains(&weapon.owner) {
            continue;
        }
        sounded.push(weapon.owner);
        let sound = DeserterSound::new(
            "DeserterWeaponsDrop",
            &sounds.weapons_drop,
            WEAPONS_DROP_VOLUME,
            FLOOR_HEIGHT,
        );
        let point = transform.translation.with_y(FLOOR_HEIGHT);
        spawn_spatial_sound(&mut commands, &mixer, &sound, point);
    }
}

fn spawn_spatial_sound(
    commands: &mut Commands,
    mixer: &AudioMixer,
    sound: &DeserterSound,
    point: Vec3,
) -> Entity {
    let mut settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
        .with_speed(sound.speed);
    if sound.whoosh {
        settings = whoosh_settings(settings);
    }
    let mut start_delay = None;
    if sound.delay > 0.0 {
        let (delay, paused_settings) = StartDelay::delayed(sound.delay, settings);
        start_delay = Some(delay);
        settings = paused_settings;
    }
    let mut entity = commands.spawn((
        Name::new(sound.name),
        SessionEntity,
        mixer.mixed_sound(
            sound.source.clone(),
            SoundCategory::Effects,
            sound.volume,
            settings,
        ),
        Transform::from_translation(point),
    ));
    if let Some(delay) = start_delay {
        entity.insert(delay);
    }
    entity.id()
}

fn silence_voices(
    commands: &mut Commands,
    voices: &Query<(Entity, &DeserterVoice)>,
    creature_id: CreatureId,
) {
    for (entity, voice) in voices {
        if voice.0 == creature_id {
            commands.entity(entity).despawn();
        }
    }
}
