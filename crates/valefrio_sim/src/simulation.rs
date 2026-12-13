use serde::{Deserialize, Serialize};

use crate::trigger::CreatureDash;
use crate::{
    CONTAINER_INTERACT_RANGE, CONTAINER_UNLOCK_TICKS, Collider, Container, ContainerId,
    ContainerKind, Creature, CreatureId, CreatureKind, DESERTER_TURN_SPEED, DESERTER_WATCH_RANGE,
    DungeonLayout, EquipmentError, EquipmentItem, EquipmentSlot, GroundItem, GroundVector,
    Inventory, ItemInstanceId, ItemKind, LURKER_DASH_SPEED, LURKER_PROWL_SPEED, Loadout, Obstacle,
    PlayerCommand, SimulationEvent, Stamina, SurfaceKind, SurfacePatch, Trigger, TriggerAction,
    TriggerCondition, TriggerId, WallCrack,
};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
pub const PLAYER_WALK_SPEED: f32 = 1.6;
pub const PLAYER_RUN_SPEED: f32 = 3.2;
pub const ATTACK_DURATION_TICKS: u32 = 110;
pub const PICKUP_RANGE: f32 = 1.5;
pub const DROP_DISTANCE: f32 = 0.65;
pub const PLAYER_RADIUS: f32 = 0.3;
pub const PILLAR_HALF_EXTENTS: GroundVector = GroundVector::new(0.5, 0.5);
const COLLISION_PASSES: usize = 4;
const COLLISION_REACH: f32 = 2.5;
const HALL_CHEST_POSITION: GroundVector = GroundVector::new(7.0, 1.0);
const HALL_CHEST_YAW: f32 = std::f32::consts::FRAC_PI_2;
const HALL_DESERTER_POSITION: GroundVector = GroundVector::new(-5.0, -6.0);
const HALL_ENTRANCE: GroundVector = GroundVector::new(10.0, 1.0);
const MIDDLE_ROOM_CRACK: WallCrack =
    WallCrack::new(GroundVector::new(25.0, 1.0), GroundVector::new(-1.0, 0.0));
const HALL_CRACK: WallCrack =
    WallCrack::new(GroundVector::new(10.0, -2.5), GroundVector::new(-1.0, 0.0));
const LURKER_CROSSING_TRIGGER: [GroundVector; 2] =
    [GroundVector::new(21.0, 7.0), GroundVector::new(23.0, 8.5)];
