use bevy::prelude::*;
use valefrio_sim::{GroundVector, SimulationEvent};

use crate::hero::{HeroModel, HeroPose, hero_model_bundle, prepare_hero_rig};
use crate::simulation_bridge::SimulationOutput;

const FLOOR_SIZE: f32 = 24.0;
const PILLAR_POSITIONS: [Vec3; 6] = [
    Vec3::new(-4.0, 1.5, -3.0),
    Vec3::new(4.0, 1.5, -3.0),
    Vec3::new(-4.0, 1.5, 4.0),
    Vec3::new(4.0, 1.5, 4.0),
    Vec3::new(0.0, 1.5, -8.0),
    Vec3::new(-8.0, 1.5, 0.5),
];
const PILLAR_SIZE: Vec3 = Vec3::new(1.0, 3.0, 1.0);
const TORCH_OFFSET: Vec3 = Vec3::new(0.3, 2.1, 0.3);
const TORCH_INTENSITY: f32 = 260_000.0;
const TORCH_RANGE: f32 = 11.0;
const TORCH_COLOR: Color = Color::srgb(1.0, 0.62, 0.3);

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.35, 0.4, 0.5),
            brightness: 40.0,
            ..default()
        })
        .add_systems(Startup, (spawn_room, spawn_player))
        .add_systems(Update, apply_player_moves);
    }
}

#[derive(Component)]
pub struct PlayerAvatar;

fn spawn_room(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.3, 0.28),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((
        Name::new("Floor"),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(FLOOR_SIZE, FLOOR_SIZE))),
        MeshMaterial3d(stone.clone()),
    ));
    let pillar_mesh = meshes.add(Cuboid::from_size(PILLAR_SIZE));
    for position in PILLAR_POSITIONS {
        commands.spawn((
            Name::new("Pillar"),
            Mesh3d(pillar_mesh.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(position),
        ));
    }
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("Player"),
            PlayerAvatar,
            Transform::default(),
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
    mut avatars: Query<(&mut Transform, &Children), With<PlayerAvatar>>,
    mut models: Query<&mut HeroModel>,
) {
    for SimulationOutput(event) in outputs.read() {
        for (mut transform, children) in &mut avatars {
            let pose = match *event {
                SimulationEvent::PlayerMoved { position, facing } => {
                    transform.translation = Vec3::new(position.x, 0.0, position.z);
                    transform.rotation = facing_rotation(facing);
                    HeroPose::Run
                }
                SimulationEvent::PlayerStopped { position } => {
                    transform.translation = Vec3::new(position.x, 0.0, position.z);
                    HeroPose::Idle
                }
                SimulationEvent::PlayerAttacked { facing } => {
                    transform.rotation = facing_rotation(facing);
                    HeroPose::Attack
                }
                SimulationEvent::PlayerAttackFinished => HeroPose::Idle,
            };
            for &child in children {
                if let Ok(mut model) = models.get_mut(child) {
                    model.wanted = pose;
                }
            }
        }
    }
}

fn facing_rotation(facing: GroundVector) -> Quat {
    Quat::from_rotation_y(facing.x.atan2(facing.z))
}
