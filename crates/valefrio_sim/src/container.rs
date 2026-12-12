use serde::{Deserialize, Serialize};

use crate::{Collider, GroundVector, Inventory, Obstacle};

pub const CHEST_CAPACITY: usize = 16;
pub const LOOT_BAG_CAPACITY: usize = 8;
pub const CONTAINER_INTERACT_RANGE: f32 = 1.8;
pub const CONTAINER_UNLOCK_TICKS: u32 = 60;
pub const CHEST_LID_OPEN_TICKS: u32 = 30;
pub const CHEST_HALF_EXTENTS: GroundVector = GroundVector::new(0.55, 0.36);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContainerId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContainerKind {
    Chest,
    LootBag,
    Stash,
}

impl ContainerKind {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Chest => "Baú",
            Self::LootBag => "Sacola de Saque",
            Self::Stash => "Baú de Guarda",
        }
    }

    pub const fn lid_open_ticks(self) -> u32 {
        match self {
            Self::Chest => CHEST_LID_OPEN_TICKS,
            Self::LootBag | Self::Stash => 0,
        }
    }

    pub const fn collider(self) -> Option<Collider> {
        match self {
            Self::Chest | Self::Stash => Some(Collider::Box {
                half_extents: CHEST_HALF_EXTENTS,
            }),
            Self::LootBag => None,
        }
    }

    pub const fn default_capacity(self) -> usize {
        match self {
            Self::Chest | Self::Stash => CHEST_CAPACITY,
            Self::LootBag => LOOT_BAG_CAPACITY,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Container {
    pub id: ContainerId,
    pub kind: ContainerKind,
    pub position: GroundVector,
    pub yaw: f32,
    pub locked: bool,
    pub inventory: Inventory,
}

impl Container {
    pub fn new(id: ContainerId, kind: ContainerKind, position: GroundVector) -> Self {
        Self {
            id,
            kind,
            position,
            yaw: 0.0,
            locked: false,
            inventory: Inventory::new(kind.default_capacity()),
        }
    }

    pub fn with_lock(mut self) -> Self {
        self.locked = true;
        self
    }

    pub fn with_yaw(mut self, yaw: f32) -> Self {
        self.yaw = yaw;
        self
    }

    pub fn obstacle(&self) -> Option<Obstacle> {
        self.kind
            .collider()
            .map(|collider| Obstacle::new(self.position, self.yaw, collider))
    }
}
