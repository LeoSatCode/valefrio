use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::{CreatureId, GroundVector, SimulationEvent};

use crate::arena::PlayerAvatar;
use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::simulation_bridge::SimulationOutput;

const PAD_SOUNDS: [&str; 5] = [
    "audio/footsteps/stone_step_0.ogg",
    "audio/footsteps/stone_step_1.ogg",
    "audio/footsteps/stone_step_2.ogg",
    "audio/footsteps/stone_step_3.ogg",
    "audio/footsteps/stone_step_4.ogg",
];
const PAD_PLAYBACK_SPEEDS: [f32; 4] = [0.62, 0.7, 0.58, 0.66];
const PAD_VOLUME: f32 = 0.9;
const PAD_GAPS: [f32; 2] = [0.25, 0.6];
const SOUND_HEIGHT: f32 = 0.2;
const EAR_GAP: f32 = 4.0;
const HEARING_SCALE: f32 = 0.25;

pub struct CreatureSoundsPlugin;

impl Plugin for CreatureSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_pad_sounds, spawn_listener))
            .add_systems(
                Update,
                (follow_player_with_listener, play_unseen_creature_pads),
            );
    }
}

#[derive(Resource)]
struct PadSounds(Vec<Handle<AudioSource>>);

#[derive(Component)]
struct PlayerListener;

#[derive(Component)]
struct UnseenCreature {
    id: CreatureId,
    last_position: Vec3,
    distance_to_next_pad: f32,
    pads_played: usize,
}

fn load_pad_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(PadSounds(
        PAD_SOUNDS
            .iter()
            .map(|path| asset_server.load(*path))
            .collect(),
    ));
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

fn play_unseen_creature_pads(
    mut commands: Commands,
    mut events: MessageReader<SimulationOutput>,
    mixer: Res<AudioMixer>,
    sounds: Res<PadSounds>,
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
                    UnseenCreature {
                        id: creature_id,
                        last_position: sound_point(position),
                        distance_to_next_pad: PAD_GAPS[0],
                        pads_played: 0,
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
                creature.distance_to_next_pad -= point.distance(creature.last_position);
                creature.last_position = point;
                if creature.distance_to_next_pad > 0.0 {
                    continue;
                }
                let pad = creature.pads_played;
                creature.pads_played += 1;
                creature.distance_to_next_pad += PAD_GAPS[creature.pads_played % PAD_GAPS.len()];
                let settings = PlaybackSettings::DESPAWN
                    .with_spatial(true)
                    .with_spatial_scale(SpatialScale::new(HEARING_SCALE))
                    .with_speed(PAD_PLAYBACK_SPEEDS[pad % PAD_PLAYBACK_SPEEDS.len()]);
                commands.spawn((
                    Name::new("UnseenCreaturePad"),
                    mixer.mixed_sound(
                        sounds.0[pad % sounds.0.len()].clone(),
                        SoundCategory::Effects,
                        PAD_VOLUME,
                        settings,
                    ),
                    Transform::from_translation(point),
                ));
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

fn sound_point(position: GroundVector) -> Vec3 {
    Vec3::new(position.x, SOUND_HEIGHT, position.z)
}
