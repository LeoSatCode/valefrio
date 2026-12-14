use bevy::ecs::system::SystemParam;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use valefrio_sim::{Gait, GroundVector, PlayerCommand};

use crate::inventory_ui::InventoryUiState;
use crate::pause_menu::pause_menu_closed;
use crate::simulation_bridge::{PendingCommands, SimulationSet, SimulationWorld};

const STICK_DEADZONE: f32 = 0.2;
const RUN_STICK_THRESHOLD: f32 = 0.85;

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AttackRequest>()
            .init_resource::<GuardHeld>()
            .init_resource::<InteractRequest>()
            .add_systems(
                Update,
                (buffer_attack_press, buffer_interact_press, read_guard_hold)
                    .run_if(pause_menu_closed),
            )
            .add_systems(
                FixedUpdate,
                (
                    gather_movement.run_if(pause_menu_closed),
                    gather_attack,
                    gather_interact,
                    gather_guard.run_if(pause_menu_closed),
                )
                    .in_set(SimulationSet::GatherCommands),
            );
    }
}

#[derive(Resource, Default)]
struct AttackRequest(Option<PlayerCommand>);

#[derive(Resource, Default)]
struct InteractRequest(bool);

#[derive(Resource, Default)]
struct GuardHeld(bool);

#[derive(SystemParam)]
struct UiPointer<'w, 's> {
    hover_map: Res<'w, HoverMap>,
    ui_nodes: Query<'w, 's, (), With<Node>>,
}

impl UiPointer<'_, '_> {
    fn is_over_ui(&self) -> bool {
        self.hover_map
            .get(&PointerId::Mouse)
            .is_some_and(|hits| hits.keys().any(|entity| self.ui_nodes.contains(*entity)))
    }
}

fn buffer_attack_press(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    ui_pointer: UiPointer,
    mut request: ResMut<AttackRequest>,
) {
    let over_ui = ui_pointer.is_over_ui();
    let heavy = keys.just_pressed(KeyCode::KeyL)
        || (!over_ui && mouse.just_pressed(MouseButton::Middle))
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::RightTrigger));
    let light = keys.just_pressed(KeyCode::KeyJ)
        || (!over_ui && mouse.just_pressed(MouseButton::Left))
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::West));
    if heavy {
        request.0 = Some(PlayerCommand::HeavyAttack);
    } else if light && request.0.is_none() {
        request.0 = Some(PlayerCommand::Attack);
    }
}

fn gather_attack(mut request: ResMut<AttackRequest>, mut pending: ResMut<PendingCommands>) {
    if let Some(command) = request.0.take() {
        pending.0.push(command);
    }
}

fn read_guard_hold(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    inventory_ui: Res<InventoryUiState>,
    simulation: Res<SimulationWorld>,
    ui_pointer: UiPointer,
    mut held: ResMut<GuardHeld>,
) {
    let ui_open = inventory_ui.any_open() || simulation.0.open_container_id().is_some();
    let mouse_guard = !ui_open && !ui_pointer.is_over_ui() && mouse.pressed(MouseButton::Right);
    held.0 = keys.pressed(KeyCode::KeyK)
        || mouse_guard
        || gamepads
            .iter()
            .any(|gamepad| gamepad.pressed(GamepadButton::LeftTrigger2));
}

fn gather_guard(held: Res<GuardHeld>, mut pending: ResMut<PendingCommands>) {
    if held.0 {
        pending.0.push(PlayerCommand::Guard);
    }
}

fn buffer_interact_press(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut request: ResMut<InteractRequest>,
) {
    let pressed = keys.just_pressed(KeyCode::KeyF)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::South));
    if pressed {
        request.0 = true;
    }
}

fn gather_interact(mut request: ResMut<InteractRequest>, mut pending: ResMut<PendingCommands>) {
    if std::mem::take(&mut request.0) {
        pending.0.push(PlayerCommand::Interact);
    }
}

fn gather_movement(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut pending: ResMut<PendingCommands>,
) {
    let (direction, gait) = gamepad_movement(&gamepads).unwrap_or_else(|| keyboard_movement(&keys));
    if direction != Vec2::ZERO {
        pending.0.push(PlayerCommand::Move {
            direction: GroundVector::new(direction.x, direction.y),
            gait,
        });
    }
}

fn keyboard_movement(keys: &ButtonInput<KeyCode>) -> (Vec2, Gait) {
    let gait = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        Gait::Run
    } else {
        Gait::Walk
    };
    (keyboard_direction(keys), gait)
}

fn gamepad_movement(gamepads: &Query<&Gamepad>) -> Option<(Vec2, Gait)> {
    gamepad_direction(gamepads).map(|direction| {
        let gait = if direction.length() >= RUN_STICK_THRESHOLD {
            Gait::Run
        } else {
            Gait::Walk
        };
        (direction, gait)
    })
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
