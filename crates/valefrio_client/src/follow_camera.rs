use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::arena::PlayerAvatar;
use crate::refuge_art::is_outdoor;
use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 5.5, 4.5);
const FOCUS_HEIGHT: f32 = 0.9;
const FOLLOW_SMOOTHING: f32 = 6.0;
const SNAP_DISTANCE: f32 = 6.0;
const DUNGEON_FOG_COLOR: Color = Color::srgb(0.01, 0.01, 0.015);
const DUNGEON_FOG_DENSITY: f32 = 0.07;
const OUTDOOR_FOG_COLOR: Color = Color::srgb(0.04, 0.055, 0.09);
const OUTDOOR_FOG_DENSITY: f32 = 0.016;

pub struct FollowCameraPlugin;

impl Plugin for FollowCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                apply_camera_atmosphere
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(
                PostUpdate,
                follow_player.before(TransformSystems::Propagate),
            );
    }
}

#[derive(Component)]
pub struct FollowCamera;

fn atmosphere_for(outdoor: bool) -> (Color, f32) {
    if outdoor {
        (OUTDOOR_FOG_COLOR, OUTDOOR_FOG_DENSITY)
    } else {
        (DUNGEON_FOG_COLOR, DUNGEON_FOG_DENSITY)
    }
}

fn spawn_camera(mut commands: Commands, simulation: Res<SimulationWorld>) {
    let (fog_color, fog_density) = atmosphere_for(is_outdoor(&simulation.0));
    commands.spawn((
        Name::new("FollowCamera"),
        FollowCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(fog_color),
            ..default()
        },
        DistanceFog {
            color: fog_color,
            falloff: FogFalloff::ExponentialSquared {
                density: fog_density,
            },
            ..default()
        },
        Transform::from_translation(CAMERA_OFFSET + Vec3::Y * FOCUS_HEIGHT)
            .looking_at(Vec3::Y * FOCUS_HEIGHT, Vec3::Y),
    ));
}

fn apply_camera_atmosphere(
    simulation: Res<SimulationWorld>,
    mut cameras: Query<(&mut Camera, &mut DistanceFog), With<FollowCamera>>,
) {
    let (fog_color, fog_density) = atmosphere_for(is_outdoor(&simulation.0));
    for (mut camera, mut fog) in &mut cameras {
        camera.clear_color = ClearColorConfig::Custom(fog_color);
        fog.color = fog_color;
        fog.falloff = FogFalloff::ExponentialSquared {
            density: fog_density,
        };
    }
}

fn follow_player(
    time: Res<Time>,
    players: Query<&Transform, (With<PlayerAvatar>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let focus = player.translation.with_y(FOCUS_HEIGHT);
    let blend = 1.0 - (-FOLLOW_SMOOTHING * time.delta_secs()).exp();
    for mut camera in &mut cameras {
        let wanted = focus + CAMERA_OFFSET;
        let eye = if camera.translation.distance(wanted) > SNAP_DISTANCE {
            wanted
        } else {
            camera.translation.lerp(wanted, blend)
        };
        *camera = Transform::from_translation(eye).looking_at(eye - CAMERA_OFFSET, Vec3::Y);
    }
}
