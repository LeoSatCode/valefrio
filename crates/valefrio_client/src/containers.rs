use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{
    CHEST_LID_OPEN_TICKS, CONTAINER_UNLOCK_TICKS, Container, ContainerId, ContainerKind,
    SimulationEvent, TICK_SECONDS,
};

use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::refuge_art::is_outdoor;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};
use crate::terrain::Terrain;

const CHEST_MODEL: &str = "models/containers/chest.glb";
const CHEST_LID_NODE: &str = "chest_lid";
const CHEST_LOCK_NODE: &str = "chest_lock";
const LID_OPEN_ANGLE: f32 = -1.85;
const LID_CLOSE_SECONDS: f32 = 0.35;
const LOCK_SHAKE_SHARE: f32 = 0.6;
const LOCK_SHAKE_ANGLE: f32 = 0.28;
const LOCK_SHAKE_FREQUENCY: f32 = 38.0;
const LOCK_FALL_FORWARD: f32 = 0.22;
const LOCK_FALL_SIDEWAYS: f32 = 0.08;
const LOCK_RESTING_HEIGHT: f32 = 0.03;
const CHEST_GROUND_LIFT: f32 = 0.04;
const LOCK_RATTLE_SOUND: &str = "audio/containers/chest_lock_rattle.ogg";
const LOCK_DROP_SOUND: &str = "audio/containers/chest_lock_drop.ogg";
const LID_OPEN_SOUND: &str = "audio/containers/chest_lid_open.ogg";
const LID_CLOSE_SOUND: &str = "audio/containers/chest_lid_close.ogg";
const LOCK_RATTLE_VOLUME: f32 = 0.7;
const LOCK_DROP_VOLUME: f32 = 0.16;
const LID_OPEN_VOLUME: f32 = 0.75;
const LID_CLOSE_VOLUME: f32 = 0.36;
const LOOT_BAG_OPEN_SOUND: &str = "audio/containers/loot_bag_open.ogg";
const LOOT_BAG_CLOSE_SOUND: &str = "audio/containers/loot_bag_close.ogg";
const LOOT_BAG_SOUND_VOLUME: f32 = 0.8;
const LOCK_RESTING_SPIN: f32 = 0.6;

pub struct ContainersPlugin;

impl Plugin for ContainersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                load_chest_sounds,
                load_loot_bag_sounds,
                spawn_container_placeholders,
            ),
        )
        .add_systems(
            Update,
            spawn_container_placeholders
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        )
        .add_systems(
            Update,
            (
                (start_chest_animations, animate_chests).chain(),
                play_loot_bag_sounds,
            ),
        );
    }
}

#[derive(Resource)]
struct ChestSounds {
    lock_rattle: ChestSound,
    lock_drop: ChestSound,
    lid_open: ChestSound,
    lid_close: ChestSound,
}

struct ChestSound {
    handle: Handle<AudioSource>,
    volume: f32,
}

impl ChestSound {
    fn play(&self, commands: &mut Commands, mixer: &AudioMixer) {
        commands.spawn(mixer.mixed_sound(
            self.handle.clone(),
            SoundCategory::Effects,
            self.volume,
            PlaybackSettings::DESPAWN,
        ));
    }
}

fn load_chest_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let sound = |path: &'static str, volume: f32| ChestSound {
        handle: asset_server.load(path),
        volume,
    };
    commands.insert_resource(ChestSounds {
        lock_rattle: sound(LOCK_RATTLE_SOUND, LOCK_RATTLE_VOLUME),
        lock_drop: sound(LOCK_DROP_SOUND, LOCK_DROP_VOLUME),
        lid_open: sound(LID_OPEN_SOUND, LID_OPEN_VOLUME),
        lid_close: sound(LID_CLOSE_SOUND, LID_CLOSE_VOLUME),
    });
}

#[derive(Resource)]
struct LootBagSounds {
    open: Handle<AudioSource>,
    close: Handle<AudioSource>,
}

fn load_loot_bag_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(LootBagSounds {
        open: asset_server.load(LOOT_BAG_OPEN_SOUND),
        close: asset_server.load(LOOT_BAG_CLOSE_SOUND),
    });
}

