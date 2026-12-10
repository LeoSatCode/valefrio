use serde::{Deserialize, Serialize};

use crate::{
    ContainerId, ContainerKind, EquipmentError, EquipmentItem, EquipmentSlot, GroundVector,
};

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
    ItemEquipped {
        slot: EquipmentSlot,
        item: EquipmentItem,
        replaced: Option<EquipmentItem>,
    },
    SlotUnequipped {
        slot: EquipmentSlot,
        item: EquipmentItem,
    },
    ItemDropped {
        item: EquipmentItem,
        position: GroundVector,
    },
    ItemPickedUp {
        item: EquipmentItem,
        position: GroundVector,
    },
    ContainerOpened {
        container_id: ContainerId,
        kind: ContainerKind,
    },
    ContainerClosed {
        container_id: ContainerId,
    },
    ItemDeposited {
        container_id: ContainerId,
        item: EquipmentItem,
    },
    ItemWithdrawn {
        container_id: ContainerId,
        item: EquipmentItem,
    },
    InventorySlotMoved {
        from: usize,
        to: usize,
    },
    ContainerSlotMoved {
        container_id: ContainerId,
        from: usize,
        to: usize,
    },
    InventorySorted,
    EquipmentActionRejected {
        reason: EquipmentError,
    },
}