const LURKER_CROSSING_ROUTE: [GroundVector; 5] = [
    GroundVector::new(25.4, 1.0),
    GroundVector::new(11.0, 1.0),
    GroundVector::new(9.3, -0.5),
    GroundVector::new(9.4, -2.5),
    GroundVector::new(10.6, -2.5),
];
const LURKER_PROWL_ROUTE: [GroundVector; 9] = [
    GroundVector::new(10.6, -2.5),
    GroundVector::new(9.4, -2.5),
    GroundVector::new(8.0, -4.5),
    GroundVector::new(4.5, -3.0),
    GroundVector::new(3.0, 1.0),
    GroundVector::new(4.5, 5.0),
    GroundVector::new(8.0, 5.5),
    GroundVector::new(5.0, 6.0),
    GroundVector::new(0.0, 4.0),
];
const TEST_LEVEL_PILLARS: [GroundVector; 9] = [
    GroundVector::new(-4.0, -3.0),
    GroundVector::new(4.0, -3.0),
    GroundVector::new(-4.0, 4.0),
    GroundVector::new(4.0, 4.0),
    GroundVector::new(0.0, -8.0),
    GroundVector::new(-8.0, 0.5),
    GroundVector::new(19.5, -1.5),
    GroundVector::new(23.5, 2.5),
    GroundVector::new(19.5, 16.5),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gait {
    #[default]
    Walk,
    Run,
}

impl Gait {
    pub fn speed(self) -> f32 {
        match self {
            Gait::Walk => PLAYER_WALK_SPEED,
            Gait::Run => PLAYER_RUN_SPEED,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackError {
    NoWeaponEquipped,
}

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
    pub gait: Gait,
    pub running_unlocked: bool,
    pub stamina: Stamina,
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
            gait: Gait::Walk,
            running_unlocked: false,
            stamina: Stamina::default(),
            attack_ticks_left: 0,
            inventory: Inventory::default(),
            loadout: Loadout::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ContainerOpening {
    container_id: ContainerId,
    unlock_ticks_left: u32,
    lid_ticks_left: u32,
}

#[derive(Debug)]
pub struct Simulation {
    player: PlayerState,
    ground_items: Vec<GroundItem>,
    containers: Vec<Container>,
    open_container: Option<ContainerId>,
    opening: Option<ContainerOpening>,
    surfaces: Vec<SurfacePatch>,
    creatures: Vec<Creature>,
    obstacles: Vec<Obstacle>,
    layout: DungeonLayout,
    wall_cracks: Vec<WallCrack>,
    triggers: Vec<Trigger>,
    dashes: Vec<CreatureDash>,
}

impl Default for Simulation {
    fn default() -> Self {
        let mut chest = Container::new(ContainerId(1), ContainerKind::Chest, HALL_CHEST_POSITION);
        for item in Loadout::starter_kit() {
            let _ = chest.inventory.add(item);
        }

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

        let layout = DungeonLayout::test_level();
        Self {
            player: PlayerState {
                position: layout.player_start(),
                facing: GroundVector::new(0.0, -1.0),
                ..PlayerState::default()
            },
            ground_items: Vec::new(),
            containers: vec![
                chest.with_lock().with_yaw(HALL_CHEST_YAW),
                loot_bag.with_yaw(0.35),
            ],
            open_container: None,
            opening: None,
            surfaces: vec![SurfacePatch::new(
                SurfaceKind::Wood,
                GroundVector::new(2.5, -0.5),
                GroundVector::new(5.5, 2.5),
            )],
            creatures: vec![hall_deserter()],
            wall_cracks: vec![MIDDLE_ROOM_CRACK, HALL_CRACK],
            triggers: vec![lurker_crossing(), running_unlock(), lurker_prowl()],
            dashes: Vec::new(),
            layout,
            obstacles: TEST_LEVEL_PILLARS
                .iter()
                .map(|&position| {
                    Obstacle::new(
                        position,
                        0.0,
                        Collider::Box {
                            half_extents: PILLAR_HALF_EXTENTS,
                        },
                    )
                })
                .collect(),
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

    pub fn surface_patches(&self) -> &[SurfacePatch] {
        &self.surfaces
    }

    pub fn spawn_surface_patch(&mut self, patch: SurfacePatch) {
        self.surfaces.push(patch);
    }

    pub fn surface_at(&self, position: GroundVector) -> SurfaceKind {
        self.surfaces
            .iter()
            .rev()
            .find(|patch| patch.contains(position))
            .map_or(SurfaceKind::default(), |patch| patch.kind)
    }

    pub fn layout(&self) -> &DungeonLayout {
        &self.layout
    }

    pub fn obstacles(&self) -> &[Obstacle] {
        &self.obstacles
    }

    pub fn spawn_obstacle(&mut self, obstacle: Obstacle) {
        self.obstacles.push(obstacle);
    }

    pub fn creatures(&self) -> &[Creature] {
        &self.creatures
    }

    pub fn spawn_creature(&mut self, creature: Creature) {
        self.creatures.push(creature);
    }

    pub fn wall_cracks(&self) -> &[WallCrack] {
        &self.wall_cracks
    }

    pub fn triggers(&self) -> &[Trigger] {
        &self.triggers
    }

    pub fn spawn_trigger(&mut self, trigger: Trigger) {
        self.triggers.push(trigger);
    }

    pub fn is_opening_container(&self) -> bool {
        self.opening.is_some()
    }

    pub fn interaction_target(&self) -> Option<InteractionTarget> {
        if self.opening.is_some() {
            return None;
        }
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
        let mut events = self.tick_player(commands);
        self.update_stamina(&mut events);
        self.fire_triggers(&mut events);
        self.advance_dashes(&mut events);
        self.watch_player(&mut events);
        events
    }

    fn watch_player(&mut self, events: &mut Vec<SimulationEvent>) {
        let player = self.player.position;
        for creature in &mut self.creatures {
            if creature.hidden
                || !creature.kind.watches_the_player()
                || creature.position.distance_to(player) > DESERTER_WATCH_RANGE
            {
                continue;
            }
            let turned = creature.turned_toward(player, DESERTER_TURN_SPEED * TICK_SECONDS);
            if turned.facing == creature.facing {
                continue;
            }
            *creature = turned;
            events.push(SimulationEvent::CreatureMoved {
                creature_id: creature.id,
                position: creature.position,
                facing: creature.facing,
                speed: 0.0,
            });
        }
    }

    fn fire_triggers(&mut self, events: &mut Vec<SimulationEvent>) {
        let position = self.player.position;
        let opening: Vec<ContainerId> = events
            .iter()
            .filter_map(|event| match *event {
                SimulationEvent::ContainerOpening { container_id }
                | SimulationEvent::ContainerOpened { container_id, .. } => Some(container_id),
                _ => None,
            })
            .collect();
        let mut actions = Vec::new();
        for trigger in &mut self.triggers {
            let met = match trigger.condition {
                TriggerCondition::PlayerEnters { min, max } => {
                    (min.x..=max.x).contains(&position.x) && (min.z..=max.z).contains(&position.z)
                }
                TriggerCondition::ContainerOpening { container_id } => {
                    opening.contains(&container_id)
                }
            };
            if trigger.fired || !met {
                continue;
            }
            trigger.fired = true;
            events.push(SimulationEvent::TriggerFired {
                trigger_id: trigger.id,
            });
            actions.push(trigger.action.clone());
        }
        for action in actions {
            match action {
                TriggerAction::CreatureDash {
                    creature,
                    route,
                    speed,
                } => self.start_dash(creature, route, speed, events),
                TriggerAction::UnlockRunning => self.unlock_running(events),
            }
        }
    }

    fn unlock_running(&mut self, events: &mut Vec<SimulationEvent>) {
        if self.player.running_unlocked {
            return;
        }
        self.player.running_unlocked = true;
        events.push(SimulationEvent::RunningUnlocked);
    }

    fn update_stamina(&mut self, events: &mut Vec<SimulationEvent>) {
        let before = self.player.stamina;
        let running = events.iter().any(|event| {
            matches!(
                event,
                SimulationEvent::PlayerMoved {
                    gait: Gait::Run,
                    ..
                }
            )
        });
        if running {
            self.player.stamina.spend_running_tick();
        } else {
            self.player.stamina.recover_tick();
        }
        let after = self.player.stamina;
        if after.fraction() != before.fraction() || after.is_exhausted() != before.is_exhausted() {
            events.push(SimulationEvent::StaminaChanged {
                stamina: after.fraction(),
                exhausted: after.is_exhausted(),
            });
        }
    }

    fn permitted_gait(&self, requested: Gait) -> Gait {
        match requested {
            Gait::Run if self.player.running_unlocked && self.player.stamina.allows_running() => {
                Gait::Run
            }
            _ => Gait::Walk,
        }
    }

    fn start_dash(
        &mut self,
        creature: Creature,
        route: Vec<GroundVector>,
        speed: f32,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(&start) = route.first() else {
            return;
        };
        let mut creature = Creature {
            position: start,
            ..creature
        };
        if let Some(&next) = route.get(1) {
            creature = creature.facing_toward(next);
        }
        events.push(SimulationEvent::CreatureAppeared {
            creature_id: creature.id,
            kind: creature.kind,
            position: creature.position,
            facing: creature.facing,
            hidden: creature.hidden,
        });
        self.creatures.push(creature);
        self.dashes.push(CreatureDash {
            creature_id: creature.id,
            route,
            next_waypoint: 1,
            speed,
        });
    }

    fn advance_dashes(&mut self, events: &mut Vec<SimulationEvent>) {
        let mut finished = Vec::new();
        for dash in &mut self.dashes {
            let Some(creature) = self
                .creatures
                .iter_mut()
                .find(|creature| creature.id == dash.creature_id)
            else {
                finished.push(dash.creature_id);
                continue;
            };
            let mut step = dash.speed * TICK_SECONDS;
            while let Some(&waypoint) = dash.route.get(dash.next_waypoint) {
                let distance = creature.position.distance_to(waypoint);
                if distance > step {
                    *creature = creature.facing_toward(waypoint);
                    creature.position = creature.position + creature.facing * step;
                    break;
                }
                creature.position = waypoint;
                step -= distance;
                dash.next_waypoint += 1;
            }
            if dash.next_waypoint >= dash.route.len() {
                finished.push(dash.creature_id);
                continue;
            }
            events.push(SimulationEvent::CreatureMoved {
                creature_id: creature.id,
                position: creature.position,
                facing: creature.facing,
                speed: dash.speed,
            });
        }
        for creature_id in finished {
            self.dashes.retain(|dash| dash.creature_id != creature_id);
            self.creatures.retain(|creature| creature.id != creature_id);
            events.push(SimulationEvent::CreatureVanished { creature_id });
        }
    }

    fn tick_player(&mut self, commands: &[PlayerCommand]) -> Vec<SimulationEvent> {
        let mut events = Vec::new();
        let (direction, requested_gait) = requested_movement(commands);
        let gait = self.permitted_gait(requested_gait);
        if self.opening.is_some() {
            reject_busy_commands(commands, &mut events);
            self.advance_opening(&mut events);
            return events;
        }
        if self.player.attack_ticks_left > 0 {
            reject_busy_commands(commands, &mut events);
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
                PlayerCommand::DropEquipped { slot } => {
                    self.drop_equipped(slot, &mut events);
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
                PlayerCommand::DepositEquippedToContainer { container_id, slot } => {
                    self.deposit_equipped_to_container(container_id, slot, &mut events);
                }
                PlayerCommand::WithdrawFromContainer {
                    container_id,
                    item_id,
                } => {
                    events.push(self.withdraw_from_container(container_id, item_id));
                }
                PlayerCommand::EquipFromContainer {
                    container_id,
                    item_id,
                } => {
                    events.push(self.equip_from_container(container_id, item_id));
                }
                PlayerCommand::MoveInventorySlot { from, to } => {
                    events.push(self.move_inventory_slot(from, to));
                }
                PlayerCommand::MoveContainerSlot {
                    container_id,
                    from,
                    to,
                } => {
                    events.push(self.move_container_slot(container_id, from, to));
                }
                PlayerCommand::DepositToContainerSlot {
                    container_id,
                    item_id,
                    target_slot,
                } => {
                    self.deposit_to_container_slot(container_id, item_id, target_slot, &mut events);
                }
                PlayerCommand::WithdrawFromContainerSlot {
                    container_id,
                    item_id,
                    target_slot,
                } => {
                    self.withdraw_from_container_slot(
                        container_id,
                        item_id,
                        target_slot,
                        &mut events,
                    );
                }
                PlayerCommand::UnequipToSlot { slot, target_slot } => {
                    events.push(self.unequip_to_slot(slot, target_slot));
                }
                PlayerCommand::DepositEquippedToContainerSlot {
                    container_id,
                    slot,
                    target_slot,
                } => {
                    self.deposit_equipped_to_container_slot(
                        container_id,
                        slot,
                        target_slot,
                        &mut events,
                    );
                }
                PlayerCommand::SortInventory => {
                    self.player.inventory.sort_by_equipment_type();
                    events.push(SimulationEvent::InventorySorted);
                }
                PlayerCommand::Move { .. } | PlayerCommand::Attack => {}
            }
        }
        if commands.contains(&PlayerCommand::Attack) {
            match self.player.loadout.equipped(EquipmentSlot::Weapon) {
                Some(weapon) => {
                    self.start_attack(direction, weapon.kind, &mut events);
                    return events;
                }
                None => events.push(SimulationEvent::AttackRejected {
                    reason: AttackError::NoWeaponEquipped,
                }),
            }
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
        self.player.gait = gait;
        self.player.facing = direction.normalized();
        let wanted = self.player.position + self.player.facing * (gait.speed() * TICK_SECONDS);
        self.player.position = self.resolve_collisions(wanted);
        events.push(SimulationEvent::PlayerMoved {
            position: self.player.position,
            facing: self.player.facing,
            gait,
        });
        if let Some(container_id) = self.open_container
            && self.is_container_open_and_in_range(container_id).is_none()
        {
            self.open_container = None;
            events.push(SimulationEvent::ContainerClosed { container_id });
        }
        events
    }

    fn resolve_collisions(&self, wanted: GroundVector) -> GroundVector {
        let blockers: Vec<Obstacle> = self
            .obstacles
            .iter()
            .copied()
            .chain(self.containers.iter().filter_map(Container::obstacle))
            .chain(
                self.creatures
                    .iter()
                    .filter(|creature| !creature.hidden)
                    .map(Creature::obstacle),
            )
            .chain(self.layout.walls().iter().copied())
            .filter(|blocker| blocker.position.distance_to(wanted) < COLLISION_REACH)
            .collect();
        let mut position = wanted;
        for _ in 0..COLLISION_PASSES {
            let mut moved = false;
            for blocker in &blockers {
                let correction = blocker.push_out(position, PLAYER_RADIUS);
                if !correction.is_zero() {
                    position = position + correction;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        position
    }

    fn equip_from_inventory(&mut self, item_id: ItemInstanceId) -> SimulationEvent {
        let Some(slot_index) = self.player.inventory.find_slot(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            };
        };
        let item = self
            .player
            .inventory
            .remove(item_id)
            .expect("checked slot index above");
        let slot = item.slot();
        let replaced = self.player.loadout.equip(item);
        if let Some(previous) = replaced {
            let _ = self.player.inventory.place_at(slot_index, previous);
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

    fn drop_position(&self) -> GroundVector {
        let facing = if self.player.facing.is_zero() {
            GroundVector::new(0.0, 1.0)
        } else {
            self.player.facing.normalized()
        };
        self.player.position + facing * DROP_DISTANCE
    }

    fn drop_from_inventory(&mut self, item_id: ItemInstanceId) -> SimulationEvent {
        let Some(item) = self.player.inventory.remove(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            };
        };
        let position = self.drop_position();
        self.ground_items.push(GroundItem { item, position });
        SimulationEvent::ItemDropped { item, position }
    }

    fn drop_equipped(&mut self, slot: EquipmentSlot, events: &mut Vec<SimulationEvent>) {
        let Some(item) = self.player.loadout.unequip(slot) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            });
            return;
        };
        let position = self.drop_position();
        self.ground_items.push(GroundItem { item, position });
        events.push(SimulationEvent::SlotUnequipped { slot, item });
        events.push(SimulationEvent::ItemDropped { item, position });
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

    fn start_attack(
        &mut self,
        direction: GroundVector,
        weapon: ItemKind,
        events: &mut Vec<SimulationEvent>,
    ) {
        if !direction.is_zero() {
            self.player.facing = direction.normalized();
        }
        self.player.moving = false;
        self.player.attack_ticks_left = ATTACK_DURATION_TICKS;
        events.push(SimulationEvent::PlayerAttacked {
            facing: self.player.facing,
            weapon,
        });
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
        let unlock_ticks_left = if self.containers[index].locked {
            self.containers[index].locked = false;
            events.push(SimulationEvent::ContainerUnlocked { container_id });
            CONTAINER_UNLOCK_TICKS
        } else {
            0
        };
        let lid_ticks_left = kind.lid_open_ticks();
        if unlock_ticks_left == 0 && lid_ticks_left == 0 {
            self.open_container = Some(container_id);
            events.push(SimulationEvent::ContainerOpened { container_id, kind });
            return;
        }
        if unlock_ticks_left == 0 {
            events.push(SimulationEvent::ContainerOpening { container_id });
        }
        if self.player.moving {
            self.player.moving = false;
            events.push(SimulationEvent::PlayerStopped {
                position: self.player.position,
            });
        }
        self.opening = Some(ContainerOpening {
            container_id,
            unlock_ticks_left,
            lid_ticks_left,
        });
    }

    fn advance_opening(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some(opening) = self.opening.as_mut() else {
            return;
        };
        let container_id = opening.container_id;
        if opening.unlock_ticks_left > 0 {
            opening.unlock_ticks_left -= 1;
            if opening.unlock_ticks_left == 0 {
                events.push(SimulationEvent::ContainerOpening { container_id });
            }
            return;
        }
        opening.lid_ticks_left = opening.lid_ticks_left.saturating_sub(1);
        if opening.lid_ticks_left > 0 {
            return;
        }
        self.opening = None;
        let Some(kind) = self.container(container_id).map(|container| container.kind) else {
            return;
        };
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

    fn deposit_equipped_to_container(
        &mut self,
        container_id: ContainerId,
        slot: EquipmentSlot,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            });
            return;
        };
        if self.player.loadout.equipped(slot).is_none() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            });
            return;
        }
        if self.containers[index].inventory.is_full() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerFull,
            });
            return;
        }
        let item = self
            .player
            .loadout
            .unequip(slot)
            .expect("checked non-empty slot above");
        self.containers[index]
            .inventory
            .add(item)
            .expect("checked non-full container above");
        events.push(SimulationEvent::SlotUnequipped { slot, item });
        events.push(SimulationEvent::ItemDeposited { container_id, item });
    }

    fn equip_from_container(
        &mut self,
        container_id: ContainerId,
        item_id: ItemInstanceId,
    ) -> SimulationEvent {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            };
        };
        let Some(slot_index) = self.containers[index].inventory.find_slot(item_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInContainer,
            };
        };
        let item = self.containers[index]
            .inventory
            .remove(item_id)
            .expect("checked slot index above");
        let slot = item.slot();
        let replaced = self.player.loadout.equip(item);
        if let Some(previous) = replaced {
            let _ = self.containers[index]
                .inventory
                .place_at(slot_index, previous);
        }
        SimulationEvent::ItemEquipped {
            slot,
            item,
            replaced,
        }
    }

    fn move_inventory_slot(&mut self, from: usize, to: usize) -> SimulationEvent {
        if from >= self.player.inventory.capacity() || to >= self.player.inventory.capacity() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            };
        }
        if self.player.inventory.get(from).is_none() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            };
        }
        let _ = self.player.inventory.swap_slots(from, to);
        SimulationEvent::InventorySlotMoved { from, to }
    }

    fn move_container_slot(
        &mut self,
        container_id: ContainerId,
        from: usize,
        to: usize,
    ) -> SimulationEvent {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            };
        };
        let capacity = self.containers[index].inventory.capacity();
        if from >= capacity || to >= capacity {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            };
        }
        if self.containers[index].inventory.get(from).is_none() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            };
        }
        let _ = self.containers[index].inventory.swap_slots(from, to);
        SimulationEvent::ContainerSlotMoved {
            container_id,
            from,
            to,
        }
    }

    fn deposit_to_container_slot(
        &mut self,
        container_id: ContainerId,
        item_id: ItemInstanceId,
        target_slot: usize,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            });
            return;
        };
        if target_slot >= self.containers[index].inventory.capacity() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            });
            return;
        }
        let Some(source_slot) = self.player.inventory.find_slot(item_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            });
            return;
        };
        let item = self
            .player
            .inventory
            .remove(item_id)
            .expect("checked source slot above");
        let displaced = self.containers[index]
            .inventory
            .place_at(target_slot, item)
            .expect("checked target slot above");
        events.push(SimulationEvent::ItemDeposited { container_id, item });
        if let Some(previous) = displaced {
            let _ = self.player.inventory.place_at(source_slot, previous);
            events.push(SimulationEvent::ItemWithdrawn {
                container_id,
                item: previous,
            });
        }
    }

    fn withdraw_from_container_slot(
        &mut self,
        container_id: ContainerId,
        item_id: ItemInstanceId,
        target_slot: usize,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            });
            return;
        };
        if target_slot >= self.player.inventory.capacity() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            });
            return;
        }
        let Some(source_slot) = self.containers[index].inventory.find_slot(item_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInContainer,
            });
            return;
        };
        let item = self.containers[index]
            .inventory
            .remove(item_id)
            .expect("checked source slot above");
        let displaced = self
            .player
            .inventory
            .place_at(target_slot, item)
            .expect("checked target slot above");
        events.push(SimulationEvent::ItemWithdrawn { container_id, item });
        if let Some(previous) = displaced {
            let _ = self.containers[index]
                .inventory
                .place_at(source_slot, previous);
            events.push(SimulationEvent::ItemDeposited {
                container_id,
                item: previous,
            });
        }
    }

    fn unequip_to_slot(&mut self, slot: EquipmentSlot, target_slot: usize) -> SimulationEvent {
        if target_slot >= self.player.inventory.capacity() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            };
        }
        if self.player.loadout.equipped(slot).is_none() {
            return SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            };
        }
        match self.player.inventory.get(target_slot) {
            None => {
                let item = self
                    .player
                    .loadout
                    .unequip(slot)
                    .expect("checked non-empty slot above");
                let _ = self.player.inventory.place_at(target_slot, item);
                SimulationEvent::SlotUnequipped { slot, item }
            }
            Some(existing) if existing.slot() == slot => {
                let replaced = self.player.loadout.equip(existing);
                let old = replaced.expect("checked non-empty slot above");
                let _ = self.player.inventory.place_at(target_slot, old);
                SimulationEvent::ItemEquipped {
                    slot,
                    item: existing,
                    replaced: Some(old),
                }
            }
            Some(_) => SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotOccupied,
            },
        }
    }

    fn deposit_equipped_to_container_slot(
        &mut self,
        container_id: ContainerId,
        slot: EquipmentSlot,
        target_slot: usize,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            });
            return;
        };
        if target_slot >= self.containers[index].inventory.capacity() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::InvalidSlot,
            });
            return;
        }
        if self.player.loadout.equipped(slot).is_none() {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotEmpty,
            });
            return;
        }
        match self.containers[index].inventory.get(target_slot) {
            None => {
                let item = self
                    .player
                    .loadout
                    .unequip(slot)
                    .expect("checked non-empty slot above");
                let _ = self.containers[index].inventory.place_at(target_slot, item);
                events.push(SimulationEvent::SlotUnequipped { slot, item });
                events.push(SimulationEvent::ItemDeposited { container_id, item });
            }
            Some(existing) if existing.slot() == slot => {
                let replaced = self.player.loadout.equip(existing);
                let old = replaced.expect("checked non-empty slot above");
                let _ = self.containers[index].inventory.place_at(target_slot, old);
                events.push(SimulationEvent::ItemEquipped {
                    slot,
                    item: existing,
                    replaced: Some(old),
                });
            }
            Some(_) => {
                events.push(SimulationEvent::EquipmentActionRejected {
                    reason: EquipmentError::SlotOccupied,
                });
            }
        }
    }
}

