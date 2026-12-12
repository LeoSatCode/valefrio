use bevy::prelude::*;
use valefrio_sim::{
    Collider, Gait, GroundVector, SimulationEvent, SurfaceKind, SurfacePatch, WALL_CELL_SIZE,
};

use crate::hero::{HeroModel, HeroPose, hero_model_bundle, prepare_hero_rig};
use crate::occlusion_fade::CameraOccluder;
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};

const PILLAR_HEIGHT: f32 = 3.0;
const WALL_HEIGHT: f32 = 2.5;
const WALL_COLOR: Color = Color::srgb(0.22, 0.2, 0.19);
const PLANK_WIDTH: f32 = 0.3;
const PLANK_GAP: f32 = 0.02;
const PLANK_THICKNESS: f32 = 0.03;
const PLANK_COLORS: [Color; 2] = [Color::srgb(0.36, 0.24, 0.14), Color::srgb(0.3, 0.2, 0.12)];
const STONE_COLOR: Color = Color::srgb(0.32, 0.3, 0.28);
const CRACK_COLOR: Color = Color::srgb(0.005, 0.004, 0.004);
const CRACK_DEPTH: f32 = 0.04;
const CRACK_SURFACE_OFFSET: f32 = 0.02;
const CRACK_SHARDS: [(f32, f32, f32, f32, f32); 4] = [
    (0.0, 0.55, 0.5, 1.1, 0.0),
    (0.08, 1.25, 0.32, 0.5, 0.25),
    (-0.06, 1.6, 0.18, 0.4, -0.3),
    (0.04, 0.12, 0.7, 0.24, 0.0),
];
const TORCH_OFFSET: Vec3 = Vec3::new(0.3, 2.1, 0.3);
const TORCH_INTENSITY: f32 = 260_000.0;
const TORCH_RANGE: f32 = 11.0;
const TORCH_COLOR: Color = Color::srgb(1.0, 0.62, 0.3);
const TURN_SHARPNESS: f32 = 24.0;
const MAX_TURN_SPEED_RADIANS_PER_SECOND: f32 = 11.0;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.35, 0.4, 0.5),
            brightness: 40.0,
            ..default()
        })
        .add_systems(Startup, (spawn_room, spawn_player))
        .add_systems(FixedUpdate, apply_player_moves.after(SimulationSet::Step))
        .add_systems(
            Update,
            (interpolate_player_transform, turn_player_toward_facing),
        );
    }
}

#[derive(Component)]
pub struct PlayerAvatar;

#[derive(Component)]
struct TargetFacing(Quat);

#[derive(Component, Default)]
struct InterpolatedPosition {
    previous: Vec3,
    current: Vec3,
}

