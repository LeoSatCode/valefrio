use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::{CreatureId, GroundVector, SimulationEvent};

use crate::arena::PlayerAvatar;
use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::session::{SessionEntity, SessionStarted};
use crate::simulation_bridge::SimulationOutput;

const CRAWL_STEP_SOUNDS: [&str; 5] = [
    "audio/creatures/lurker_crawl_step_0.ogg",
    "audio/creatures/lurker_crawl_step_1.ogg",
    "audio/creatures/lurker_crawl_step_2.ogg",
    "audio/creatures/lurker_crawl_step_3.ogg",
    "audio/creatures/lurker_crawl_step_4.ogg",
];
const DASH_STEP_SOUNDS: [&str; 4] = [
    "audio/creatures/lurker_dash_step_0.ogg",
    "audio/creatures/lurker_dash_step_1.ogg",
    "audio/creatures/lurker_dash_step_2.ogg",
    "audio/creatures/lurker_dash_step_3.ogg",
];
const STEP_PLAYBACK_SPEEDS: [f32; 4] = [1.0, 0.94, 1.06, 0.97];
const CRAWL_STEP_VOLUME: f32 = 0.6;
const DASH_STEP_VOLUME: f32 = 0.7;
const CLIP_FRAMES_PER_SECOND: f32 = 24.0;
const CRAWL_CONTACT_FRAMES: [f32; 4] = [0.0, 10.0, 20.0, 30.0];
const DASH_CONTACT_FRAMES: [f32; 3] = [1.0, 8.0, 13.0];
const MIN_STEP_CLIP_WEIGHT: f32 = 0.5;
const PAD_GAPS: [f32; 2] = [0.25, 0.6];
const UNSEEN_STEPS_AUDIBLE_SECONDS: f32 = 12.0;
const UNSEEN_STEPS_FADE_SECONDS: f32 = 6.0;
const SOUND_HEIGHT: f32 = 0.2;
const EAR_GAP: f32 = 4.0;
const HEARING_SCALE: f32 = 0.25;
const REVEAL_SOUND: &str = "audio/creatures/lurker_reveal_0.ogg";
const REVEAL_VOLUME: f32 = 0.35;

pub struct CreatureSoundsPlugin;

impl Plugin for CreatureSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StepCycle>()
            .add_systems(Startup, (load_step_sounds, spawn_listener))
            .add_systems(
                Update,
                (
                    follow_player_with_listener,
                    play_unseen_creature_steps,
                    play_first_sighting_sting,
                ),
            )
            .add_observer(play_animated_step);
    }
}

#[derive(Clone, Copy)]
pub enum LurkerGait {
    Crawl,
    Dash,
}

#[derive(Resource)]
struct StepSounds {
    crawl: Vec<Handle<AudioSource>>,
    dash: Vec<Handle<AudioSource>>,
}

#[derive(Resource, Default)]
struct StepCycle(usize);

#[derive(Event, Clone, Copy)]
struct AnimatedStep {
    rig: Entity,
    gait: LurkerGait,
}

#[derive(Component)]
struct PlayerListener;

#[derive(Component)]
struct UnseenCreature {
    id: CreatureId,
    last_position: Vec3,
    distance_to_next_step: f32,
    steps_played: usize,
    appeared_at_seconds: f32,
}

impl UnseenCreature {
    fn step_loudness(&self, now_seconds: f32) -> f32 {
        let remaining = UNSEEN_STEPS_AUDIBLE_SECONDS - (now_seconds - self.appeared_at_seconds);
        (remaining / UNSEEN_STEPS_FADE_SECONDS).clamp(0.0, 1.0)
    }
}

pub fn add_lurker_step_events(gait: LurkerGait, clip: &mut AnimationClip) {
    let frames: &[f32] = match gait {
        LurkerGait::Crawl => &CRAWL_CONTACT_FRAMES,
        LurkerGait::Dash => &DASH_CONTACT_FRAMES,
    };
    for frame in frames {
        clip.add_event_fn(
            frame / CLIP_FRAMES_PER_SECOND,
            move |commands, rig, _time, weight| {
                if weight >= MIN_STEP_CLIP_WEIGHT {
                    commands.trigger(AnimatedStep { rig, gait });
                }
            },
        );
    }
}

fn load_step_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let load = |paths: &[&'static str]| -> Vec<Handle<AudioSource>> {
        paths.iter().map(|path| asset_server.load(*path)).collect()
    };
    commands.insert_resource(StepSounds {
        crawl: load(&CRAWL_STEP_SOUNDS),
        dash: load(&DASH_STEP_SOUNDS),
    });
}

fn spawn_listener(mut commands: Commands) {
    commands.spawn((
        Name::new("PlayerListener"),
        PlayerListener,
        SpatialListener::new(EAR_GAP),
        Transform::default(),
    ));
}