fn play_loot_bag_sounds(
    mut commands: Commands,
    sounds: Res<LootBagSounds>,
    mixer: Res<AudioMixer>,
    simulation: Res<SimulationWorld>,
    mut outputs: MessageReader<SimulationOutput>,
) {
    for SimulationOutput(event) in outputs.read() {
        let sound = match *event {
            SimulationEvent::ContainerOpened {
                kind: ContainerKind::LootBag,
                ..
            } => &sounds.open,
            SimulationEvent::ContainerClosed { container_id }
                if simulation
                    .0
                    .container(container_id)
                    .is_some_and(|container| container.kind == ContainerKind::LootBag) =>
            {
                &sounds.close
            }
            _ => continue,
        };
        commands.spawn(mixer.mixed_sound(
            sound.clone(),
            SoundCategory::Effects,
            LOOT_BAG_SOUND_VOLUME,
            PlaybackSettings::DESPAWN,
        ));
    }
}

#[derive(Component)]
struct ChestVisual {
    container_id: ContainerId,
    lid: Option<Entity>,
    lock: Option<Entity>,
    lock_rest: Transform,
    lid_rest: Quat,
    lid_motion: Motion,
    lock_motion: LockMotion,
    locked_at_spawn: bool,
}

#[derive(Clone, Copy)]
struct Motion {
    from: f32,
    to: f32,
    elapsed: f32,
    duration: f32,
}

impl Motion {
    const CLOSED: Motion = Motion {
        from: 0.0,
        to: 0.0,
        elapsed: 0.0,
        duration: 1.0,
    };

    fn current(&self) -> f32 {
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        let eased = progress * progress * (3.0 - 2.0 * progress);
        self.from + (self.to - self.from) * eased
    }

    fn retarget(&mut self, to: f32, duration: f32) {
        self.from = self.current();
        self.to = to;
        self.elapsed = 0.0;
        self.duration = duration;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum LockMotion {
    Hanging,
    Dropping { elapsed: f32 },
    Fallen,
}

struct ContainerMaterials {
    wood: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    leather: Handle<StandardMaterial>,
    rope: Handle<StandardMaterial>,
}

fn spawn_container_placeholders(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let palette = ContainerMaterials {
        wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.15, 0.09),
            perceptual_roughness: 0.92,
            ..default()
        }),
        iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.22, 0.24),
            perceptual_roughness: 0.85,
            ..default()
        }),
        leather: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.21, 0.13),
            perceptual_roughness: 0.95,
            ..default()
        }),
        rope: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.37, 0.24),
            perceptual_roughness: 0.96,
            ..default()
        }),
    };

    for container in simulation.0.containers() {
        spawn_container_mesh(
            &mut commands,
            &asset_server,
            &mut meshes,
            &palette,
            &terrain,
            container,
        );
    }
}

fn spawn_container_mesh(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    palette: &ContainerMaterials,
    terrain: &Terrain,
    container: &Container,
) {
    let lift = match container.kind {
        ContainerKind::Chest => CHEST_GROUND_LIFT,
        ContainerKind::LootBag | ContainerKind::Stash => 0.0,
    };
    let position = terrain.point_on_ground(container.position) + Vec3::Y * lift;
    let yaw = container.yaw;
    let root = commands
        .spawn((
            Name::new(container.kind.display_name()),
            SessionEntity,
            Transform::from_translation(position).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
        ))
        .id();

    match container.kind {
        ContainerKind::Chest => {
            commands
                .entity(root)
                .insert((
                    ChestVisual {
                        container_id: container.id,
                        lid: None,
                        lock: None,
                        lock_rest: Transform::IDENTITY,
                        lid_rest: Quat::IDENTITY,
                        lid_motion: Motion::CLOSED,
                        lock_motion: LockMotion::Hanging,
                        locked_at_spawn: container.locked,
                    },
                    WorldAssetRoot(
                        asset_server.load(GltfAssetLabel::Scene(0).from_asset(CHEST_MODEL)),
                    ),
                ))
                .observe(find_chest_parts);
        }
        ContainerKind::Stash => {
            spawn_chest_parts(commands, root, meshes, palette);
        }
        ContainerKind::LootBag => {
            spawn_loot_bag_parts(commands, root, meshes, palette);
        }
    }
}

