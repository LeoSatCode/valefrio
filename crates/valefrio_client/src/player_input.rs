use bevy::prelude::*;
use valefrio_sim::{GroundVector, PlayerCommand};

use crate::simulation_bridge::{PendingCommands, SimulationSet};

const STICK_DEADZONE: f32 = 0.2;

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            gather_movement.in_set(SimulationSet::GatherCommands),
        );
    }
}

fn gather_movement(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut pending: ResMut<PendingCommands>,
) {
    let direction = gamepad_direction(&gamepads).unwrap_or_else(|| keyboard_direction(&keys));
    if direction != Vec2::ZERO {
        pending.0.push(PlayerCommand::Move {
            direction: GroundVector::new(direction.x, direction.y),
        });
    }
}

fn keyboard_direction(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let axis = |negative: [KeyCode; 2], positive: [KeyCode; 2]| {
        let pressed = |pair: [KeyCode; 2]| keys.any_pressed(pair);
        f32::from(u8::from(pressed(positive))) - f32::from(u8::from(pressed(negative)))
    };
    Vec2::new(
        axis(
            [KeyCode::KeyA, KeyCode::ArrowLeft],
            [KeyCode::KeyD, KeyCode::ArrowRight],
        ),
        axis(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
    )
}

fn gamepad_direction(gamepads: &Query<&Gamepad>) -> Option<Vec2> {
    gamepads
        .iter()
        .map(|gamepad| gamepad.left_stick())
        .find(|stick| stick.length() > STICK_DEADZONE)
        .map(|stick| Vec2::new(stick.x, -stick.y))
}
