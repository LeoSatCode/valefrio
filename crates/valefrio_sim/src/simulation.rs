use crate::{GroundVector, PlayerCommand, SimulationEvent};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
pub const PLAYER_MOVE_SPEED: f32 = 3.2;
/// Duração do golpe, igual à animação `attack` (55 frames a 30 fps). Sem cancelamento: é o compromisso do combate cadenciado.
pub const ATTACK_DURATION_TICKS: u32 = 110;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerState {
    pub position: GroundVector,
    pub facing: GroundVector,
    pub moving: bool,
    /// Ticks que faltam para o golpe atual terminar. Zero quando não está atacando.
    pub attack_ticks_left: u32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: GroundVector::ZERO,
            facing: GroundVector::new(0.0, 1.0),
            moving: false,
            attack_ticks_left: 0,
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
        if self.player.attack_ticks_left > 0 {
            self.player.attack_ticks_left -= 1;
            if self.player.attack_ticks_left == 0 {
                return vec![SimulationEvent::PlayerAttackFinished];
            }
            return Vec::new();
        }
        if commands.contains(&PlayerCommand::Attack) {
            if !direction.is_zero() {
                self.player.facing = direction.normalized();
            }
            self.player.moving = false;
            self.player.attack_ticks_left = ATTACK_DURATION_TICKS;
            return vec![SimulationEvent::PlayerAttacked {
                facing: self.player.facing,
            }];
        }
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
        .find_map(|command| match command {
            PlayerCommand::Move { direction } => Some(*direction),
            PlayerCommand::Attack => None,
        })
        .unwrap_or(GroundVector::ZERO)
        .clamped_to_unit_length()
}