fn spawn_chest_parts(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    palette: &ContainerMaterials,
) {
    let base = meshes.add(Cuboid::new(0.95, 0.42, 0.62));
    let lid = meshes.add(Cuboid::new(0.98, 0.14, 0.65));
    let band = meshes.add(Cuboid::new(0.08, 0.58, 0.67));
    let clasp = meshes.add(Cuboid::new(0.14, 0.16, 0.05));

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Mesh3d(base),
            MeshMaterial3d(palette.wood.clone()),
            Transform::from_xyz(0.0, 0.21, 0.0),
        ));
        parent.spawn((
            Mesh3d(lid),
            MeshMaterial3d(palette.wood.clone()),
            Transform::from_xyz(0.0, 0.49, 0.0),
        ));
        for x in [-0.34, 0.34] {
            parent.spawn((
                Mesh3d(band.clone()),
                MeshMaterial3d(palette.iron.clone()),
                Transform::from_xyz(x, 0.29, 0.0),
            ));
        }
        parent.spawn((
            Mesh3d(clasp),
            MeshMaterial3d(palette.iron.clone()),
            Transform::from_xyz(0.0, 0.41, 0.32),
        ));
    });
}

fn spawn_loot_bag_parts(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    palette: &ContainerMaterials,
) {
    let body = meshes.add(Sphere::new(0.28));
    let knot = meshes.add(Cylinder::new(0.09, 0.07));
    let flare = meshes.add(Cylinder::new(0.14, 0.11));

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Mesh3d(body),
            MeshMaterial3d(palette.leather.clone()),
            Transform::from_xyz(0.0, 0.2, 0.0).with_scale(Vec3::new(1.1, 0.72, 1.0)),
        ));
        parent.spawn((
            Mesh3d(knot),
            MeshMaterial3d(palette.rope.clone()),
            Transform::from_xyz(0.0, 0.38, 0.0),
        ));
        parent.spawn((
            Mesh3d(flare),
            MeshMaterial3d(palette.leather.clone()),
            Transform::from_xyz(0.0, 0.45, 0.0),
        ));
    });
}

fn find_chest_parts(
    ready: On<WorldInstanceReady>,
    simulation: Res<SimulationWorld>,
    mut chests: Query<&mut ChestVisual>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
    mut visibilities: Query<&mut Visibility>,
) {
    let chest_entity = ready.event_target();
    let Ok(mut chest) = chests.get_mut(chest_entity) else {
        return;
    };
    for descendant in children.iter_descendants(chest_entity) {
        let Ok(name) = names.get(descendant) else {
            continue;
        };
        match name.as_str() {
            CHEST_LID_NODE => chest.lid = Some(descendant),
            CHEST_LOCK_NODE => chest.lock = Some(descendant),
            _ => {}
        }
    }
    if let Some(lid) = chest.lid
        && let Ok(transform) = transforms.get(lid)
    {
        chest.lid_rest = transform.rotation;
    }
    if let Some(lock) = chest.lock
        && let Ok(mut transform) = transforms.get_mut(lock)
    {
        chest.lock_rest = *transform;
        if !chest.locked_at_spawn {
            chest.lock_motion = LockMotion::Fallen;
            if is_outdoor(&simulation.0) {
                if let Ok(mut visibility) = visibilities.get_mut(lock) {
                    *visibility = Visibility::Hidden;
                }
            } else {
                *transform = fallen_lock_transform(&chest.lock_rest);
            }
        }
    }
}

