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
    PickupNearestItem,
    /// Tecla de interação: pega o item ou abre o contêiner mais próximo, o que estiver mais perto.
    Interact,
    OpenNearestContainer,
    CloseContainer,
    DepositToContainer {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
    WithdrawFromContainer {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
}
