use serde::{Deserialize, Serialize};

use crate::{Collider, GroundVector, Obstacle};

pub const LURKER_BODY_RADIUS: f32 = 0.65;
pub const LURKER_BODY_FORWARD_OFFSET: f32 = 0.55;
pub const DESERTER_BODY_RADIUS: f32 = 0.35;
pub const DESERTER_WATCH_RANGE: f32 = 6.0;
pub const DESERTER_TURN_SPEED: f32 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CreatureId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CreatureKind {
    Lurker,
    Deserter,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub id: CreatureId,
    pub kind: CreatureKind,
    pub position: GroundVector,
    pub facing: GroundVector,
    pub hidden: bool,
}

impl CreatureKind {
    pub const fn body_radius(self) -> f32 {
        match self {
            Self::Lurker => LURKER_BODY_RADIUS,
            Self::Deserter => DESERTER_BODY_RADIUS,
        }
    }

    pub const fn body_forward_offset(self) -> f32 {
        match self {
            Self::Lurker => LURKER_BODY_FORWARD_OFFSET,
            Self::Deserter => 0.0,
        }
    }

    pub const fn watches_the_player(self) -> bool {
        matches!(self, Self::Deserter)
    }
}

impl Creature {
    pub fn new(id: CreatureId, kind: CreatureKind, position: GroundVector) -> Self {
        Self {
            id,
            kind,
            position,
            facing: GroundVector::new(0.0, 1.0),
            hidden: false,
        }
    }

    pub fn hidden(self) -> Self {
        Self {
            hidden: true,
            ..self
        }
    }

    pub fn obstacle(&self) -> Obstacle {
        Obstacle::new(
            self.position + self.facing * self.kind.body_forward_offset(),
            0.0,
            Collider::Circle {
                radius: self.kind.body_radius(),
            },
        )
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

    pub fn turned_toward(self, point: GroundVector, max_angle: f32) -> Self {
        let direction = (point - self.position).normalized();
        if direction.is_zero() {
            return self;
        }
        let current = self.facing.z.atan2(self.facing.x);
        let target = direction.z.atan2(direction.x);
        let difference = (target - current + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        if difference.abs() <= max_angle {
            return Self {
                facing: direction,
                ..self
            };
        }
        let angle = current + max_angle.copysign(difference);
        Self {
            facing: GroundVector::new(angle.cos(), angle.sin()),
            ..self
        }
    }
}