fn spawn_room(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    simulation: Res<SimulationWorld>,
) {
    let stone = materials.add(rough_material(STONE_COLOR));
    for patch in simulation.0.surface_patches() {
        spawn_surface_patch(&mut commands, &mut meshes, &mut materials, patch);
    }
    for area in simulation.0.layout().areas() {
        let size = area.max - area.min;
        let center = area.center();
        commands.spawn((
            Name::new("Floor"),
            Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.z))),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(center.x, 0.0, center.z),
        ));
    }
    let wall_mesh = meshes.add(Cuboid::new(WALL_CELL_SIZE, WALL_HEIGHT, WALL_CELL_SIZE));
    let wall_half_extents = Vec3::new(WALL_CELL_SIZE, WALL_HEIGHT, WALL_CELL_SIZE) * 0.5;
    for wall in simulation.0.layout().walls() {
        commands.spawn((
            Name::new("Wall"),
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(materials.add(rough_material(WALL_COLOR))),
            Transform::from_xyz(wall.position.x, WALL_HEIGHT * 0.5, wall.position.z),
            CameraOccluder::new(wall_half_extents),
        ));
    }
    let crack_material = materials.add(StandardMaterial {
        base_color: CRACK_COLOR,
        unlit: true,
        ..default()
    });
    for crack in simulation.0.wall_cracks() {
        let face = crack.position + crack.facing * CRACK_SURFACE_OFFSET;
        let rotation = facing_rotation(crack.facing);
        for (sideways, height, width, tall, tilt) in CRACK_SHARDS {
            let offset = rotation * Vec3::new(sideways, height, 0.0);
            commands.spawn((
                Name::new("WallCrack"),
                Mesh3d(meshes.add(Cuboid::new(width, tall, CRACK_DEPTH))),
                MeshMaterial3d(crack_material.clone()),
                Transform::from_translation(Vec3::new(face.x, 0.0, face.z) + offset)
                    .with_rotation(rotation * Quat::from_rotation_z(tilt)),
            ));
        }
    }
    for obstacle in simulation.0.obstacles() {
        let (mesh, footprint) = match obstacle.collider {
            Collider::Box { half_extents } => (
                meshes.add(Cuboid::new(
                    half_extents.x * 2.0,
                    PILLAR_HEIGHT,
                    half_extents.z * 2.0,
                )),
                half_extents,
            ),
            Collider::Circle { radius } => (
                meshes.add(Cylinder::new(radius, PILLAR_HEIGHT)),
                GroundVector::new(radius, radius),
            ),
        };
        commands.spawn((
            Name::new("Pillar"),
            Mesh3d(mesh),
            MeshMaterial3d(materials.add(rough_material(STONE_COLOR))),
            CameraOccluder::new(Vec3::new(footprint.x, PILLAR_HEIGHT * 0.5, footprint.z)),
            Transform::from_xyz(
                obstacle.position.x,
                PILLAR_HEIGHT * 0.5,
                obstacle.position.z,
            )
            .with_rotation(Quat::from_rotation_y(obstacle.yaw)),
        ));
    }
}

fn rough_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.95,
        ..default()
    }
}

fn spawn_surface_patch(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    patch: &SurfacePatch,
) {
    let width = patch.max.x - patch.min.x;
    let depth = patch.max.z - patch.min.z;
    let colors: &[Color] = match patch.kind {
        SurfaceKind::Stone => &[STONE_COLOR],
        SurfaceKind::Wood => &PLANK_COLORS,
    };
    let strip_width = match patch.kind {
        SurfaceKind::Stone => width,
        SurfaceKind::Wood => PLANK_WIDTH,
    };
    let strip_count = (width / strip_width).floor().max(1.0) as usize;
    let strip_width = width / strip_count as f32;
    let gap = if strip_count > 1 { PLANK_GAP } else { 0.0 };
    let strip_mesh = meshes.add(Cuboid::new(strip_width - gap, PLANK_THICKNESS, depth));
    let strip_materials: Vec<_> = colors
        .iter()
        .map(|&color| materials.add(rough_material(color)))
        .collect();
    for index in 0..strip_count {
        let x = patch.min.x + strip_width * (index as f32 + 0.5);
        commands.spawn((
            Name::new("SurfacePatch"),
            Mesh3d(strip_mesh.clone()),
            MeshMaterial3d(strip_materials[index % strip_materials.len()].clone()),
            Transform::from_xyz(x, PLANK_THICKNESS * 0.5, patch.min.z + depth * 0.5),
        ));
    }
}

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
) {
    let start = simulation.0.player().position;
    let initial = Vec3::new(start.x, 0.0, start.z);
    let initial_rotation = facing_rotation(simulation.0.player().facing);
    commands
        .spawn((
            Name::new("Player"),
            PlayerAvatar,
            InterpolatedPosition {
                previous: initial,
                current: initial,
            },
            TargetFacing(initial_rotation),
            Transform::from_translation(initial).with_rotation(initial_rotation),
            Visibility::default(),
        ))
        .with_children(|player| {
            player
                .spawn(hero_model_bundle(&asset_server))
                .observe(prepare_hero_rig);
            player.spawn((
                Name::new("Torch"),
                PointLight {
                    color: TORCH_COLOR,
                    intensity: TORCH_INTENSITY,
                    range: TORCH_RANGE,
                    shadow_maps_enabled: true,
                    ..default()
                },
                Transform::from_translation(TORCH_OFFSET),
            ));
        });
}

