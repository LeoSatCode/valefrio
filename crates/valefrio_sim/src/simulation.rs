use crate::{
    CONTAINER_INTERACT_RANGE, Container, ContainerId, ContainerKind, EquipmentError, EquipmentItem,
    EquipmentSlot, GroundItem, GroundVector, Inventory, ItemInstanceId, ItemKind, Loadout,
    PlayerCommand, SimulationEvent,
};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
pub const PLAYER_MOVE_SPEED: f32 = 3.2;
/// Duração do golpe, igual à animação `attack` (55 frames a 30 fps). Sem cancelamento: é o compromisso do combate cadenciado.
pub const ATTACK_DURATION_TICKS: u32 = 110;
pub const PICKUP_RANGE: f32 = 1.5;
pub const DROP_DISTANCE: f32 = 0.65;

/// O que a tecla de interação alcançaria agora. Único lugar que decide o alvo:
/// `PlayerCommand::Interact` e o aviso `[F]` do cliente usam esta mesma resposta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InteractionTarget {
    GroundItem(GroundItem),
    Container(ContainerId),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    pub position: GroundVector,
    pub facing: GroundVector,
    pub moving: bool,
    /// Ticks que faltam para o golpe atual terminar. Zero quando não está atacando.
    pub attack_ticks_left: u32,
    pub inventory: Inventory,
    pub loadout: Loadout,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: GroundVector::ZERO,
            facing: GroundVector::new(0.0, 1.0),
            moving: false,
            attack_ticks_left: 0,
            inventory: Inventory::default(),
            loadout: Loadout::starter(),
        }
    }
}

#[derive(Debug)]
pub struct Simulation {
    player: PlayerState,
    ground_items: Vec<GroundItem>,
    containers: Vec<Container>,
    open_container: Option<ContainerId>,
}

impl Default for Simulation {
    fn default() -> Self {
        let mut chest = Container::new(
            ContainerId(1),
            ContainerKind::Chest,
            GroundVector::new(2.2, -1.6),
        );
        let _ = chest.inventory.add(EquipmentItem::new(
            ItemInstanceId(101),
            ItemKind::GreatSword,
            2,
        ));
        let _ = chest.inventory.add(EquipmentItem::new(
            ItemInstanceId(102),
            ItemKind::RustyTorso,
            2,
        ));

        let mut loot_bag = Container::new(
            ContainerId(2),
            ContainerKind::LootBag,
            GroundVector::new(-2.0, -1.4),
        );
        let _ = loot_bag.inventory.add(EquipmentItem::new(
            ItemInstanceId(103),
            ItemKind::RustyBoots,
            2,
        ));
        let _ = loot_bag.inventory.add(EquipmentItem::new(
            ItemInstanceId(104),
            ItemKind::OldPants,
            1,
        ));

        Self {
            player: PlayerState::default(),
            ground_items: Vec::new(),
            containers: vec![chest, loot_bag],
            open_container: None,
        }
    }
}