fn requested_movement(commands: &[PlayerCommand]) -> (GroundVector, Gait) {
    commands
        .iter()
        .rev()
        .find_map(|command| match command {
            PlayerCommand::Move { direction, gait } => Some((*direction, *gait)),
            PlayerCommand::Attack
            | PlayerCommand::EquipItem { .. }
            | PlayerCommand::UnequipSlot { .. }
            | PlayerCommand::DropItem { .. }
            | PlayerCommand::DropEquipped { .. }
            | PlayerCommand::PickupNearestItem
            | PlayerCommand::Interact
            | PlayerCommand::OpenNearestContainer
            | PlayerCommand::CloseContainer
            | PlayerCommand::DepositToContainer { .. }
            | PlayerCommand::DepositEquippedToContainer { .. }
            | PlayerCommand::WithdrawFromContainer { .. }
            | PlayerCommand::EquipFromContainer { .. }
            | PlayerCommand::MoveInventorySlot { .. }
            | PlayerCommand::MoveContainerSlot { .. }
            | PlayerCommand::DepositToContainerSlot { .. }
            | PlayerCommand::WithdrawFromContainerSlot { .. }
            | PlayerCommand::UnequipToSlot { .. }
            | PlayerCommand::DepositEquippedToContainerSlot { .. }
            | PlayerCommand::SortInventory => None,
        })
        .map(|(direction, gait)| (direction.clamped_to_unit_length(), gait))
        .unwrap_or((GroundVector::ZERO, Gait::Walk))
}

