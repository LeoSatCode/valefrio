use std::time::Duration;

use bevy::audio::SpatialScale;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{PropKind, VillagerKind};

use crate::anvil_sparks::AnvilStruck;
use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::terrain::Terrain;

const LOOP_CLIP_INDEX: usize = 0;
const HAMMER_CLIP_INDEX: usize = 1;
const FIRST_HAMMER_DELAY_SECONDS: f32 = 3.0;
const HAMMER_IDLE_INTERVALS: [f32; 2] = [8.0, 18.0];
const HAMMER_BLEND: Duration = Duration::from_millis(250);
const IDLE_BLEND: Duration = Duration::from_millis(350);
const HAMMER_STRIKE_TIMES: [f32; 3] = [33.7 / 30.0, 63.7 / 30.0, 93.7 / 30.0];
const ANVIL_STRIKE_SOUNDS: [&str; 3] = [
    "audio/ambience/anvil_strike_0.ogg",
    "audio/ambience/anvil_strike_1.ogg",
    "audio/ambience/anvil_strike_2.ogg",
];
const ANVIL_STRIKE_SPEEDS: [f32; 4] = [1.0, 0.96, 1.04, 0.98];
const ANVIL_STRIKE_VOLUME: f32 = 0.45;
const ANVIL_STRIKE_HEARING_SCALE: f32 = 0.70;
const ANVIL_STRIKE_HEIGHT: f32 = 0.88;

#[derive(Resource)]
struct VillagerSounds {
    anvil_strikes: Vec<Handle<AudioSource>>,
}

#[derive(Component)]
struct VillagerAnimation {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    hammer: Option<AnimationNodeIndex>,
    player_entity: Option<Entity>,
    anvil_position: Option<Vec3>,
    hammering: bool,
    seconds_until_hammer: f32,
    pause_cycle: usize,
    strikes_played: usize,
    strike_cycle: usize,
}

pub struct VillagersPlugin;

impl Plugin for VillagersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_villager_sounds, spawn_villagers))
            .add_systems(
                Update,
                spawn_villagers
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(Update, drive_blacksmith_hammering);
    }
}

fn load_villager_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let anvil_strikes = ANVIL_STRIKE_SOUNDS
        .iter()
        .map(|path| asset_server.load(*path))
        .collect();
    commands.insert_resource(VillagerSounds { anvil_strikes });
}

fn model_path(kind: VillagerKind) -> &'static str {
    match kind {
        VillagerKind::Apothecary => "models/refuge/plague_apothecary.glb",
        VillagerKind::Blacksmith => "models/refuge/blacksmith.glb",
        VillagerKind::Nurse => "models/refuge/nurse.glb",
        VillagerKind::Scribe => "models/refuge/scribe_corvus.glb",
    }
}

fn spawn_villagers(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
) {
    let anvil = simulation
        .0
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Anvil)
        .map(|prop| prop.position);
    for villager in simulation.0.villagers() {
        let path = model_path(villager.kind);
        let idle_clip =
            asset_server.load(GltfAssetLabel::Animation(LOOP_CLIP_INDEX).from_asset(path));
        let mut graph = AnimationGraph::new();
        let idle = graph.add_clip(idle_clip, 1.0, graph.root);
        let hammer = match villager.kind {
            VillagerKind::Blacksmith => {
                let hammer_clip = asset_server
                    .load(GltfAssetLabel::Animation(HAMMER_CLIP_INDEX).from_asset(path));
                Some(graph.add_clip(hammer_clip, 1.0, graph.root))
            }
            VillagerKind::Apothecary | VillagerKind::Nurse | VillagerKind::Scribe => None,
        };
        let works_at_the_anvil = villager.kind == VillagerKind::Blacksmith;
        let work_yaw = anvil
            .filter(|_| works_at_the_anvil)
            .map(|target| {
                let delta = target - villager.position;
                delta.x.atan2(delta.z)
            })
            .unwrap_or(villager.yaw);
        let anvil_position = anvil
            .filter(|_| works_at_the_anvil)
            .map(|position| terrain.point_on_ground(position) + Vec3::Y * ANVIL_STRIKE_HEIGHT);
        commands
            .spawn((
                Name::new(format!("{:?}", villager.kind)),
                SessionEntity,
                VillagerAnimation {
                    graph: graphs.add(graph),
                    idle,
                    hammer,
                    player_entity: None,
                    anvil_position,
                    hammering: false,
                    seconds_until_hammer: FIRST_HAMMER_DELAY_SECONDS,
                    pause_cycle: 0,
                    strikes_played: 0,
                    strike_cycle: 0,
                },
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                Transform::from_translation(terrain.point_on_ground(villager.position))
                    .with_rotation(Quat::from_rotation_y(work_yaw)),
                Visibility::default(),
            ))
            .observe(play_idle);
    }
}

