use serde::{Deserialize, Serialize};

use crate::GroundVector;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PlayerCommand {
    Move {
        direction: GroundVector,
    },
    /// Golpe com a arma. Ignorado enquanto outro golpe está em andamento.
    Attack,
}