impl Simulation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn player(&self) -> &PlayerState {
        &self.player
    }

    pub fn player_mut(&mut self) -> &mut PlayerState {
        &mut self.player
    }

    pub fn ground_items(&self) -> &[GroundItem] {
        &self.ground_items
    }

    pub fn spawn_ground_item(&mut self, item: EquipmentItem, position: GroundVector) {
        self.ground_items.push(GroundItem { item, position });
    }

    pub fn nearest_ground_item_in_range(&self) -> Option<GroundItem> {
        self.nearest_ground_item_index_in_range()
            .map(|index| self.ground_items[index])
    }

    pub fn containers(&self) -> &[Container] {
        &self.containers
    }

    pub fn container(&self, id: ContainerId) -> Option<&Container> {
        self.containers.iter().find(|container| container.id == id)
    }

    pub fn open_container_id(&self) -> Option<ContainerId> {
        self.open_container
    }

    pub fn open_container(&self) -> Option<&Container> {
        self.open_container.and_then(|id| self.container(id))
    }

    pub fn spawn_container(&mut self, container: Container) {
        self.containers.push(container);
    }

    pub fn nearest_container_in_range(&self) -> Option<&Container> {
        self.nearest_container_index_in_range()
            .map(|index| &self.containers[index])
    }

    pub fn interaction_target(&self) -> Option<InteractionTarget> {
        let position = self.player.position;
        let item = self.nearest_ground_item_in_range();
        let container = self.nearest_container_in_range();
        match (item, container) {
            (Some(item), Some(container))
                if position.distance_to(container.position)
                    < position.distance_to(item.position) =>
            {
                Some(InteractionTarget::Container(container.id))
            }
            (Some(item), _) => Some(InteractionTarget::GroundItem(item)),
            (None, Some(container)) => Some(InteractionTarget::Container(container.id)),
            (None, None) => None,
        }
    }

    pub fn tick(&mut self, commands: &[PlayerCommand]) -> Vec<SimulationEvent> {
        let mut events = Vec::new();
        let direction = requested_direction(commands);
        if self.player.attack_ticks_left > 0 {
            for command in commands {
                if matches!(
                    command,
                    PlayerCommand::EquipItem { .. }
                        | PlayerCommand::UnequipSlot { .. }
                        | PlayerCommand::DropItem { .. }
                        | PlayerCommand::PickupNearestItem
                        | PlayerCommand::Interact
                        | PlayerCommand::OpenNearestContainer
                        | PlayerCommand::DepositToContainer { .. }
                        | PlayerCommand::WithdrawFromContainer { .. }
                ) {
                    events.push(SimulationEvent::EquipmentActionRejected {
                        reason: EquipmentError::PlayerBusy,
                    });
                }
            }
            self.player.attack_ticks_left -= 1;
            if self.player.attack_ticks_left == 0 {
                events.push(SimulationEvent::PlayerAttackFinished);
            }
            return events;
        }
        for command in commands {
            match *command {
                PlayerCommand::EquipItem { item_id } => {
                    events.push(self.equip_from_inventory(item_id));
                }
                PlayerCommand::UnequipSlot { slot } => {
                    events.push(self.unequip_to_inventory(slot));
                }
                PlayerCommand::DropItem { item_id } => {
                    events.push(self.drop_from_inventory(item_id));
                }
                PlayerCommand::PickupNearestItem => {
                    events.push(self.pickup_nearest_item());
                }
                PlayerCommand::OpenNearestContainer => {
                    self.open_or_toggle_nearest_container(&mut events);
                }
                PlayerCommand::Interact => {
                    self.interact_with_nearest(&mut events);
                }
                PlayerCommand::CloseContainer => {
                    if let Some(container_id) = self.open_container.take() {
                        events.push(SimulationEvent::ContainerClosed { container_id });
                    }
                }
                PlayerCommand::DepositToContainer {
                    container_id,
                    item_id,
                } => {
                    events.push(self.deposit_to_container(container_id, item_id));
                }
                PlayerCommand::WithdrawFromContainer {
                    container_id,
                    item_id,
                } => {
                    events.push(self.withdraw_from_container(container_id, item_id));
                }
                PlayerCommand::Move { .. } | PlayerCommand::Attack => {}
            }
        }
        if commands.contains(&PlayerCommand::Attack) {
            if !direction.is_zero() {
                self.player.facing = direction.normalized();
            }
            self.player.moving = false;
            self.player.attack_ticks_left = ATTACK_DURATION_TICKS;
            events.push(SimulationEvent::PlayerAttacked {
                facing: self.player.facing,
            });
            return events;
        }
        if direction.is_zero() {
            if !self.player.moving {
                return events;
            }
            self.player.moving = false;
            events.push(SimulationEvent::PlayerStopped {
                position: self.player.position,
            });
            return events;
        }
        self.player.moving = true;
        self.player.position =
            self.player.position + direction * (PLAYER_MOVE_SPEED * TICK_SECONDS);
        self.player.facing = direction.normalized();
        events.push(SimulationEvent::PlayerMoved {
            position: self.player.position,
            facing: self.player.facing,
        });
        if let Some(container_id) = self.open_container
            && self.is_container_open_and_in_range(container_id).is_none()
        {
            self.open_container = None;
            events.push(SimulationEvent::ContainerClosed { container_id });
        }
        events
    }

    fn equip_from_inventory(&mut self, item_id: ItemInstanceId) -> SimulationEvent {
        let Some(item) = self.player.inventory.remove(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            };
        };
        let slot = item.slot();
        let replaced = self.player.loadout.equip(item);
        if let Some(previous) = replaced {
            let _ = self.player.inventory.add(previous);
        }
        SimulationEvent::ItemEquipped {
            slot,
            item,
            replaced,
        }
    }

    fn unequip_to_inventory(&mut self, slot: EquipmentSlot) -> SimulationEvent {
        if self.player.loadout.equipped(slot).is_none() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            };
        }
        if self.player.inventory.is_full() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InventoryFull,
            };
        }
        let item = self
            .player
            .loadout
            .unequip(slot)
            .expect("checked non-empty slot above");
        self.player
            .inventory
            .add(item)
            .expect("checked non-full inventory above");
        SimulationEvent::SlotUnequipped { slot, item }
    }

    fn drop_from_inventory(&mut self, item_id: ItemInstanceId) -> SimulationEvent {
        let Some(item) = self.player.inventory.remove(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            };
        };
        let facing = if self.player.facing.is_zero() {
            GroundVector::new(0.0, 1.0)
        } else {
            self.player.facing.normalized()
        };
        let position = self.player.position + facing * DROP_DISTANCE;
        self.ground_items.push(GroundItem { item, position });
        SimulationEvent::ItemDropped { item, position }
    }

    fn pickup_nearest_item(&mut self) -> SimulationEvent {
        let Some(index) = self.nearest_ground_item_index_in_range() else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::NoItemInRange,
            };
        };
        if self.player.inventory.is_full() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InventoryFull,
            };
        }
        let ground_item = self.ground_items.swap_remove(index);
        self.player
            .inventory
            .add(ground_item.item)
            .expect("checked non-full inventory above");
        SimulationEvent::ItemPickedUp {
            item: ground_item.item,
            position: ground_item.position,
        }
    }

    fn interact_with_nearest(&mut self, events: &mut Vec<SimulationEvent>) {
        match self.interaction_target() {
            Some(InteractionTarget::Container(_)) => self.open_or_toggle_nearest_container(events),
            _ => events.push(self.pickup_nearest_item()),
        }
    }

    fn nearest_ground_item_index_in_range(&self) -> Option<usize> {
        self.ground_items
            .iter()
            .enumerate()
            .filter_map(|(index, ground_item)| {
                let distance = self.player.position.distance_to(ground_item.position);
                (distance <= PICKUP_RANGE).then_some((index, distance))
            })
            .min_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(index, _)| index)
    }

    fn nearest_container_index_in_range(&self) -> Option<usize> {
        self.containers
            .iter()
            .enumerate()
            .filter_map(|(index, container)| {
                let distance = self.player.position.distance_to(container.position);
                (distance <= CONTAINER_INTERACT_RANGE).then_some((index, distance))
            })
            .min_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(index, _)| index)
    }

    fn is_container_open_and_in_range(&self, container_id: ContainerId) -> Option<usize> {
        if self.open_container != Some(container_id) {
            return None;
        }
        let index = self
            .containers
            .iter()
            .position(|container| container.id == container_id)?;
        let distance = self
            .player
            .position
            .distance_to(self.containers[index].position);
        (distance <= CONTAINER_INTERACT_RANGE).then_some(index)
    }

    fn open_or_toggle_nearest_container(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some(index) = self.nearest_container_index_in_range() else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::NoContainerInRange,
            });
            return;
        };
        let container_id = self.containers[index].id;
        let kind = self.containers[index].kind;
        if self.open_container == Some(container_id) {
            self.open_container = None;
            events.push(SimulationEvent::ContainerClosed { container_id });
            return;
        }
        if let Some(previous) = self.open_container.take() {
            events.push(SimulationEvent::ContainerClosed {
                container_id: previous,
            });
        }
        self.open_container = Some(container_id);
        events.push(SimulationEvent::ContainerOpened { container_id, kind });
    }

    fn deposit_to_container(
        &mut self,
        container_id: ContainerId,
        item_id: ItemInstanceId,
    ) -> SimulationEvent {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            };
        };
        if self.player.inventory.find(item_id).is_none() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            };
        }
        if self.containers[index].inventory.is_full() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerFull,
            };
        }
        let item = self
            .player
            .inventory
            .remove(item_id)
            .expect("checked item presence above");
        self.containers[index]
            .inventory
            .add(item)
            .expect("checked non-full container above");
        SimulationEvent::ItemDeposited { container_id, item }
    }

    fn withdraw_from_container(
        &mut self,
        container_id: ContainerId,
        item_id: ItemInstanceId,
    ) -> SimulationEvent {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            };
        };
        if self.player.inventory.is_full() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InventoryFull,
            };
        }
        let Some(item) = self.containers[index].inventory.remove(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInContainer,
            };
        };
        self.player
            .inventory
            .add(item)
            .expect("checked non-full inventory above");
        SimulationEvent::ItemWithdrawn { container_id, item }
    }
}

fn requested_direction(commands: &[PlayerCommand]) -> GroundVector {
    commands
        .iter()
        .rev()
        .find_map(|command| match command {
            PlayerCommand::Move { direction } => Some(*direction),
            PlayerCommand::Attack
            | PlayerCommand::EquipItem { .. }
            | PlayerCommand::UnequipSlot { .. }
            | PlayerCommand::DropItem { .. }
            | PlayerCommand::PickupNearestItem
            | PlayerCommand::Interact
            | PlayerCommand::OpenNearestContainer
            | PlayerCommand::CloseContainer
            | PlayerCommand::DepositToContainer { .. }
            | PlayerCommand::WithdrawFromContainer { .. } => None,
        })
        .unwrap_or(GroundVector::ZERO)
        .clamped_to_unit_length()
}
