use serde::{Deserialize, Serialize};

use crate::{ContainerId, Creature, CreatureId, GroundVector};

pub const LURKER_DASH_SPEED: f32 = 3.6;
pub const LURKER_PROWL_SPEED: f32 = 1.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TriggerId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WallCrack {
    pub position: GroundVector,
    pub facing: GroundVector,
}

impl WallCrack {
    pub const fn new(position: GroundVector, facing: GroundVector) -> Self {
        Self { position, facing }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TriggerAction {
    CreatureDash {
        creature: Creature,
        route: Vec<GroundVector>,
        speed: f32,
    },
    UnlockRunning,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TriggerCondition {
    PlayerEnters {
        min: GroundVector,
        max: GroundVector,
    },
    ContainerOpening {
        container_id: ContainerId,
    },
}

impl TriggerCondition {
    pub fn player_enters(corner: GroundVector, opposite_corner: GroundVector) -> Self {
        Self::PlayerEnters {
            min: GroundVector::new(
                corner.x.min(opposite_corner.x),
                corner.z.min(opposite_corner.z),
            ),
            max: GroundVector::new(
                corner.x.max(opposite_corner.x),
                corner.z.max(opposite_corner.z),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trigger {
    pub id: TriggerId,
    pub condition: TriggerCondition,
    pub action: TriggerAction,
    pub fired: bool,
}

impl Trigger {
    pub fn new(id: TriggerId, condition: TriggerCondition, action: TriggerAction) -> Self {
        Self {
            id,
            condition,
            action,
            fired: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CreatureDash {
    pub creature_id: CreatureId,
    pub route: Vec<GroundVector>,
    pub next_waypoint: usize,
    pub speed: f32,
}
