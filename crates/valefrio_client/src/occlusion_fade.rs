use bevy::prelude::*;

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
            fade_camera_occluders.after(TransformSystems::Propagate),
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
        let center = transform.translation();
        let half = occluder.half_extents + Vec3::splat(SIGHT_MARGIN);
        let hides_player = SIGHT_HEIGHTS
            .iter()
            .any(|&height| segment_hits_box(eye, feet + Vec3::Y * height, center, half));
        let target = if hides_player { FADED_ALPHA } else { 1.0 };
        let alpha = if (target - occluder.alpha).abs() < ALPHA_EPSILON {
            target
        } else {
            occluder.alpha + (target - occluder.alpha) * blend
        };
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