fn start_chest_animations(
    mut commands: Commands,
    sounds: Res<ChestSounds>,
    mixer: Res<AudioMixer>,
    mut outputs: MessageReader<SimulationOutput>,
    mut chests: Query<&mut ChestVisual>,
) {
    for SimulationOutput(event) in outputs.read() {
        let (container_id, change, sound): (ContainerId, fn(&mut ChestVisual), &ChestSound) =
            match *event {
                SimulationEvent::ContainerUnlocked { container_id } => {
                    (container_id, drop_lock, &sounds.lock_rattle)
                }
                SimulationEvent::ContainerOpening { container_id } => {
                    (container_id, open_lid, &sounds.lid_open)
                }
                SimulationEvent::ContainerClosed { container_id } => {
                    (container_id, close_lid, &sounds.lid_close)
                }
                _ => continue,
            };
        for mut chest in &mut chests {
            if chest.container_id == container_id {
                change(&mut chest);
                sound.play(&mut commands, &mixer);
            }
        }
    }
}

fn drop_lock(chest: &mut ChestVisual) {
    if chest.lock_motion == LockMotion::Hanging {
        chest.lock_motion = LockMotion::Dropping { elapsed: 0.0 };
    }
}

fn open_lid(chest: &mut ChestVisual) {
    chest
        .lid_motion
        .retarget(LID_OPEN_ANGLE, CHEST_LID_OPEN_TICKS as f32 * TICK_SECONDS);
}

fn close_lid(chest: &mut ChestVisual) {
    chest.lid_motion.retarget(0.0, LID_CLOSE_SECONDS);
}

fn animate_chests(
    mut commands: Commands,
    sounds: Res<ChestSounds>,
    mixer: Res<AudioMixer>,
    time: Res<Time>,
    mut chests: Query<&mut ChestVisual>,
    mut transforms: Query<&mut Transform>,
) {
    let delta = time.delta_secs();
    for mut chest in &mut chests {
        chest.lid_motion.elapsed += delta;
        if let Some(lid) = chest.lid
            && let Ok(mut transform) = transforms.get_mut(lid)
        {
            transform.rotation = chest.lid_rest * Quat::from_rotation_x(chest.lid_motion.current());
        }
        let LockMotion::Dropping { elapsed } = chest.lock_motion else {
            continue;
        };
        let elapsed = elapsed + delta;
        let unlock_seconds = CONTAINER_UNLOCK_TICKS as f32 * TICK_SECONDS;
        chest.lock_motion = if elapsed >= unlock_seconds {
            sounds.lock_drop.play(&mut commands, &mixer);
            LockMotion::Fallen
        } else {
            LockMotion::Dropping { elapsed }
        };
        let Some(lock) = chest.lock else {
            continue;
        };
        let Ok(mut transform) = transforms.get_mut(lock) else {
            continue;
        };
        *transform = dropping_lock_transform(&chest.lock_rest, elapsed / unlock_seconds);
    }
}

fn dropping_lock_transform(rest: &Transform, progress: f32) -> Transform {
    if progress < LOCK_SHAKE_SHARE {
        let shake = progress / LOCK_SHAKE_SHARE;
        let swing = (shake * LOCK_SHAKE_FREQUENCY).sin() * LOCK_SHAKE_ANGLE * shake;
        return Transform {
            rotation: rest.rotation * Quat::from_rotation_z(swing),
            ..*rest
        };
    }
    let fall = ((progress - LOCK_SHAKE_SHARE) / (1.0 - LOCK_SHAKE_SHARE)).min(1.0);
    let fallen = fallen_lock_transform(rest);
    let mut translation = rest.translation.lerp(fallen.translation, fall);
    translation.y = rest.translation.y + (fallen.translation.y - rest.translation.y) * fall * fall;
    Transform {
        translation,
        rotation: rest.rotation.slerp(fallen.rotation, fall),
        scale: rest.scale,
    }
}

fn fallen_lock_transform(rest: &Transform) -> Transform {
    Transform {
        translation: Vec3::new(
            rest.translation.x + LOCK_FALL_SIDEWAYS,
            LOCK_RESTING_HEIGHT - CHEST_GROUND_LIFT,
            rest.translation.z + LOCK_FALL_FORWARD,
        ),
        rotation: Quat::from_rotation_y(LOCK_RESTING_SPIN)
            * Quat::from_rotation_x(-FRAC_PI_2)
            * rest.rotation,
        scale: rest.scale,
    }
}