fn follow_player_with_listener(
    players: Query<&Transform, (With<PlayerAvatar>, Without<PlayerListener>)>,
    mut listeners: Query<&mut Transform, With<PlayerListener>>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    for mut listener in &mut listeners {
        listener.translation = player.translation.with_y(SOUND_HEIGHT);
    }
}

fn play_animated_step(
    step: On<AnimatedStep>,
    rigs: Query<&GlobalTransform>,
    mixer: Res<AudioMixer>,
    sounds: Res<StepSounds>,
    mut cycle: ResMut<StepCycle>,
    mut commands: Commands,
) {
    let Ok(rig) = rigs.get(step.rig) else {
        return;
    };
    let index = cycle.0;
    cycle.0 = cycle.0.wrapping_add(1);
    let point = rig.translation().with_y(SOUND_HEIGHT);
    play_step(&mut commands, &mixer, &sounds, step.gait, index, point, 1.0);
}

fn play_unseen_creature_steps(
    mut commands: Commands,
    time: Res<Time>,
    mut events: MessageReader<SimulationOutput>,
    mixer: Res<AudioMixer>,
    sounds: Res<StepSounds>,
    mut creatures: Query<(Entity, &mut UnseenCreature)>,
) {
    for SimulationOutput(event) in events.read() {
        match *event {
            SimulationEvent::CreatureAppeared {
                creature_id,
                position,
                hidden: true,
                ..
            } => {
                commands.spawn((
                    Name::new("UnseenCreature"),
                    SessionEntity,
                    UnseenCreature {
                        id: creature_id,
                        last_position: sound_point(position),
                        distance_to_next_step: PAD_GAPS[0],
                        steps_played: 0,
                        appeared_at_seconds: time.elapsed_secs(),
                    },
                ));
            }
            SimulationEvent::CreatureMoved {
                creature_id,
                position,
                ..
            } => {
                let Some((_, mut creature)) = creatures
                    .iter_mut()
                    .find(|(_, creature)| creature.id == creature_id)
                else {
                    continue;
                };
                let point = sound_point(position);
                creature.distance_to_next_step -= point.distance(creature.last_position);
                creature.last_position = point;
                if creature.distance_to_next_step > 0.0 {
                    continue;
                }
                let index = creature.steps_played;
                creature.steps_played += 1;
                creature.distance_to_next_step += PAD_GAPS[creature.steps_played % PAD_GAPS.len()];
                let loudness = creature.step_loudness(time.elapsed_secs());
                if loudness <= 0.0 {
                    continue;
                }
                play_step(
                    &mut commands,
                    &mixer,
                    &sounds,
                    LurkerGait::Crawl,
                    index,
                    point,
                    loudness,
                );
            }
            SimulationEvent::CreatureVanished { creature_id } => {
                for (entity, creature) in &creatures {
                    if creature.id == creature_id {
                        commands.entity(entity).despawn();
                    }
                }
            }
            _ => {}
        }
    }
}

fn play_step(
    commands: &mut Commands,
    mixer: &AudioMixer,
    sounds: &StepSounds,
    gait: LurkerGait,
    index: usize,
    point: Vec3,
    loudness: f32,
) {
    let (variants, volume) = match gait {
        LurkerGait::Crawl => (&sounds.crawl, CRAWL_STEP_VOLUME),
        LurkerGait::Dash => (&sounds.dash, DASH_STEP_VOLUME),
    };
    let settings = PlaybackSettings::DESPAWN
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
        .with_speed(STEP_PLAYBACK_SPEEDS[index % STEP_PLAYBACK_SPEEDS.len()]);
    commands.spawn((
        Name::new("LurkerStep"),
        SessionEntity,
        mixer.mixed_sound(
            variants[index % variants.len()].clone(),
            SoundCategory::Effects,
            volume * loudness,
            settings,
        ),
        Transform::from_translation(point),
    ));
}

fn sound_point(position: GroundVector) -> Vec3 {
    Vec3::new(position.x, SOUND_HEIGHT, position.z)
}

fn play_first_sighting_sting(
    mut outputs: MessageReader<SimulationOutput>,
    mut started: MessageReader<SessionStarted>,
    mut already_seen: Local<bool>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mixer: Res<AudioMixer>,
) {
    if started.read().count() > 0 {
        *already_seen = false;
    }
    for SimulationOutput(event) in outputs.read() {
        if *already_seen
            || !matches!(
                event,
                SimulationEvent::CreatureAppeared { hidden: false, .. }
            )
        {
            continue;
        }
        *already_seen = true;
        commands.spawn((
            Name::new("LurkerRevealSting"),
            mixer.mixed_sound(
                asset_server.load(REVEAL_SOUND),
                SoundCategory::Effects,
                REVEAL_VOLUME,
                PlaybackSettings::DESPAWN,
            ),
        ));
    }
}
