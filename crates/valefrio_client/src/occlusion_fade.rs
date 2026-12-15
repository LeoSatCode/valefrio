use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::arena::PlayerAvatar;

const FADED_ALPHA: f32 = 0.18;
const FADE_SHARPNESS: f32 = 10.0;
const SIGHT_HEIGHTS: [f32; 3] = [0.3, 1.0, 1.7];
const SIGHT_MARGIN: f32 = 0.05;
const ALPHA_EPSILON: f32 = 0.002;

pub struct OcclusionFadePlugin;

impl Plugin for OcclusionFadePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (fade_camera_occluders, fade_model_occluders).after(TransformSystems::Propagate),
        );
    }
}

#[derive(Component)]
pub struct CameraOccluder {
    half_extents: Vec3,
    alpha: f32,
}

impl CameraOccluder {
    pub fn new(half_extents: Vec3) -> Self {
        Self {
            half_extents,
            alpha: 1.0,
        }
    }
}

#[derive(Component)]
pub struct ModelOccluder {
    half_extents: Vec3,
    alpha: f32,
    materials: Vec<(Handle<StandardMaterial>, AlphaMode)>,
}

impl ModelOccluder {
    pub fn new(half_extents: Vec3) -> Self {
        Self {
            half_extents,
            alpha: 1.0,
            materials: Vec::new(),
        }
    }
}

pub fn own_occluder_materials(
    ready: On<WorldInstanceReady>,
    mut occluders: Query<&mut ModelOccluder>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let model = ready.event_target();
    let Ok(mut occluder) = occluders.get_mut(model) else {
        return;
    };
    for descendant in children.iter_descendants(model) {
        let Ok(mut mesh_material) = meshes.get_mut(descendant) else {
            continue;
        };
        let Some(original) = materials.get(&mesh_material.0).cloned() else {
            continue;
        };
        let opaque_mode = original.alpha_mode;
        let handle = materials.add(original);
        mesh_material.0 = handle.clone();
        occluder.materials.push((handle, opaque_mode));
    }
}

fn faded_alpha(
    eye: Vec3,
    feet: Vec3,
    center: Vec3,
    half_extents: Vec3,
    alpha: f32,
    blend: f32,
) -> f32 {
    let half = half_extents + Vec3::splat(SIGHT_MARGIN);
    let hides_player = SIGHT_HEIGHTS
        .iter()
        .any(|&height| segment_hits_box(eye, feet + Vec3::Y * height, center, half));
    let target = if hides_player { FADED_ALPHA } else { 1.0 };
    if (target - alpha).abs() < ALPHA_EPSILON {
        target
    } else {
        alpha + (target - alpha) * blend
    }
}

fn fade_model_occluders(
    time: Res<Time>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    players: Query<&GlobalTransform, With<PlayerAvatar>>,
    mut occluders: Query<(&GlobalTransform, &mut ModelOccluder)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(camera), Ok(player)) = (cameras.single(), players.single()) else {
        return;
    };
    let blend = 1.0 - (-FADE_SHARPNESS * time.delta_secs()).exp();
    for (transform, mut occluder) in &mut occluders {
        let center = transform.translation() + Vec3::Y * occluder.half_extents.y;
        let alpha = faded_alpha(
            camera.translation(),
            player.translation(),
            center,
            occluder.half_extents,
            occluder.alpha,
            blend,
        );
        if alpha == occluder.alpha {
            continue;
        }
        occluder.alpha = alpha;
        for (handle, opaque_mode) in &occluder.materials {
            if let Some(mut material) = materials.get_mut(handle) {
                material.base_color.set_alpha(alpha);
                material.alpha_mode = if alpha < 1.0 {
                    AlphaMode::Blend
                } else {
                    *opaque_mode
                };
            }
        }
    }
}

fn fade_camera_occluders(
    time: Res<Time>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    players: Query<&GlobalTransform, With<PlayerAvatar>>,
    mut occluders: Query<(
        &GlobalTransform,
        &mut CameraOccluder,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(camera), Ok(player)) = (cameras.single(), players.single()) else {
        return;
    };
    let eye = camera.translation();
    let feet = player.translation();
    let blend = 1.0 - (-FADE_SHARPNESS * time.delta_secs()).exp();
    for (transform, mut occluder, material) in &mut occluders {
        let alpha = faded_alpha(
            eye,
            feet,
            transform.translation(),
            occluder.half_extents,
            occluder.alpha,
            blend,
        );
        if alpha == occluder.alpha {
            continue;
        }
        occluder.alpha = alpha;
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color.set_alpha(alpha);
            material.alpha_mode = if alpha < 1.0 {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            };
        }
    }
}

fn segment_hits_box(start: Vec3, end: Vec3, center: Vec3, half: Vec3) -> bool {
    let direction = end - start;
    let low = center - half;
    let high = center + half;
    let mut entry = 0.0_f32;
    let mut exit = 1.0_f32;
    for axis in 0..3 {
        let origin = start[axis];
        let delta = direction[axis];
        if delta.abs() < f32::EPSILON {
            if origin < low[axis] || origin > high[axis] {
                return false;
            }
            continue;
        }
        let first = (low[axis] - origin) / delta;
        let second = (high[axis] - origin) / delta;
        entry = entry.max(first.min(second));
        exit = exit.min(first.max(second));
        if entry > exit {
            return false;
        }
    }
    true
}
