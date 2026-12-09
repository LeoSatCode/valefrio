use crate::{GroundVector, PlayerCommand, SimulationEvent};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
pub const PLAYER_MOVE_SPEED: f32 = 3.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerState {
    pub position: GroundVector,
    pub facing: GroundVector,
    pub moving: bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: GroundVector::ZERO,
            facing: GroundVector::new(0.0, 1.0),
            moving: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct Simulation {
    player: PlayerState,
}

impl Simulation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn player(&self) -> &PlayerState {
        &self.player
    }

    pub fn tick(&mut self, commands: &[PlayerCommand]) -> Vec<SimulationEvent> {
        let direction = requested_direction(commands);
        if direction.is_zero() {
            if !self.player.moving {
                return Vec::new();
            }
            self.player.moving = false;
            return vec![SimulationEvent::PlayerStopped {
                position: self.player.position,
            }];
        }
        self.player.moving = true;
        self.player.position =
            self.player.position + direction * (PLAYER_MOVE_SPEED * TICK_SECONDS);
        self.player.facing = direction.normalized();
        vec![SimulationEvent::PlayerMoved {
            position: self.player.position,
            facing: self.player.facing,
        }]
    }
}

fn requested_direction(commands: &[PlayerCommand]) -> GroundVector {
    commands
        .iter()
        .rev()
        .map(|command| match command {
            PlayerCommand::Move { direction } => *direction,
        })
        .next()
        .unwrap_or(GroundVector::ZERO)
        .clamped_to_unit_length()
}
