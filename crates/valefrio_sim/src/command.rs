use serde::{Deserialize, Serialize};

use crate::{ContainerId, EquipmentSlot, GroundVector, ItemInstanceId};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PlayerCommand {
    Move {
        direction: GroundVector,
    },
    /// Golpe com a arma. Ignorado enquanto outro golpe está em andamento.
    Attack,
    EquipItem {
        item_id: ItemInstanceId,
    },
    UnequipSlot {
        slot: EquipmentSlot,
    },
    DropItem {
        item_id: ItemInstanceId,
    },
    DropEquipped {
        slot: EquipmentSlot,
    },
    PickupNearestItem,
    /// Tecla de interação: pega o item ou abre o contêiner mais próximo, o que estiver mais perto.
    Interact,
    OpenNearestContainer,
    CloseContainer,
    DepositToContainer {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
    DepositEquippedToContainer {
        container_id: ContainerId,
        slot: EquipmentSlot,
    },
    WithdrawFromContainer {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
    EquipFromContainer {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
    MoveInventorySlot {
        from: usize,
        to: usize,
    },
    MoveContainerSlot {
        container_id: ContainerId,
        from: usize,
        to: usize,
    },
    DepositToContainerSlot {
        container_id: ContainerId,
        item_id: ItemInstanceId,
        target_slot: usize,
    },
    WithdrawFromContainerSlot {
        container_id: ContainerId,
        item_id: ItemInstanceId,
        target_slot: usize,
    },
    UnequipToSlot {
        slot: EquipmentSlot,
        target_slot: usize,
    },
    DepositEquippedToContainerSlot {
        container_id: ContainerId,
        slot: EquipmentSlot,
        target_slot: usize,
    },
    SortInventory,
}