fn apply_player_moves(
    mut outputs: MessageReader<SimulationOutput>,
    mut avatars: Query<
        (&mut InterpolatedPosition, &mut TargetFacing, &Children),
        With<PlayerAvatar>,
    >,
    mut models: Query<&mut HeroModel>,
) {
    for (mut interp, _, _) in &mut avatars {
        interp.previous = interp.current;
    }
    for SimulationOutput(event) in outputs.read() {
        for (mut interp, mut target_facing, children) in &mut avatars {
            let pose = match *event {
                SimulationEvent::PlayerMoved {
                    position,
                    facing,
                    gait,
                } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    match gait {
                        Gait::Walk => HeroPose::Walk,
                        Gait::Run => HeroPose::Run,
                    }
                }
                SimulationEvent::PlayerStopped { position } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    HeroPose::Idle
                }
                SimulationEvent::PlayerAttacked { facing, .. } => {
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::Attack
                }
                SimulationEvent::PlayerAttackFinished => HeroPose::Idle,
                SimulationEvent::AttackRejected { .. } => continue,
                SimulationEvent::ItemEquipped { .. }
                | SimulationEvent::SlotUnequipped { .. }
                | SimulationEvent::ItemDropped { .. }
                | SimulationEvent::ItemPickedUp { .. }
                | SimulationEvent::ContainerOpened { .. }
                | SimulationEvent::ContainerClosed { .. }
                | SimulationEvent::ContainerUnlocked { .. }
                | SimulationEvent::ContainerOpening { .. }
                | SimulationEvent::ItemDeposited { .. }
                | SimulationEvent::ItemWithdrawn { .. }
                | SimulationEvent::InventorySlotMoved { .. }
                | SimulationEvent::ContainerSlotMoved { .. }
                | SimulationEvent::InventorySorted
                | SimulationEvent::EquipmentActionRejected { .. }
                | SimulationEvent::TriggerFired { .. }
                | SimulationEvent::RunningUnlocked
                | SimulationEvent::StaminaChanged { .. }
                | SimulationEvent::CreatureAppeared { .. }
                | SimulationEvent::CreatureMoved { .. }
                | SimulationEvent::CreatureVanished { .. } => continue,
            };
            for &child in children {
                if let Ok(mut model) = models.get_mut(child) {
                    model.wanted = pose;
                }
            }
        }
    }
}

fn interpolate_player_transform(
    fixed_time: Res<Time<Fixed>>,
    mut avatars: Query<(&InterpolatedPosition, &mut Transform), With<PlayerAvatar>>,
) {
    let alpha = fixed_time.overstep_fraction();
    for (interp, mut transform) in &mut avatars {
        transform.translation = interp.previous.lerp(interp.current, alpha);
    }
}

fn turn_player_toward_facing(
    time: Res<Time>,
    mut avatars: Query<(&TargetFacing, &mut Transform), With<PlayerAvatar>>,
) {
    let delta = time.delta_secs();
    let blend = 1.0 - (-TURN_SHARPNESS * delta).exp();
    let max_step = MAX_TURN_SPEED_RADIANS_PER_SECOND * delta;
    for (target, mut transform) in &mut avatars {
        let remaining = transform.rotation.angle_between(target.0);
        let step = (remaining * blend).min(max_step);
        transform.rotation = transform.rotation.rotate_towards(target.0, step);
    }
}

pub fn facing_rotation(facing: GroundVector) -> Quat {
    Quat::from_rotation_y(facing.x.atan2(facing.z))
}