fn reject_busy_commands(commands: &[PlayerCommand], events: &mut Vec<SimulationEvent>) {
    for command in commands {
        if matches!(
            command,
            PlayerCommand::EquipItem { .. }
                | PlayerCommand::UnequipSlot { .. }
                | PlayerCommand::DropItem { .. }
                | PlayerCommand::DropEquipped { .. }
                | PlayerCommand::PickupNearestItem
                | PlayerCommand::Interact
                | PlayerCommand::OpenNearestContainer
                | PlayerCommand::DepositToContainer { .. }
                | PlayerCommand::DepositEquippedToContainer { .. }
                | PlayerCommand::WithdrawFromContainer { .. }
                | PlayerCommand::EquipFromContainer { .. }
                | PlayerCommand::MoveInventorySlot { .. }
                | PlayerCommand::MoveContainerSlot { .. }
                | PlayerCommand::DepositToContainerSlot { .. }
                | PlayerCommand::WithdrawFromContainerSlot { .. }
                | PlayerCommand::UnequipToSlot { .. }
                | PlayerCommand::DepositEquippedToContainerSlot { .. }
                | PlayerCommand::SortInventory
        ) {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::PlayerBusy,
            });
        }
    }
}

fn hall_deserter() -> Creature {
    Creature::new(
        CreatureId(3),
        CreatureKind::Deserter,
        HALL_DESERTER_POSITION,
    )
    .facing_toward(HALL_ENTRANCE)
}

