use serde::{Deserialize, Serialize};

use crate::GroundVector;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SimulationEvent {
    PlayerMoved {
        position: GroundVector,
        facing: GroundVector,
    },
    /// Emitido uma vez, no primeiro tick sem comando de movimento depois de andar.
    PlayerStopped {
        position: GroundVector,
    },
    /// O golpe começou. O jogador fica preso nele até `PlayerAttackFinished`.
    PlayerAttacked {
        facing: GroundVector,
    },
    PlayerAttackFinished,
}
