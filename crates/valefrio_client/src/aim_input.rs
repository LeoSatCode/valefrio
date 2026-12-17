use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use valefrio_sim::{GroundVector, PlayerCommand};

use crate::follow_camera::FollowCamera;
use crate::pause_menu::pause_menu_closed;
use crate::post_processing::RetroScreen;
use crate::simulation_bridge::{PendingCommands, SimulationSet, SimulationWorld};
use crate::terrain::Terrain;

const AIM_PLANE_HEIGHT: f32 = 0.9;
const MIN_MOUSE_AIM_DISTANCE: f32 = 0.25;
const AIM_STICK_DEADZONE: f32 = 0.3;
const GAMEPAD_ACTIVITY_DEADZONE: f32 = 0.2;

pub struct AimInputPlugin;

impl Plugin for AimInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AimState>()
            .add_systems(
                Update,
                (track_aim_device, read_mouse_aim, read_stick_aim)
                    .chain()
                    .run_if(pause_menu_closed)
                    .run_if(not(resource_exists::<ScriptedAim>)),
            )
            .add_systems(
                FixedUpdate,
                gather_aim
                    .run_if(pause_menu_closed)
                    .run_if(not(resource_exists::<ScriptedAim>))
                    .in_set(SimulationSet::GatherCommands),
            );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum AimDevice {
    #[default]
    Mouse,
    Gamepad,
}

#[derive(Resource)]
pub struct ScriptedAim;

#[derive(Resource, Default)]
struct AimState {
    device: AimDevice,
    direction: Option<Vec2>,
}

fn track_aim_device(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    mut aim: ResMut<AimState>,
) {
    let gamepad_active = gamepads.iter().any(|gamepad| {
        gamepad.left_stick().length() > GAMEPAD_ACTIVITY_DEADZONE
            || gamepad.right_stick().length() > GAMEPAD_ACTIVITY_DEADZONE
            || gamepad.get_just_pressed().next().is_some()
    });
    let mouse_active =
        mouse_motion.delta != Vec2::ZERO || mouse.get_just_pressed().next().is_some();
    if mouse_active {
        aim.device = AimDevice::Mouse;
    } else if gamepad_active {
        aim.device = AimDevice::Gamepad;
    }
}

fn read_mouse_aim(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<FollowCamera>>,
    screen: Res<RetroScreen>,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    mut aim: ResMut<AimState>,
) {
    if aim.device != AimDevice::Mouse {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let cursor = screen.window_point_to_screen(cursor, window.size());
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };
    let hero = simulation.0.player().position;
    let plane_origin = terrain.point_on_ground(hero) + Vec3::Y * AIM_PLANE_HEIGHT;
    let Some(distance) = ray.intersect_plane(plane_origin, InfinitePlane3d::new(Vec3::Y)) else {
        return;
    };
    let target = ray.get_point(distance);
    let direction = Vec2::new(target.x - hero.x, target.z - hero.z);
    if direction.length() >= MIN_MOUSE_AIM_DISTANCE {
        aim.direction = Some(direction);
    }
}

fn read_stick_aim(gamepads: Query<&Gamepad>, mut aim: ResMut<AimState>) {
    if aim.device != AimDevice::Gamepad {
        return;
    }
    aim.direction = gamepads
        .iter()
        .map(|gamepad| gamepad.right_stick())
        .find(|stick| stick.length() > AIM_STICK_DEADZONE)
        .map(|stick| Vec2::new(stick.x, -stick.y));
}

fn gather_aim(aim: Res<AimState>, mut pending: ResMut<PendingCommands>) {
    if let Some(direction) = aim.direction {
        pending.0.push(PlayerCommand::Aim {
            direction: GroundVector::new(direction.x, direction.y),
        });
    }
}