fn lurker_crossing() -> Trigger {
    let [corner, opposite_corner] = LURKER_CROSSING_TRIGGER;
    Trigger::new(
        TriggerId(1),
        TriggerCondition::player_enters(corner, opposite_corner),
        TriggerAction::CreatureDash {
            creature: Creature::new(
                CreatureId(1),
                CreatureKind::Lurker,
                LURKER_CROSSING_ROUTE[0],
            ),
            route: LURKER_CROSSING_ROUTE.to_vec(),
            speed: LURKER_DASH_SPEED,
        },
    )
}

fn running_unlock() -> Trigger {
    let [corner, opposite_corner] = LURKER_CROSSING_TRIGGER;
    Trigger::new(
        TriggerId(3),
        TriggerCondition::player_enters(corner, opposite_corner),
        TriggerAction::UnlockRunning,
    )
}

fn lurker_prowl() -> Trigger {
    Trigger::new(
        TriggerId(2),
        TriggerCondition::ContainerOpening {
            container_id: ContainerId(1),
        },
        TriggerAction::CreatureDash {
            creature: Creature::new(CreatureId(2), CreatureKind::Lurker, LURKER_PROWL_ROUTE[0])
                .hidden(),
            route: LURKER_PROWL_ROUTE.to_vec(),
            speed: LURKER_PROWL_SPEED,
        },
    )
}
