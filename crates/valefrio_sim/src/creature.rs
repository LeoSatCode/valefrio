use serde::{Deserialize, Serialize};

use crate::GroundVector;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CreatureId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CreatureKind {
    Lurker,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub id: CreatureId,
    pub kind: CreatureKind,
    pub position: GroundVector,
    pub facing: GroundVector,
}

impl Creature {
    pub fn new(id: CreatureId, kind: CreatureKind, position: GroundVector) -> Self {
        Self {
            id,
            kind,
            position,
            facing: GroundVector::new(0.0, 1.0),
        }
    }

    pub fn facing_toward(self, point: GroundVector) -> Self {
        let direction = (point - self.position).normalized();
        if direction.is_zero() {
            return self;
        }
        Self {
            facing: direction,
            ..self
        }
    }
}
