use bevy::prelude::*;
use valefrio_sim::{Container, ContainerKind};

use crate::simulation_bridge::SimulationWorld;

pub struct ContainersPlugin;

impl Plugin for ContainersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_container_placeholders);
    }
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
        spawn_container_mesh(&mut commands, &mut meshes, &palette, container);
    }
}

fn spawn_container_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &ContainerMaterials,
    container: &Container,
) {
    let position = Vec3::new(container.position.x, 0.0, container.position.z);
    let yaw = match container.kind {
        ContainerKind::Chest | ContainerKind::Stash => -0.45,
        ContainerKind::LootBag => 0.35,
    };
    let root = commands
        .spawn((
            Name::new(container.kind.display_name()),
            Transform::from_translation(position).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
        ))
        .id();

    match container.kind {
        ContainerKind::Chest | ContainerKind::Stash => {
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
