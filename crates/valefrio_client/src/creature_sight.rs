use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::creatures::CreatureModel;
use crate::simulation_bridge::SimulationWorld;

const FADE_SECONDS: f32 = 0.3;

pub struct CreatureSightPlugin;

impl Plugin for CreatureSightPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (follow_sight, fade_creatures).chain());
    }
}

#[derive(Component)]
pub struct SightFade {
    alpha: f32,
    in_sight: bool,
    materials: Vec<FadedMaterial>,
    dirty: bool,
}

impl SightFade {
    pub fn out_of_sight() -> Self {
        Self {
            alpha: 0.0,
            in_sight: false,
            materials: Vec::new(),
            dirty: true,
        }
    }
}

struct FadedMaterial {
    handle: Handle<StandardMaterial>,
    opaque_mode: AlphaMode,
}

#[derive(Component)]
pub struct SightGlow {
    pub intensity: f32,
}

pub fn own_fade_materials(
    ready: On<WorldInstanceReady>,
    mut fades: Query<&mut SightFade>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let creature = ready.event_target();
    let Ok(mut fade) = fades.get_mut(creature) else {
        return;
    };
    for descendant in children.iter_descendants(creature) {
        let Ok(mut mesh_material) = meshes.get_mut(descendant) else {
            continue;
        };
        let Some(original) = materials.get(&mesh_material.0).cloned() else {
            continue;
        };
        let opaque_mode = original.alpha_mode;
        let handle = materials.add(original);
        mesh_material.0 = handle.clone();
        fade.materials.push(FadedMaterial {
            handle,
            opaque_mode,
        });
    }
    fade.dirty = true;
}

fn follow_sight(
    simulation: Res<SimulationWorld>,
    mut creatures: Query<(&CreatureModel, &mut SightFade)>,
) {
    for (creature, mut fade) in &mut creatures {
        if simulation.0.creature(creature.id).is_some() {
            let in_sight = simulation.0.creature_in_sight(creature.id);
            if fade.in_sight != in_sight {
                fade.in_sight = in_sight;
            }
        }
    }
}

fn fade_creatures(
    time: Res<Time>,
    mut creatures: Query<(Entity, &mut SightFade, &mut Visibility)>,
    children: Query<&Children>,
    mut glows: Query<(&SightGlow, &mut PointLight)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let step = time.delta_secs() / FADE_SECONDS;
    for (entity, mut fade, mut visibility) in &mut creatures {
        let target = if fade.in_sight { 1.0 } else { 0.0 };
        let alpha = if fade.alpha < target {
            (fade.alpha + step).min(target)
        } else {
            (fade.alpha - step).max(target)
        };
        if alpha == fade.alpha && !fade.dirty {
            continue;
        }
        fade.alpha = alpha;
        fade.dirty = false;
        let wanted_visibility = if alpha > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted_visibility);
        for faded in &fade.materials {
            if let Some(mut material) = materials.get_mut(&faded.handle) {
                material.base_color.set_alpha(alpha);
                material.alpha_mode = if alpha < 1.0 {
                    AlphaMode::Blend
                } else {
                    faded.opaque_mode
                };
            }
        }
        for descendant in children.iter_descendants(entity) {
            if let Ok((glow, mut light)) = glows.get_mut(descendant) {
                light.intensity = glow.intensity * alpha;
            }
        }
    }
}