fn play_idle(
    ready: On<WorldInstanceReady>,
    mut villagers: Query<&mut VillagerAnimation>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut commands: Commands,
) {
    let root = ready.event_target();
    let Ok(mut villager) = villagers.get_mut(root) else {
        return;
    };
    for descendant in children.iter_descendants(root) {
        if let Ok(mut player) = players.get_mut(descendant) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, villager.idle, Duration::ZERO)
                .repeat();
            commands
                .entity(descendant)
                .insert((AnimationGraphHandle(villager.graph.clone()), transitions));
            villager.player_entity = Some(descendant);
        }
    }
}

fn drive_blacksmith_hammering(
    time: Res<Time>,
    mut commands: Commands,
    mixer: Res<AudioMixer>,
    sounds: Res<VillagerSounds>,
    mut strikes: MessageWriter<AnvilStruck>,
    mut villagers: Query<&mut VillagerAnimation>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let delta = time.delta_secs();
    for mut villager in &mut villagers {
        let Some(hammer_node) = villager.hammer else {
            continue;
        };
        let Some(player_entity) = villager.player_entity else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player_entity) else {
            continue;
        };

        if villager.hammering {
            if let Some(active) = player.animation(hammer_node) {
                let seek = active.seek_time();
                while villager.strikes_played < HAMMER_STRIKE_TIMES.len()
                    && seek >= HAMMER_STRIKE_TIMES[villager.strikes_played]
                {
                    villager.strikes_played += 1;
                    if let Some(position) = villager.anvil_position {
                        strikes.write(AnvilStruck { position });
                        let sound_index = villager.strike_cycle % sounds.anvil_strikes.len();
                        let speed_index = villager.strike_cycle % ANVIL_STRIKE_SPEEDS.len();
                        villager.strike_cycle += 1;
                        let settings = PlaybackSettings::DESPAWN
                            .with_spatial(true)
                            .with_spatial_scale(SpatialScale::new(ANVIL_STRIKE_HEARING_SCALE))
                            .with_speed(ANVIL_STRIKE_SPEEDS[speed_index]);
                        commands.spawn((
                            Name::new("AnvilStrike"),
                            SessionEntity,
                            mixer.mixed_sound(
                                sounds.anvil_strikes[sound_index].clone(),
                                SoundCategory::Ambience,
                                ANVIL_STRIKE_VOLUME,
                                settings,
                            ),
                            Transform::from_translation(position),
                        ));
                    }
                }
            }
            let finished = player
                .animation(hammer_node)
                .is_none_or(|active| active.is_finished());
            if finished {
                villager.hammering = false;
                villager.seconds_until_hammer =
                    HAMMER_IDLE_INTERVALS[villager.pause_cycle % HAMMER_IDLE_INTERVALS.len()];
                villager.pause_cycle += 1;
                transitions
                    .play(&mut player, villager.idle, IDLE_BLEND)
                    .repeat();
            }
        } else {
            villager.seconds_until_hammer -= delta;
            if villager.seconds_until_hammer <= 0.0 {
                villager.hammering = true;
                villager.strikes_played = 0;
                transitions.play(&mut player, hammer_node, HAMMER_BLEND);
            }
        }
    }
}
