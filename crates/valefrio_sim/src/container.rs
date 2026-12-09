use serde::{Deserialize, Serialize};

use crate::{GroundVector, Inventory};

pub const CHEST_CAPACITY: usize = 16;
pub const LOOT_BAG_CAPACITY: usize = 8;
pub const CONTAINER_INTERACT_RANGE: f32 = 1.8;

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
    pub inventory: Inventory,
}

impl Container {
    pub fn new(id: ContainerId, kind: ContainerKind, position: GroundVector) -> Self {
        Self {
            id,
            kind,
            position,
            inventory: Inventory::new(kind.default_capacity()),
        }
    }
}
