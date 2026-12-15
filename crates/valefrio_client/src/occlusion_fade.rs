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

struct FadedPart {
    entity: Entity,
    material: Handle<StandardMaterial>,
    opaque_mode: AlphaMode,
}

#[derive(Component)]
pub struct ModelOccluder {
    half_extents: Vec3,
    interior: Option<(Vec2, Vec2)>,
    mesh_names: Option<&'static [&'static str]>,
    hidden_alpha: f32,
    alpha: f32,
    parts: Vec<FadedPart>,
}

impl ModelOccluder {
    pub fn roof_cutaway(
        half_extents: Vec3,
        interior_min: Vec2,
        interior_max: Vec2,
        mesh_names: &'static [&'static str],
    ) -> Self {
        Self {
            half_extents,
            interior: Some((interior_min, interior_max)),
            mesh_names: Some(mesh_names),
            hidden_alpha: 0.0,
            alpha: 1.0,
            parts: Vec::new(),
        }
    }
}

pub fn own_occluder_materials(
    ready: On<WorldInstanceReady>,
    mut occluders: Query<&mut ModelOccluder>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let model = ready.event_target();
    let Ok(mut occluder) = occluders.get_mut(model) else {
        return;
    };
    let targets: Vec<Entity> = match occluder.mesh_names {
        Some(allowed) => children
            .iter_descendants(model)
            .filter(|&entity| {
                names
                    .get(entity)
                    .is_ok_and(|name| allowed.contains(&name.as_str()))
            })
            .flat_map(|named| std::iter::once(named).chain(children.iter_descendants(named)))
            .collect(),
        None => children.iter_descendants(model).collect(),
    };
    for descendant in targets {
        let Ok(mut mesh_material) = meshes.get_mut(descendant) else {
            continue;
        };
        let Some(original) = materials.get(&mesh_material.0).cloned() else {
            continue;
        };
        let opaque_mode = original.alpha_mode;
        let handle = materials.add(original);
        mesh_material.0 = handle.clone();
        occluder.parts.push(FadedPart {
            entity: descendant,
            material: handle,
            opaque_mode,
        });
    }
}

fn faded_alpha(hides_player: bool, hidden_alpha: f32, alpha: f32, blend: f32) -> f32 {
    let target = if hides_player { hidden_alpha } else { 1.0 };
    if (target - alpha).abs() < ALPHA_EPSILON {
        target
    } else {
        alpha + (target - alpha) * blend
    }
}

fn box_hides_player(eye: Vec3, feet: Vec3, center: Vec3, half_extents: Vec3) -> bool {
    let half = half_extents + Vec3::splat(SIGHT_MARGIN);
    SIGHT_HEIGHTS
        .iter()
        .any(|&height| segment_hits_box(eye, feet + Vec3::Y * height, center, half))
}

fn fade_model_occluders(
    time: Res<Time>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    players: Query<&GlobalTransform, With<PlayerAvatar>>,
    mut occluders: Query<(&GlobalTransform, &mut ModelOccluder)>,
    mut visibilities: Query<&mut Visibility>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(camera), Ok(player)) = (cameras.single(), players.single()) else {
        return;
    };
    let blend = 1.0 - (-FADE_SHARPNESS * time.delta_secs()).exp();
    for (transform, mut occluder) in &mut occluders {
        let center = transform.translation() + Vec3::Y * occluder.half_extents.y;
        let inside = occluder.interior.is_some_and(|(min, max)| {
            let local = transform
                .affine()
                .inverse()
                .transform_point3(player.translation());
            (min.x..=max.x).contains(&local.x) && (min.y..=max.y).contains(&local.z)
        });
        let hides_player = inside
            || box_hides_player(
                camera.translation(),
                player.translation(),
                center,
                occluder.half_extents,
            );
        let alpha = faded_alpha(hides_player, occluder.hidden_alpha, occluder.alpha, blend);
        if alpha == occluder.alpha {
            continue;
        }
        occluder.alpha = alpha;
        let visibility = if alpha <= ALPHA_EPSILON {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for part in &occluder.parts {
            if let Ok(mut part_visibility) = visibilities.get_mut(part.entity) {
                part_visibility.set_if_neq(visibility);
            }
            if let Some(mut material) = materials.get_mut(&part.material) {
                material.base_color.set_alpha(alpha);
                material.alpha_mode = if alpha < 1.0 {
                    AlphaMode::Blend
                } else {
                    part.opaque_mode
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
        let hides_player =
            box_hides_player(eye, feet, transform.translation(), occluder.half_extents);
        let alpha = faded_alpha(hides_player, FADED_ALPHA, occluder.alpha, blend);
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
