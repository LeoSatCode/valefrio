use bevy::prelude::*;
use valefrio_sim::{GroundVector, PlayerCommand};

use crate::simulation_bridge::{PendingCommands, SimulationSet};

const STICK_DEADZONE: f32 = 0.2;

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AttackRequest>()
            .add_systems(Update, buffer_attack_press)
            .add_systems(
                FixedUpdate,
                (gather_movement, gather_attack).in_set(SimulationSet::GatherCommands),
            );
    }
}

/// Guarda o clique entre frames: `just_pressed` vive no `Update`, e o `FixedUpdate` pode não rodar naquele frame.
#[derive(Resource, Default)]
struct AttackRequest(bool);

fn buffer_attack_press(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    mut request: ResMut<AttackRequest>,
) {
    let pressed = keys.just_pressed(KeyCode::KeyJ)
        || mouse.just_pressed(MouseButton::Left)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::West));
    if pressed {
        request.0 = true;
    }
}

fn gather_attack(mut request: ResMut<AttackRequest>, mut pending: ResMut<PendingCommands>) {
    if std::mem::take(&mut request.0) {
        pending.0.push(PlayerCommand::Attack);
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
