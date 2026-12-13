use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::arena::PlayerAvatar;

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 5.5, 4.5);
const FOCUS_HEIGHT: f32 = 0.9;
const FOLLOW_SMOOTHING: f32 = 6.0;
const SNAP_DISTANCE: f32 = 6.0;
const FOG_COLOR: Color = Color::srgb(0.01, 0.01, 0.015);
const FOG_DENSITY: f32 = 0.04;

pub struct FollowCameraPlugin;

impl Plugin for FollowCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera).add_systems(
            PostUpdate,
            follow_player.before(TransformSystems::Propagate),
        );
    }
}

#[derive(Component)]
pub struct FollowCamera;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("FollowCamera"),
        FollowCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(FOG_COLOR),
            ..default()
        },
        DistanceFog {
            color: FOG_COLOR,
            falloff: FogFalloff::ExponentialSquared {
                density: FOG_DENSITY,
            },
            ..default()
        },
        Transform::from_translation(CAMERA_OFFSET + Vec3::Y * FOCUS_HEIGHT)
            .looking_at(Vec3::Y * FOCUS_HEIGHT, Vec3::Y),
    ));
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
