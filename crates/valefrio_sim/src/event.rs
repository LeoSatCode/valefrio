use serde::{Deserialize, Serialize};

use crate::{
    AttackError, ContainerId, ContainerKind, CreatureAction, CreatureId, CreatureKind,
    EquipmentError, EquipmentItem, EquipmentSlot, Gait, GroundVector, ItemKind, Striker, TriggerId,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SimulationEvent {
    PlayerMoved {
        position: GroundVector,
        facing: GroundVector,
        heading: GroundVector,
        gait: Gait,
    },
    PlayerTurned {
        facing: GroundVector,
    },
    PlayerStopped {
        position: GroundVector,
    },
    PlayerSittingDown {
        position: GroundVector,
        facing: GroundVector,
    },
    PlayerSatDown {
        position: GroundVector,
        facing: GroundVector,
    },
    PlayerStandingUp {
        position: GroundVector,
        facing: GroundVector,
    },
    PlayerStoodUp {
        position: GroundVector,
        facing: GroundVector,
    },
    PlayerAttacked {
        facing: GroundVector,
        weapon: ItemKind,
        heavy: bool,
    },
    PlayerAttackFinished,
    PlayerLunged {
        position: GroundVector,
    },
    PlayerGuardChanged {
        raised: bool,
    },
    PlayerBlocked {
        creature_id: CreatureId,
        weapon: Option<ItemKind>,
        position: GroundVector,
    },
    PlayerGuardBroken,
    RunningUnlocked,
    StaminaChanged {
        stamina: f32,
        exhausted: bool,
    },
    AttackRejected {
        reason: AttackError,
    },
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
        from: GroundVector,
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
    ContainerUnlocked {
        container_id: ContainerId,
    },
    ContainerOpening {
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
    TriggerFired {
        trigger_id: TriggerId,
    },
    CreatureAppeared {
        creature_id: CreatureId,
        kind: CreatureKind,
        position: GroundVector,
        facing: GroundVector,
        hidden: bool,
    },
    CreatureMoved {
        creature_id: CreatureId,
        position: GroundVector,
        facing: GroundVector,
        speed: f32,
    },
    CreatureVanished {
        creature_id: CreatureId,
    },
    CreatureSighted {
        creature_id: CreatureId,
    },
    CreatureLostFromSight {
        creature_id: CreatureId,
    },
    CreatureActionChanged {
        creature_id: CreatureId,
        action: CreatureAction,
    },
    CreatureStruck {
        creature_id: CreatureId,
        landed: bool,
    },
    WeaponHitBody {
        striker: Striker,
        weapon: ItemKind,
        position: GroundVector,
    },
    CreatureBlocked {
        creature_id: CreatureId,
        weapon: ItemKind,
        position: GroundVector,
    },
    CreatureDamaged {
        creature_id: CreatureId,
        amount: u32,
        health: u32,
    },
    CreatureDied {
        creature_id: CreatureId,
        position: GroundVector,
    },
    CreatureHealed {
        creature_id: CreatureId,
        amount: u32,
        health: u32,
    },
    PlayerGrabbed {
        creature_id: CreatureId,
        facing: GroundVector,
    },
    PlayerBitten {
        creature_id: CreatureId,
    },
    PlayerReleased,
    PlayerShoved {
        creature_id: CreatureId,
    },
    PlayerShoveFinished,
    PlayerDamaged {
        amount: u32,
        health: u32,
    },
    PlayerDied,
    PlayerRespawned {
        position: GroundVector,
        facing: GroundVector,
    },
    EquipmentActionRejected {
        reason: EquipmentError,
    },
}
