use serde::{Deserialize, Serialize};

use crate::aim::{PLAYER_GUARD_TURN_SPEED, PLAYER_TURN_SPEED, stride_speed_factor};
use crate::refuge::{
    Prop, REFUGE_PLAYER_FACING, REFUGE_PLAYER_START, Villager, refuge_containers, refuge_layout,
    refuge_props, refuge_villagers,
};
use crate::trigger::CreatureDash;
use crate::{
    AreaKind, CONTAINER_INTERACT_RANGE, CONTAINER_UNLOCK_TICKS, Collider, Container, ContainerId,
    ContainerKind, Creature, CreatureAction, CreatureId, CreatureKind, DESERTER_BITE_DAMAGE,
    DESERTER_BLOCK_PUSHBACK_DISTANCE, DESERTER_BLOCK_PUSHBACK_TICKS, DESERTER_BODY_RADIUS,
    DESERTER_CROUCH_TICKS, DESERTER_DESPERATE_HEALTH, DESERTER_DESPERATE_SPEED,
    DESERTER_DISARM_TICKS, DESERTER_ENGAGE_RANGE, DESERTER_FLINCH_TICKS,
    DESERTER_GRAB_HOLD_DISTANCE, DESERTER_GRAB_REACH, DESERTER_GRAB_TICKS,
    DESERTER_GUARD_BROKEN_TICKS, DESERTER_GUARD_TICKS, DESERTER_GUARD_WALK_SPEED,
    DESERTER_HEAVY_BLOCK_PUSHBACK_DISTANCE, DESERTER_LUNGE_RANGE, DESERTER_LUNGE_SPEED,
    DESERTER_LUNGE_TICKS, DESERTER_MAX_HEALTH, DESERTER_RECOVERY_TICKS, DESERTER_SHIELD_GUARD,
    DESERTER_SHOVE_DISTANCE, DESERTER_SHOVE_SLIDE_TICKS, DESERTER_SHOVED_TICKS,
    DESERTER_STRIKE_ARC_COSINE, DESERTER_STRIKE_DAMAGE, DESERTER_STRIKE_REACH,
    DESERTER_STRIKES_PER_BREATH, DESERTER_STUMBLE_TICKS, DESERTER_TURN_SPEED, DESERTER_WATCH_RANGE,
    DESERTER_WEAPON, DESERTER_WINDED_TICKS, DESERTER_WINDUP_TICKS, DungeonLayout, EquipmentError,
    EquipmentItem, EquipmentSlot, Fighter, GroundItem, GroundVector, Inventory, ItemInstanceId,
    ItemKind, LURKER_DASH_SPEED, LURKER_PROWL_SPEED, Loadout, Obstacle, PLAYER_GUARD_ARC_COSINE,
    PLAYER_GUARD_BREAK_TICKS, PLAYER_GUARD_WALK_SPEED, PLAYER_MAX_HEALTH, PLAYER_RESPAWN_TICKS,
    PLAYER_SHOVE_TICKS, PlayerCommand, STRIKE_ARC_COSINE, ShieldGuard, SimulationEvent, Stamina,
    Striker, SurfaceKind, SurfacePatch, Trigger, TriggerAction, TriggerCondition, TriggerId,
    WallCrack, WeaponSwing, deserter_weapon_drops, heavy_weapon_swing, shield_guard, weapon_swing,
    within_arc,
};
use crate::{
    DESERTER_GUARD_AFTER_STRIKE_PERCENT, DESERTER_GUARD_LINGER_TICKS, DESERTER_PERCEPTION_MARGIN,
    DESERTER_REACT_TO_SWING_PERCENT, DESERTER_REACTION_TICKS, Dice,
};

pub const TICK_SECONDS: f32 = 1.0 / 60.0;
pub const PLAYER_WALK_SPEED: f32 = 1.6;
pub const PLAYER_RUN_SPEED: f32 = 3.2;
pub const PICKUP_RANGE: f32 = 1.5;
pub const SEAT_INTERACT_RANGE: f32 = 0.35;
pub const PLAYER_SIT_DOWN_TICKS: u32 = 66;
pub const PLAYER_STAND_UP_TICKS: u32 = 60;
const SEAT_APPROACH_ARRIVAL: f32 = 0.03;
const SEAT_APPROACH_FACING_COSINE: f32 = 0.998;
const SEAT_SIDE_CLEARANCE: f32 = 0.45;
pub const DROP_DISTANCE: f32 = 0.65;
pub const PLAYER_RADIUS: f32 = 0.3;
pub const PLAYER_SIGHT_RANGE: f32 = 6.0;
pub const PILLAR_HALF_EXTENTS: GroundVector = GroundVector::new(0.5, 0.5);
const COLLISION_PASSES: usize = 4;
const COLLISION_REACH: f32 = 2.5;
const HALL_CHEST_POSITION: GroundVector = GroundVector::new(7.0, 1.0);
const HALL_CHEST_YAW: f32 = std::f32::consts::FRAC_PI_2;
const HALL_DESERTER_POSITION: GroundVector = GroundVector::new(-5.0, -6.0);
const HALL_ENTRANCE: GroundVector = GroundVector::new(10.0, 1.0);
const HALL_DESERTER_ID: CreatureId = CreatureId(3);
const DESERTER_GIVE_UP_RANGE: f32 = 9.0;
pub const PLAYER_RESPAWN_POSITION: GroundVector = GroundVector::new(8.6, 1.0);
pub const PLAYER_RESPAWN_FACING: GroundVector = GroundVector::new(-1.0, 0.0);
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
    Exhausted,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InteractionTarget {
    GroundItem(GroundItem),
    Container(ContainerId),
    Seat(usize),
    StandUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatPhase {
    Approaching,
    SittingDown { ticks_left: u32 },
    Seated,
    StandingUp { ticks_left: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatOccupancy {
    pub prop_index: usize,
    pub phase: SeatPhase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    pub position: GroundVector,
    pub facing: GroundVector,
    pub moving: bool,
    pub gait: Gait,
    pub seated_at: Option<SeatOccupancy>,
    pub running_unlocked: bool,
    pub stamina: Stamina,
    pub attack_ticks_left: u32,
    pub attack_swing: Option<(ItemKind, WeaponSwing)>,
    pub guarding: bool,
    pub stagger_ticks_left: u32,
    pub grabbed_by: Option<CreatureId>,
    pub shove_ticks_left: u32,
    pub health: u32,
    pub respawn_ticks_left: u32,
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
            seated_at: None,
            running_unlocked: false,
            stamina: Stamina::default(),
            attack_ticks_left: 0,
            attack_swing: None,
            guarding: false,
            stagger_ticks_left: 0,
            grabbed_by: None,
            shove_ticks_left: 0,
            health: PLAYER_MAX_HEALTH,
            respawn_ticks_left: 0,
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
    fighters: Vec<Fighter>,
    obstacles: Vec<Obstacle>,
    layout: DungeonLayout,
    wall_cracks: Vec<WallCrack>,
    triggers: Vec<Trigger>,
    dashes: Vec<CreatureDash>,
    sighted: Vec<CreatureId>,
    props: Vec<Prop>,
    villagers: Vec<Villager>,
    dice: Dice,
}

pub const HALL_CHEST_GREAT_SWORD: EquipmentItem = EquipmentItem {
    id: ItemInstanceId(8),
    kind: ItemKind::GreatSword,
    level: 1,
};

impl Default for Simulation {
    fn default() -> Self {
        let mut chest = Container::new(ContainerId(1), ContainerKind::Chest, HALL_CHEST_POSITION);
        for item in Loadout::starter_kit() {
            let _ = chest.inventory.add(item);
        }
        let _ = chest.inventory.add(HALL_CHEST_GREAT_SWORD);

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
        let deserter = hall_deserter();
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
            creatures: vec![deserter],
            fighters: vec![Fighter::deserter(
                deserter.id,
                deserter.position,
                deserter.facing,
            )],
            wall_cracks: vec![MIDDLE_ROOM_CRACK, HALL_CRACK],
            triggers: vec![lurker_crossing(), running_unlock(), lurker_prowl()],
            dashes: Vec::new(),
            sighted: Vec::new(),
            props: Vec::new(),
            villagers: Vec::new(),
            dice: Dice::default(),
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

    pub fn set_dice(&mut self, dice: Dice) {
        self.dice = dice;
    }

    pub fn at_checkpoint() -> Self {
        let mut simulation = Self::default();
        simulation.player.position = PLAYER_RESPAWN_POSITION;
        simulation.player.facing = PLAYER_RESPAWN_FACING;
        simulation.player.loadout = Loadout::starter();
        simulation.player.running_unlocked = true;
        for trigger in &mut simulation.triggers {
            trigger.fired = true;
        }
        if let Some(chest) = simulation
            .containers
            .iter_mut()
            .find(|container| container.kind == ContainerKind::Chest)
        {
            chest.locked = false;
            for item in Loadout::starter_kit() {
                chest.inventory.remove(item.id);
            }
        }
        simulation
    }

    pub fn at_refuge() -> Self {
        let mut loadout = Loadout::starter();
        let mut inventory = Inventory::default();
        for slot in [EquipmentSlot::Weapon, EquipmentSlot::OffHand] {
            if let Some(item) = loadout.unequip(slot) {
                let _ = inventory.add(item);
            }
        }
        Self {
            player: PlayerState {
                position: REFUGE_PLAYER_START,
                facing: REFUGE_PLAYER_FACING,
                loadout,
                inventory,
                running_unlocked: true,
                ..PlayerState::default()
            },
            layout: refuge_layout(),
            props: refuge_props(),
            villagers: refuge_villagers(),
            containers: refuge_containers(),
            creatures: Vec::new(),
            fighters: Vec::new(),
            triggers: Vec::new(),
            wall_cracks: Vec::new(),
            surfaces: Vec::new(),
            obstacles: Vec::new(),
            ..Self::default()
        }
    }

    pub fn props(&self) -> &[Prop] {
        &self.props
    }

    pub fn villagers(&self) -> &[Villager] {
        &self.villagers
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
        if let Some(patch) = self
            .surfaces
            .iter()
            .rev()
            .find(|patch| patch.contains(position))
        {
            return patch.kind;
        }
        if self
            .layout
            .areas()
            .iter()
            .any(|area| area.kind == AreaKind::Ground && area.contains(position))
        {
            return SurfaceKind::Dirt;
        }
        SurfaceKind::default()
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

    pub fn creature_in_sight(&self, id: CreatureId) -> bool {
        self.sighted.contains(&id)
    }

    pub fn has_line_of_sight(&self, from: GroundVector, to: GroundVector) -> bool {
        !self
            .obstacles
            .iter()
            .chain(self.layout.walls())
            .copied()
            .chain(self.props.iter().flat_map(Prop::obstacles))
            .chain(self.villagers.iter().map(Villager::obstacle))
            .any(|obstacle| obstacle.blocks_segment(from, to))
    }

    fn player_sees(&self, creature: &Creature) -> bool {
        if creature.hidden {
            return false;
        }
        if self
            .dashes
            .iter()
            .any(|dash| dash.creature_id == creature.id)
        {
            return true;
        }
        let eye = self.player.position;
        if eye.distance_to(creature.position) > PLAYER_SIGHT_RANGE {
            return false;
        }
        let toward = (creature.position - eye).normalized();
        let side = GroundVector::new(-toward.z, toward.x) * creature.kind.body_radius();
        [
            creature.position,
            creature.position + side,
            creature.position - side,
        ]
        .into_iter()
        .any(|point| self.has_line_of_sight(eye, point))
    }

    fn update_sight(&mut self, events: &mut Vec<SimulationEvent>) {
        let seen: Vec<CreatureId> = self
            .creatures
            .iter()
            .filter(|creature| self.player_sees(creature))
            .map(|creature| creature.id)
            .collect();
        for &creature_id in &seen {
            if !self.sighted.contains(&creature_id) {
                events.push(SimulationEvent::CreatureSighted { creature_id });
            }
        }
        for &creature_id in &self.sighted {
            if !seen.contains(&creature_id) && self.creature(creature_id).is_some() {
                events.push(SimulationEvent::CreatureLostFromSight { creature_id });
            }
        }
        self.sighted = seen;
    }

    pub fn creature(&self, id: CreatureId) -> Option<&Creature> {
        self.creatures.iter().find(|creature| creature.id == id)
    }

    pub fn fighters(&self) -> &[Fighter] {
        &self.fighters
    }

    pub fn fighter(&self, id: CreatureId) -> Option<&Fighter> {
        self.fighters
            .iter()
            .find(|fighter| fighter.creature_id == id)
    }

    pub fn spawn_fighter(&mut self, creature: Creature) {
        self.creatures.push(creature);
        self.fighters.push(Fighter::deserter(
            creature.id,
            creature.position,
            creature.facing,
        ));
    }

    pub fn player_is_alive(&self) -> bool {
        self.player.health > 0 && self.player.respawn_ticks_left == 0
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

    pub fn is_seated(&self) -> bool {
        matches!(
            self.player.seated_at,
            Some(SeatOccupancy {
                phase: SeatPhase::SittingDown { .. }
                    | SeatPhase::Seated
                    | SeatPhase::StandingUp { .. },
                ..
            })
        )
    }

    pub fn interaction_target(&self) -> Option<InteractionTarget> {
        if self.opening.is_some() {
            return None;
        }
        if let Some(occupancy) = self.player.seated_at {
            return match occupancy.phase {
                SeatPhase::Seated => Some(InteractionTarget::StandUp),
                SeatPhase::Approaching
                | SeatPhase::SittingDown { .. }
                | SeatPhase::StandingUp { .. } => None,
            };
        }
        let position = self.player.position;
        let mut best: Option<(f32, InteractionTarget)> = None;
        if let Some(item) = self.nearest_ground_item_in_range() {
            best = Some((
                position.distance_to(item.position),
                InteractionTarget::GroundItem(item),
            ));
        }
        if let Some(container) = self.nearest_container_in_range() {
            let distance = position.distance_to(container.position);
            if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                best = Some((distance, InteractionTarget::Container(container.id)));
            }
        }
        if let Some(seat_index) = self.nearest_seat_index_in_range() {
            let distance = position.distance_to(self.props[seat_index].position);
            if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                best = Some((distance, InteractionTarget::Seat(seat_index)));
            }
        }
        best.map(|(_, target)| target)
    }

    pub fn tick(&mut self, commands: &[PlayerCommand]) -> Vec<SimulationEvent> {
        let mut events = if self.player.respawn_ticks_left > 0 {
            self.wait_for_respawn()
        } else {
            self.tick_player(commands)
        };
        self.update_stamina(&mut events);
        self.fire_triggers(&mut events);
        self.advance_dashes(&mut events);
        self.advance_fighters(&mut events);
        self.update_sight(&mut events);
        events
    }

    fn wait_for_respawn(&mut self) -> Vec<SimulationEvent> {
        let mut events = Vec::new();
        self.player.respawn_ticks_left -= 1;
        if self.player.respawn_ticks_left == 0 {
            self.respawn_player(&mut events);
        }
        events
    }

    fn respawn_player(&mut self, events: &mut Vec<SimulationEvent>) {
        self.player.position = PLAYER_RESPAWN_POSITION;
        self.player.facing = PLAYER_RESPAWN_FACING;
        self.player.seated_at = None;
        self.player.health = PLAYER_MAX_HEALTH;
        self.player.stamina = Stamina::default();
        events.push(SimulationEvent::PlayerRespawned {
            position: self.player.position,
            facing: self.player.facing,
        });
        events.push(SimulationEvent::StaminaChanged {
            stamina: self.player.stamina.fraction(),
            exhausted: false,
        });
        for index in 0..self.fighters.len() {
            let fighter = self.fighters[index].restored();
            self.fighters[index] = fighter;
            let Some(creature) = self
                .creatures
                .iter_mut()
                .find(|creature| creature.id == fighter.creature_id)
            else {
                continue;
            };
            creature.position = fighter.home;
            creature.facing = fighter.home_facing;
            events.push(SimulationEvent::CreatureMoved {
                creature_id: creature.id,
                position: creature.position,
                facing: creature.facing,
                speed: 0.0,
            });
            events.push(SimulationEvent::CreatureActionChanged {
                creature_id: creature.id,
                action: CreatureAction::Idle,
            });
        }
    }

    fn damage_player(&mut self, amount: u32, events: &mut Vec<SimulationEvent>) {
        if !self.player_is_alive() {
            return;
        }
        self.player.health = self.player.health.saturating_sub(amount);
        events.push(SimulationEvent::PlayerDamaged {
            amount,
            health: self.player.health,
        });
        if self.player.health > 0 {
            return;
        }
        self.player.respawn_ticks_left = PLAYER_RESPAWN_TICKS;
        self.player.attack_ticks_left = 0;
        self.player.attack_swing = None;
        self.set_guard(false, events);
        self.player.stagger_ticks_left = 0;
        self.player.grabbed_by = None;
        self.player.shove_ticks_left = 0;
        self.player.moving = false;
        self.opening = None;
        if let Some(container_id) = self.open_container.take() {
            events.push(SimulationEvent::ContainerClosed { container_id });
        }
        events.push(SimulationEvent::PlayerDied);
    }

    fn can_guard(&self) -> bool {
        self.equipped_shield().is_some() && self.player.stamina.allows_guarding()
    }

    fn equipped_shield(&self) -> Option<ShieldGuard> {
        self.player
            .loadout
            .equipped(EquipmentSlot::OffHand)
            .and_then(|shield| shield_guard(shield.kind))
    }

    fn set_guard(&mut self, raised: bool, events: &mut Vec<SimulationEvent>) {
        if self.player.guarding == raised {
            return;
        }
        self.player.guarding = raised;
        events.push(SimulationEvent::PlayerGuardChanged { raised });
    }

    fn shield_facing(&self, from: GroundVector) -> Option<ShieldGuard> {
        self.equipped_shield().filter(|_| {
            self.player.guarding
                && within_arc(
                    self.player.position,
                    self.player.facing,
                    from,
                    f32::INFINITY,
                    PLAYER_GUARD_ARC_COSINE,
                )
        })
    }

    fn strike_player(
        &mut self,
        attacker: CreatureId,
        from: GroundVector,
        amount: u32,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(shield) = self.shield_facing(from) else {
            if self.player_is_alive() {
                events.push(SimulationEvent::WeaponHitBody {
                    striker: Striker::Creature(attacker),
                    weapon: DESERTER_WEAPON,
                    position: self.player.position,
                });
            }
            self.damage_player(amount, events);
            return;
        };
        self.block_with_shield(attacker, Some(DESERTER_WEAPON), shield, events);
        self.damage_player(shield.damage_through(amount), events);
    }

    fn block_with_shield(
        &mut self,
        attacker: CreatureId,
        weapon: Option<ItemKind>,
        shield: ShieldGuard,
        events: &mut Vec<SimulationEvent>,
    ) {
        self.player
            .stamina
            .spend_percent(shield.stamina_cost_percent);
        events.push(SimulationEvent::PlayerBlocked {
            creature_id: attacker,
            weapon,
            position: self.player.position,
        });
        events.push(SimulationEvent::StaminaChanged {
            stamina: self.player.stamina.fraction(),
            exhausted: self.player.stamina.is_exhausted(),
        });
        if self.player.stamina.is_exhausted() {
            self.set_guard(false, events);
            self.player.stagger_ticks_left = PLAYER_GUARD_BREAK_TICKS;
            self.player.moving = false;
            events.push(SimulationEvent::PlayerGuardBroken);
        }
    }

    fn grab_player(
        &mut self,
        creature_id: CreatureId,
        grabber: GroundVector,
        events: &mut Vec<SimulationEvent>,
    ) {
        if self.player.attack_ticks_left > 0 {
            self.player.attack_ticks_left = 0;
            self.player.attack_swing = None;
            events.push(SimulationEvent::PlayerAttackFinished);
        }
        self.set_guard(false, events);
        self.player.moving = false;
        self.player.grabbed_by = Some(creature_id);
        self.player.facing = (grabber - self.player.position).normalized();
        events.push(SimulationEvent::PlayerGrabbed {
            creature_id,
            facing: self.player.facing,
        });
    }

    fn release_player(&mut self, creature_id: CreatureId, events: &mut Vec<SimulationEvent>) {
        if self.player.grabbed_by == Some(creature_id) {
            self.player.grabbed_by = None;
            events.push(SimulationEvent::PlayerReleased);
        }
    }

    fn shove_off(&mut self, creature_id: CreatureId, events: &mut Vec<SimulationEvent>) {
        self.player.shove_ticks_left = PLAYER_SHOVE_TICKS;
        events.push(SimulationEvent::PlayerShoved { creature_id });
    }

    fn bite_player(
        &mut self,
        creature_id: CreatureId,
        fighter: &mut Fighter,
        events: &mut Vec<SimulationEvent>,
    ) {
        events.push(SimulationEvent::PlayerBitten { creature_id });
        self.damage_player(DESERTER_BITE_DAMAGE, events);
        let healed = DESERTER_BITE_DAMAGE.min(DESERTER_MAX_HEALTH - fighter.health);
        fighter.health += healed;
        events.push(SimulationEvent::CreatureHealed {
            creature_id,
            amount: healed,
            health: fighter.health,
        });
        self.release_player(creature_id, events);
    }

    fn resolve_player_strike(
        &mut self,
        weapon: ItemKind,
        swing: WeaponSwing,
        events: &mut Vec<SimulationEvent>,
    ) {
        let origin = self.player.position;
        let facing = self.player.facing;
        let reach = swing.reach;
        let struck: Vec<(CreatureId, GroundVector, bool)> = self
            .creatures
            .iter()
            .filter(|creature| !creature.hidden)
            .filter(|creature| {
                within_arc(
                    origin,
                    facing,
                    creature.position,
                    reach + creature.kind.body_radius(),
                    STRIKE_ARC_COSINE,
                )
            })
            .filter_map(|creature| {
                let fighter = self.fighter(creature.id)?;
                let blocked = fighter.blocks_from(creature.position, creature.facing, origin);
                Some((creature.id, creature.position, blocked))
            })
            .collect();
        for (creature_id, position, blocked) in struck {
            if blocked {
                events.push(SimulationEvent::CreatureBlocked {
                    creature_id,
                    weapon,
                    position,
                });
                self.wear_down_guard(
                    creature_id,
                    DESERTER_SHIELD_GUARD.damage_through(swing.damage),
                    events,
                );
                self.push_back_from_block(creature_id, swing.heavy);
                if swing.guard_break_percent > 0 && self.dice.chance(swing.guard_break_percent) {
                    self.break_guard(creature_id, events);
                }
            } else {
                events.push(SimulationEvent::WeaponHitBody {
                    striker: Striker::Player,
                    weapon,
                    position,
                });
                self.damage_creature(creature_id, swing.damage, events);
            }
        }
    }

    fn push_back_from_block(&mut self, creature_id: CreatureId, heavy: bool) {
        let Some(creature) = self.creature(creature_id).copied() else {
            return;
        };
        let Some(fighter) = self
            .fighters
            .iter_mut()
            .find(|fighter| fighter.creature_id == creature_id)
        else {
            return;
        };
        if fighter.action != CreatureAction::Guard {
            return;
        }
        let away = (creature.position - self.player.position).normalized();
        let direction = if away.length() > 0.0 {
            away
        } else {
            creature.facing * -1.0
        };
        let distance = if heavy {
            DESERTER_HEAVY_BLOCK_PUSHBACK_DISTANCE
        } else {
            DESERTER_BLOCK_PUSHBACK_DISTANCE
        };
        fighter.pushback_ticks_left = DESERTER_BLOCK_PUSHBACK_TICKS + 1;
        fighter.pushback_step = direction * (distance / DESERTER_BLOCK_PUSHBACK_TICKS as f32);
    }

    fn wear_down_guard(
        &mut self,
        creature_id: CreatureId,
        amount: u32,
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(fighter) = self.fighter(creature_id) else {
            return;
        };
        let health_left = fighter.health.saturating_sub(amount);
        if health_left <= DESERTER_DESPERATE_HEALTH {
            self.damage_creature(creature_id, amount, events);
            return;
        }
        if let Some(fighter) = self
            .fighters
            .iter_mut()
            .find(|fighter| fighter.creature_id == creature_id)
        {
            fighter.health = health_left;
        }
        events.push(SimulationEvent::CreatureDamaged {
            creature_id,
            amount,
            health: health_left,
        });
    }

    fn break_guard(&mut self, creature_id: CreatureId, events: &mut Vec<SimulationEvent>) {
        let Some(fighter) = self
            .fighters
            .iter_mut()
            .find(|fighter| fighter.creature_id == creature_id)
        else {
            return;
        };
        if fighter.action != CreatureAction::Guard {
            return;
        }
        fighter.action = CreatureAction::GuardBroken;
        fighter.ticks_left = DESERTER_GUARD_BROKEN_TICKS;
        events.push(SimulationEvent::CreatureActionChanged {
            creature_id,
            action: CreatureAction::GuardBroken,
        });
    }

    fn damage_creature(
        &mut self,
        creature_id: CreatureId,
        amount: u32,
        events: &mut Vec<SimulationEvent>,
    ) {
        let (position, facing) = self
            .creature(creature_id)
            .map_or((GroundVector::ZERO, GroundVector::ZERO), |creature| {
                (creature.position, creature.facing)
            });
        let Some(fighter) = self
            .fighters
            .iter_mut()
            .find(|fighter| fighter.creature_id == creature_id)
        else {
            return;
        };
        fighter.health = fighter.health.saturating_sub(amount);
        events.push(SimulationEvent::CreatureDamaged {
            creature_id,
            amount,
            health: fighter.health,
        });
        if fighter.health == 0 {
            let loot = fighter
                .dropped_weapons
                .unwrap_or_else(|| deserter_weapon_drops(position, facing));
            self.fighters
                .retain(|fighter| fighter.creature_id != creature_id);
            self.creatures.retain(|creature| creature.id != creature_id);
            self.release_player(creature_id, events);
            events.push(SimulationEvent::CreatureDied {
                creature_id,
                position,
            });
            for ground_item in loot {
                self.ground_items.push(ground_item);
                events.push(SimulationEvent::ItemDropped {
                    item: ground_item.item,
                    position: ground_item.position,
                    from: position,
                });
            }
            return;
        }
        let action = if !fighter.desperate && fighter.health <= DESERTER_DESPERATE_HEALTH {
            fighter.desperate = true;
            fighter.breath = DESERTER_STRIKES_PER_BREATH;
            fighter.ticks_left = DESERTER_DISARM_TICKS;
            fighter.dropped_weapons = Some(deserter_weapon_drops(position, facing));
            CreatureAction::Disarm
        } else {
            fighter.ticks_left = DESERTER_FLINCH_TICKS;
            CreatureAction::Flinch
        };
        fighter.action = action;
        events.push(SimulationEvent::CreatureActionChanged {
            creature_id,
            action,
        });
        self.release_player(creature_id, events);
    }

    fn swing_to_parry(&mut self, fighter: &Fighter, creature: &Creature) -> Option<u32> {
        let (_, swing) = self.player.attack_swing?;
        let elapsed = swing.duration_ticks - self.player.attack_ticks_left;
        let sees_the_blow_coming = elapsed == DESERTER_REACTION_TICKS
            && fighter.can_raise_shield_in_time()
            && within_arc(
                self.player.position,
                self.player.facing,
                creature.position,
                swing.reach + creature.kind.body_radius() + DESERTER_PERCEPTION_MARGIN,
                STRIKE_ARC_COSINE,
            );
        (sees_the_blow_coming && self.dice.chance(DESERTER_REACT_TO_SWING_PERCENT))
            .then_some(self.player.attack_ticks_left + DESERTER_GUARD_LINGER_TICKS)
    }

    fn advance_fighters(&mut self, events: &mut Vec<SimulationEvent>) {
        let ids: Vec<CreatureId> = self
            .fighters
            .iter()
            .map(|fighter| fighter.creature_id)
            .collect();
        for creature_id in ids {
            self.advance_fighter(creature_id, events);
        }
    }

    fn advance_fighter(&mut self, creature_id: CreatureId, events: &mut Vec<SimulationEvent>) {
        let (Some(&fighter), Some(&creature)) =
            (self.fighter(creature_id), self.creature(creature_id))
        else {
            return;
        };
        let mut fighter = fighter;
        let mut creature = creature;
        let player = self.player.position;
        let before = creature;
        let previous_action = fighter.action;
        let mut speed = 0.0;
        if self.player_is_alive() {
            if fighter.is_aiming() {
                creature = creature.turned_toward(player, DESERTER_TURN_SPEED * TICK_SECONDS);
            }
            let distance = creature.position.distance_to(player);
            let notices_player = distance <= DESERTER_WATCH_RANGE
                && self.has_line_of_sight(creature.position, player);
            let rested_action = if notices_player {
                CreatureAction::Approach
            } else {
                CreatureAction::Idle
            };
            fighter.ticks_left = fighter.ticks_left.saturating_sub(1);
            if let Some(guard_ticks) = self.swing_to_parry(&fighter, &creature) {
                fighter.action = CreatureAction::Guard;
                fighter.ticks_left = fighter.ticks_left.max(guard_ticks);
            }
            match fighter.action {
                CreatureAction::Idle => fighter.action = rested_action,
                CreatureAction::Approach if distance > DESERTER_GIVE_UP_RANGE => {
                    fighter.action = CreatureAction::Idle;
                }
                CreatureAction::Approach
                    if fighter.desperate && distance <= DESERTER_LUNGE_RANGE =>
                {
                    if fighter.breath == 0 {
                        fighter.action = CreatureAction::Winded;
                        fighter.ticks_left = DESERTER_WINDED_TICKS;
                    } else {
                        fighter.action = CreatureAction::Crouch;
                        fighter.ticks_left = DESERTER_CROUCH_TICKS;
                    }
                }
                CreatureAction::Approach
                    if !fighter.desperate && distance <= DESERTER_ENGAGE_RANGE =>
                {
                    if fighter.breath == 0 {
                        fighter.action = CreatureAction::Winded;
                        fighter.ticks_left = DESERTER_WINDED_TICKS;
                    } else {
                        fighter.action = CreatureAction::WindUp;
                        fighter.ticks_left = DESERTER_WINDUP_TICKS;
                    }
                }
                CreatureAction::Approach => {
                    let pace = if fighter.desperate {
                        DESERTER_DESPERATE_SPEED
                    } else {
                        DESERTER_GUARD_WALK_SPEED
                    };
                    let toward = (player - creature.position).normalized();
                    let wanted = creature.position + toward * (pace * TICK_SECONDS);
                    creature.position =
                        self.resolve_circle(wanted, DESERTER_BODY_RADIUS, Some(creature_id));
                    speed = pace;
                }
                CreatureAction::Disarm if fighter.ticks_left == 0 => {
                    fighter.action = rested_action;
                }
                CreatureAction::Crouch if fighter.ticks_left == 0 => {
                    fighter.breath = fighter.breath.saturating_sub(1);
                    fighter.action = CreatureAction::Lunge;
                    fighter.ticks_left = DESERTER_LUNGE_TICKS;
                }
                CreatureAction::Lunge if distance <= DESERTER_GRAB_REACH => {
                    if let Some(shield) = self.shield_facing(creature.position) {
                        self.block_with_shield(creature_id, None, shield, events);
                        fighter.action = CreatureAction::Stumble;
                        fighter.ticks_left = DESERTER_STUMBLE_TICKS;
                    } else {
                        let toward = (player - creature.position).normalized();
                        creature.position = self.resolve_circle(
                            player - toward * DESERTER_GRAB_HOLD_DISTANCE,
                            DESERTER_BODY_RADIUS,
                            Some(creature_id),
                        );
                        creature.facing = toward;
                        self.grab_player(creature_id, creature.position, events);
                        fighter.action = CreatureAction::Grab;
                        fighter.ticks_left = DESERTER_GRAB_TICKS;
                    }
                }
                CreatureAction::Lunge if fighter.ticks_left == 0 => {
                    fighter.action = CreatureAction::Stumble;
                    fighter.ticks_left = DESERTER_STUMBLE_TICKS;
                }
                CreatureAction::Lunge => {
                    let wanted =
                        creature.position + creature.facing * (DESERTER_LUNGE_SPEED * TICK_SECONDS);
                    creature.position =
                        self.resolve_circle(wanted, DESERTER_BODY_RADIUS, Some(creature_id));
                    speed = DESERTER_LUNGE_SPEED;
                }
                CreatureAction::Grab if fighter.ticks_left == 0 => {
                    self.bite_player(creature_id, &mut fighter, events);
                    if self.player_is_alive() {
                        self.shove_off(creature_id, events);
                        fighter.action = CreatureAction::Shoved;
                        fighter.ticks_left = DESERTER_SHOVED_TICKS;
                    } else {
                        fighter.action = CreatureAction::Stumble;
                        fighter.ticks_left = DESERTER_STUMBLE_TICKS;
                    }
                }
                CreatureAction::Shoved if fighter.ticks_left == 0 => {
                    if fighter.breath == 0 {
                        fighter.action = CreatureAction::Winded;
                        fighter.ticks_left = DESERTER_WINDED_TICKS;
                    } else {
                        fighter.action = rested_action;
                    }
                }
                CreatureAction::Shoved
                    if fighter.ticks_left >= DESERTER_SHOVED_TICKS - DESERTER_SHOVE_SLIDE_TICKS =>
                {
                    let shove_speed = DESERTER_SHOVE_DISTANCE
                        / (DESERTER_SHOVE_SLIDE_TICKS as f32 * TICK_SECONDS);
                    let wanted = creature.position - creature.facing * (shove_speed * TICK_SECONDS);
                    creature.position =
                        self.resolve_circle(wanted, DESERTER_BODY_RADIUS, Some(creature_id));
                    speed = shove_speed;
                }
                CreatureAction::Stumble if fighter.ticks_left == 0 => {
                    if fighter.breath == 0 {
                        fighter.action = CreatureAction::Winded;
                        fighter.ticks_left = DESERTER_WINDED_TICKS;
                    } else {
                        fighter.action = rested_action;
                    }
                }
                CreatureAction::WindUp if fighter.ticks_left == 0 => {
                    let landed = within_arc(
                        creature.position,
                        creature.facing,
                        player,
                        DESERTER_STRIKE_REACH,
                        DESERTER_STRIKE_ARC_COSINE,
                    );
                    events.push(SimulationEvent::CreatureStruck {
                        creature_id,
                        landed,
                    });
                    fighter.breath = fighter.breath.saturating_sub(1);
                    fighter.action = CreatureAction::Recover;
                    fighter.ticks_left = DESERTER_RECOVERY_TICKS;
                    if landed {
                        self.strike_player(
                            creature_id,
                            creature.position,
                            DESERTER_STRIKE_DAMAGE,
                            events,
                        );
                    }
                }
                CreatureAction::Recover if fighter.ticks_left == 0 => {
                    if fighter.breath == 0 {
                        fighter.action = CreatureAction::Winded;
                        fighter.ticks_left = DESERTER_WINDED_TICKS;
                    } else if self.dice.chance(DESERTER_GUARD_AFTER_STRIKE_PERCENT) {
                        fighter.action = CreatureAction::Guard;
                        fighter.ticks_left = DESERTER_GUARD_TICKS;
                    } else {
                        fighter.action = rested_action;
                    }
                }
                CreatureAction::Guard if fighter.ticks_left == 0 => {
                    fighter.action = rested_action;
                }
                CreatureAction::Winded if fighter.ticks_left == 0 => {
                    fighter.breath = DESERTER_STRIKES_PER_BREATH;
                    fighter.action = rested_action;
                }
                CreatureAction::Flinch | CreatureAction::GuardBroken if fighter.ticks_left == 0 => {
                    fighter.action = rested_action;
                }
                _ => {}
            }
            if fighter.pushback_ticks_left > 0 {
                fighter.pushback_ticks_left -= 1;
                if fighter.pushback_ticks_left < DESERTER_BLOCK_PUSHBACK_TICKS {
                    let wanted = creature.position + fighter.pushback_step;
                    creature.position =
                        self.resolve_circle(wanted, DESERTER_BODY_RADIUS, Some(creature_id));
                    speed = fighter.pushback_step.length() / TICK_SECONDS;
                }
            }
        } else {
            fighter.action = CreatureAction::Idle;
            fighter.ticks_left = 0;
            fighter.pushback_ticks_left = 0;
        }
        if creature != before {
            events.push(SimulationEvent::CreatureMoved {
                creature_id,
                position: creature.position,
                facing: creature.facing,
                speed,
            });
        }
        if fighter.action != previous_action {
            events.push(SimulationEvent::CreatureActionChanged {
                creature_id,
                action: fighter.action,
            });
        }
        if let Some(slot) = self
            .fighters
            .iter_mut()
            .find(|slot| slot.creature_id == creature_id)
        {
            *slot = fighter;
        }
        if let Some(slot) = self
            .creatures
            .iter_mut()
            .find(|slot| slot.id == creature_id)
        {
            *slot = creature;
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
        } else if self.player.guarding {
            self.player.stamina.hold_tick();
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
        let aim = requested_aim(commands);
        let gait = self.permitted_gait(requested_gait);
        if self.opening.is_some() {
            self.set_guard(false, &mut events);
            reject_busy_commands(commands, &mut events);
            self.advance_opening(&mut events);
            return events;
        }
        if self.player.grabbed_by.is_some() {
            reject_busy_commands(commands, &mut events);
            return events;
        }
        if self.player.shove_ticks_left > 0 {
            reject_busy_commands(commands, &mut events);
            self.player.shove_ticks_left -= 1;
            if self.player.shove_ticks_left == 0 {
                events.push(SimulationEvent::PlayerShoveFinished);
            }
            return events;
        }
        if self.player.attack_ticks_left > 0 {
            reject_busy_commands(commands, &mut events);
            self.player.attack_ticks_left -= 1;
            self.advance_lunge(&mut events);
            if let Some((weapon, swing)) = self.player.attack_swing
                && self.player.attack_ticks_left == swing.ticks_left_at_strike()
            {
                self.resolve_player_strike(weapon, swing, &mut events);
            }
            if self.player.attack_ticks_left == 0 {
                self.player.attack_swing = None;
                events.push(SimulationEvent::PlayerAttackFinished);
            }
            return events;
        }
        if self.player.stagger_ticks_left > 0 {
            reject_busy_commands(commands, &mut events);
            self.player.stagger_ticks_left -= 1;
            return events;
        }
        if let Some(occupancy) = self.player.seated_at {
            match occupancy.phase {
                SeatPhase::Approaching => {
                    if !direction.is_zero() {
                        self.player.seated_at = None;
                    } else {
                        self.advance_seat_approach(&mut events);
                        return events;
                    }
                }
                SeatPhase::SittingDown { .. } | SeatPhase::StandingUp { .. } => {
                    self.advance_seat_transition(&mut events);
                    return events;
                }
                SeatPhase::Seated => {
                    if !direction.is_zero() || commands.contains(&PlayerCommand::Interact) {
                        self.start_standing_up(&mut events);
                        return events;
                    }
                }
            }
        }
        let was_seated = self.player.seated_at.is_some();
        for command in commands {
            match *command {
                PlayerCommand::EquipItem { item_id } => {
                    self.equip_from_inventory(item_id, &mut events);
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
                    self.equip_from_container(container_id, item_id, &mut events);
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
                    self.unequip_to_slot(slot, target_slot, &mut events);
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
                PlayerCommand::Move { .. }
                | PlayerCommand::Aim { .. }
                | PlayerCommand::Attack
                | PlayerCommand::HeavyAttack
                | PlayerCommand::Guard => {}
            }
        }
        if self.player.seated_at.is_some() || was_seated {
            return events;
        }
        let swing_kind = if commands.contains(&PlayerCommand::HeavyAttack) {
            Some(heavy_weapon_swing as fn(ItemKind) -> Option<WeaponSwing>)
        } else if commands.contains(&PlayerCommand::Attack) {
            Some(weapon_swing as fn(ItemKind) -> Option<WeaponSwing>)
        } else {
            None
        };
        if let Some(swing_of) = swing_kind {
            let weapon = self.player.loadout.equipped(EquipmentSlot::Weapon);
            match weapon.and_then(|weapon| swing_of(weapon.kind).map(|swing| (weapon, swing))) {
                Some((_, swing)) if swing.heavy && self.player.stamina.is_exhausted() => {
                    events.push(SimulationEvent::AttackRejected {
                        reason: AttackError::Exhausted,
                    });
                }
                Some((weapon, swing)) => {
                    let swing_direction = if aim.is_some() {
                        GroundVector::ZERO
                    } else {
                        direction
                    };
                    self.start_attack(swing_direction, weapon.kind, swing, &mut events);
                    return events;
                }
                None => events.push(SimulationEvent::AttackRejected {
                    reason: AttackError::NoWeaponEquipped,
                }),
            }
        }
        let guard_wanted = commands.contains(&PlayerCommand::Guard) && self.can_guard();
        self.set_guard(guard_wanted, &mut events);
        let gait = if self.player.guarding {
            Gait::Walk
        } else {
            gait
        };
        if direction.is_zero() {
            if let Some(aim) = aim {
                self.turn_toward_aim(aim, &mut events);
            }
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
        let heading = direction.normalized();
        let aiming = aim.filter(|_| gait == Gait::Walk);
        let base_speed = if self.player.guarding {
            PLAYER_GUARD_WALK_SPEED
        } else {
            gait.speed()
        };
        let speed = match aiming {
            Some(aim) => {
                self.player.facing = self
                    .player
                    .facing
                    .turned_toward(aim, self.turn_speed() * TICK_SECONDS);
                base_speed * stride_speed_factor(self.player.facing, heading)
            }
            None => {
                self.player.facing = heading;
                base_speed
            }
        };
        let wanted = self.player.position + heading * (speed * TICK_SECONDS);
        self.player.position = self.resolve_collisions(wanted);
        events.push(SimulationEvent::PlayerMoved {
            position: self.player.position,
            facing: self.player.facing,
            heading,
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

    fn advance_lunge(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some((_, swing)) = self.player.attack_swing else {
            return;
        };
        let step = swing
            .lunge
            .step_at(swing.duration_ticks - self.player.attack_ticks_left);
        if step <= 0.0 {
            return;
        }
        let wanted = self.player.position + self.player.facing * step;
        self.player.position = self.resolve_collisions(wanted);
        events.push(SimulationEvent::PlayerLunged {
            position: self.player.position,
        });
    }

    fn turn_speed(&self) -> f32 {
        if self.player.guarding {
            PLAYER_GUARD_TURN_SPEED
        } else {
            PLAYER_TURN_SPEED
        }
    }

    fn turn_toward_aim(&mut self, aim: GroundVector, events: &mut Vec<SimulationEvent>) {
        let turned = self
            .player
            .facing
            .turned_toward(aim, self.turn_speed() * TICK_SECONDS);
        if turned == self.player.facing {
            return;
        }
        self.player.facing = turned;
        events.push(SimulationEvent::PlayerTurned { facing: turned });
    }

    fn resolve_collisions(&self, wanted: GroundVector) -> GroundVector {
        self.resolve_circle_skipping(wanted, PLAYER_RADIUS, None, None)
    }

    fn resolve_circle(
        &self,
        wanted: GroundVector,
        radius: f32,
        mover: Option<CreatureId>,
    ) -> GroundVector {
        self.resolve_circle_skipping(wanted, radius, mover, None)
    }

    fn resolve_circle_skipping(
        &self,
        wanted: GroundVector,
        radius: f32,
        mover: Option<CreatureId>,
        skip_prop: Option<usize>,
    ) -> GroundVector {
        let player_body = mover.map(|_| {
            Obstacle::new(
                self.player.position,
                0.0,
                Collider::Circle {
                    radius: PLAYER_RADIUS,
                },
            )
        });
        let blockers: Vec<Obstacle> = self
            .obstacles
            .iter()
            .copied()
            .chain(self.containers.iter().filter_map(Container::obstacle))
            .chain(
                self.creatures
                    .iter()
                    .filter(|creature| !creature.hidden && Some(creature.id) != mover)
                    .map(Creature::obstacle),
            )
            .chain(self.layout.walls().iter().copied())
            .chain(
                self.props
                    .iter()
                    .enumerate()
                    .filter(|&(index, _)| Some(index) != skip_prop)
                    .flat_map(|(_, prop)| prop.obstacles()),
            )
            .chain(self.villagers.iter().map(Villager::obstacle))
            .chain(player_body)
            .filter(|blocker| blocker.position.distance_to(wanted) < COLLISION_REACH)
            .collect();
        let mut position = wanted;
        for _ in 0..COLLISION_PASSES {
            let mut moved = false;
            for blocker in &blockers {
                let correction = blocker.push_out(position, radius);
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

    fn equip_from_inventory(&mut self, item_id: ItemInstanceId, events: &mut Vec<SimulationEvent>) {
        let Some(slot_index) = self.player.inventory.find_slot(item_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInInventory,
            });
            return;
        };
        let item = self
            .player
            .inventory
            .get(slot_index)
            .expect("checked slot index above");
        let frees_a_slot = self.player.loadout.equipped(item.slot()).is_none();
        let Some(hand) = self.free_hand_for(item, frees_a_slot) else {
            reject_full_inventory(events);
            return;
        };
        let _ = self.player.inventory.remove(item_id);
        let slot = item.slot();
        let replaced = self.player.loadout.equip(item);
        if let Some(previous) = replaced {
            let _ = self.player.inventory.place_at(slot_index, previous);
        }
        events.push(SimulationEvent::ItemEquipped {
            slot,
            item,
            replaced,
        });
        self.stow_in_alforje(hand, events);
    }

    fn free_hand_for(
        &self,
        item: EquipmentItem,
        frees_a_slot: bool,
    ) -> Option<Option<EquipmentSlot>> {
        let hand = self.player.loadout.hand_in_the_way(item);
        if hand.is_some() && !frees_a_slot && self.player.inventory.is_full() {
            return None;
        }
        Some(hand)
    }

    fn stow_in_alforje(&mut self, hand: Option<EquipmentSlot>, events: &mut Vec<SimulationEvent>) {
        let Some(slot) = hand else {
            return;
        };
        let Some(item) = self.player.loadout.unequip(slot) else {
            return;
        };
        self.player
            .inventory
            .add(item)
            .expect("checked room in the alforje before equipping");
        events.push(SimulationEvent::SlotUnequipped { slot, item });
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
        SimulationEvent::ItemDropped {
            item,
            position,
            from: self.player.position,
        }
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
        events.push(SimulationEvent::ItemDropped {
            item,
            position,
            from: self.player.position,
        });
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
        swing: WeaponSwing,
        events: &mut Vec<SimulationEvent>,
    ) {
        if !direction.is_zero() {
            self.player.facing = direction.normalized();
        }
        self.player.moving = false;
        self.set_guard(false, events);
        self.player.attack_ticks_left = swing.duration_ticks;
        self.player.attack_swing = Some((weapon, swing));
        if swing.stamina_cost_percent > 0 {
            self.player
                .stamina
                .spend_percent(swing.stamina_cost_percent);
            events.push(SimulationEvent::StaminaChanged {
                stamina: self.player.stamina.fraction(),
                exhausted: self.player.stamina.is_exhausted(),
            });
        }
        events.push(SimulationEvent::PlayerAttacked {
            facing: self.player.facing,
            weapon,
            heavy: swing.heavy,
        });
    }

    fn interact_with_nearest(&mut self, events: &mut Vec<SimulationEvent>) {
        match self.interaction_target() {
            Some(InteractionTarget::StandUp) => self.start_standing_up(events),
            Some(InteractionTarget::Seat(prop_index)) => self.sit_down(prop_index, events),
            Some(InteractionTarget::Container(_)) => self.open_or_toggle_nearest_container(events),
            _ => events.push(self.pickup_nearest_item()),
        }
    }

    fn sit_down(&mut self, prop_index: usize, events: &mut Vec<SimulationEvent>) {
        self.set_guard(false, events);
        if let Some(container_id) = self.open_container.take() {
            events.push(SimulationEvent::ContainerClosed { container_id });
        }
        self.player.seated_at = Some(SeatOccupancy {
            prop_index,
            phase: SeatPhase::Approaching,
        });
        self.advance_seat_approach(events);
    }

    fn advance_seat_approach(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some(occupancy) = self.player.seated_at else {
            return;
        };
        let prop = self.props[occupancy.prop_index];
        let target = prop.seat_approach_position();
        let facing = prop.seat_facing();
        let to_target = target - self.player.position;
        let distance = to_target.length();
        if distance > SEAT_APPROACH_ARRIVAL {
            let from_bench = self.player.position - prop.position;
            let in_front = from_bench.dot(facing) > 0.05;
            let waypoint = if in_front {
                target
            } else {
                let side = GroundVector::new(-facing.z, facing.x);
                let side_sign = if from_bench.dot(side) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let half_span = match prop.kind.collider() {
                    Collider::Circle { radius } => radius,
                    Collider::Box { half_extents } => half_extents.x.max(half_extents.z),
                };
                GroundVector::new(
                    prop.position.x
                        + side.x * side_sign * (half_span + SEAT_SIDE_CLEARANCE)
                        + facing.x * 0.35,
                    prop.position.z
                        + side.z * side_sign * (half_span + SEAT_SIDE_CLEARANCE)
                        + facing.z * 0.35,
                )
            };
            let delta = waypoint - self.player.position;
            let heading = delta.normalized();
            let step = (PLAYER_WALK_SPEED * TICK_SECONDS).min(delta.length());
            let wanted = self.player.position + heading * step;
            let skip = in_front.then_some(occupancy.prop_index);
            self.player.position = self.resolve_circle_skipping(wanted, PLAYER_RADIUS, None, skip);
            self.player.facing = heading;
            self.player.moving = true;
            self.player.gait = Gait::Walk;
            events.push(SimulationEvent::PlayerMoved {
                position: self.player.position,
                facing: self.player.facing,
                heading,
                gait: Gait::Walk,
            });
            return;
        }
        self.player.position = target;
        if self.player.moving {
            self.player.moving = false;
            events.push(SimulationEvent::PlayerStopped { position: target });
        }
        if self.player.facing.dot(facing) < SEAT_APPROACH_FACING_COSINE {
            self.player.facing = self
                .player
                .facing
                .turned_toward(facing, PLAYER_TURN_SPEED * TICK_SECONDS);
            events.push(SimulationEvent::PlayerTurned {
                facing: self.player.facing,
            });
            return;
        }
        self.player.facing = facing;
        self.player.seated_at = Some(SeatOccupancy {
            phase: SeatPhase::SittingDown {
                ticks_left: PLAYER_SIT_DOWN_TICKS,
            },
            ..occupancy
        });
        events.push(SimulationEvent::PlayerSittingDown {
            position: target,
            facing,
        });
    }

    fn start_standing_up(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some(occupancy) = self.player.seated_at.as_mut() else {
            return;
        };
        if occupancy.phase != SeatPhase::Seated {
            return;
        }
        occupancy.phase = SeatPhase::StandingUp {
            ticks_left: PLAYER_STAND_UP_TICKS,
        };
        events.push(SimulationEvent::PlayerStandingUp {
            position: self.player.position,
            facing: self.player.facing,
        });
    }

    fn advance_seat_transition(&mut self, events: &mut Vec<SimulationEvent>) {
        let Some(occupancy) = self.player.seated_at else {
            return;
        };
        match occupancy.phase {
            SeatPhase::SittingDown { ticks_left } => {
                let next_ticks = ticks_left.saturating_sub(1);
                if next_ticks == 0 {
                    self.player.seated_at = Some(SeatOccupancy {
                        phase: SeatPhase::Seated,
                        ..occupancy
                    });
                    events.push(SimulationEvent::PlayerSatDown {
                        position: self.player.position,
                        facing: self.player.facing,
                    });
                } else {
                    self.player.seated_at = Some(SeatOccupancy {
                        phase: SeatPhase::SittingDown {
                            ticks_left: next_ticks,
                        },
                        ..occupancy
                    });
                }
            }
            SeatPhase::StandingUp { ticks_left } => {
                let next_ticks = ticks_left.saturating_sub(1);
                if next_ticks == 0 {
                    self.player.seated_at = None;
                    events.push(SimulationEvent::PlayerStoodUp {
                        position: self.player.position,
                        facing: self.player.facing,
                    });
                } else {
                    self.player.seated_at = Some(SeatOccupancy {
                        phase: SeatPhase::StandingUp {
                            ticks_left: next_ticks,
                        },
                        ..occupancy
                    });
                }
            }
            SeatPhase::Approaching | SeatPhase::Seated => {}
        }
    }

    fn nearest_seat_index_in_range(&self) -> Option<usize> {
        self.props
            .iter()
            .enumerate()
            .filter(|(_, prop)| prop.kind.is_seat())
            .filter_map(|(index, prop)| {
                let gap = (prop.distance_from_edge(self.player.position) - PLAYER_RADIUS).max(0.0);
                (gap <= SEAT_INTERACT_RANGE).then_some((index, gap))
            })
            .min_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(index, _)| index)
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
        events: &mut Vec<SimulationEvent>,
    ) {
        let Some(index) = self.is_container_open_and_in_range(container_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ContainerNotOpen,
            });
            return;
        };
        let Some(slot_index) = self.containers[index].inventory.find_slot(item_id) else {
            events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::ItemNotInContainer,
            });
            return;
        };
        let item = self.containers[index]
            .inventory
            .get(slot_index)
            .expect("checked slot index above");
        let Some(hand) = self.free_hand_for(item, false) else {
            reject_full_inventory(events);
            return;
        };
        let _ = self.containers[index].inventory.remove(item_id);
        let slot = item.slot();
        let replaced = self.player.loadout.equip(item);
        if let Some(previous) = replaced {
            let _ = self.containers[index]
                .inventory
                .place_at(slot_index, previous);
        }
        events.push(SimulationEvent::ItemEquipped {
            slot,
            item,
            replaced,
        });
        self.stow_in_alforje(hand, events);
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

    fn unequip_to_slot(
        &mut self,
        slot: EquipmentSlot,
        target_slot: usize,
        events: &mut Vec<SimulationEvent>,
    ) {
        if target_slot >= self.player.inventory.capacity() {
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
        match self.player.inventory.get(target_slot) {
            None => {
                let item = self
                    .player
                    .loadout
                    .unequip(slot)
                    .expect("checked non-empty slot above");
                let _ = self.player.inventory.place_at(target_slot, item);
                events.push(SimulationEvent::SlotUnequipped { slot, item });
            }
            Some(existing) if existing.slot() == slot => {
                let Some(hand) = self.free_hand_for(existing, false) else {
                    reject_full_inventory(events);
                    return;
                };
                let replaced = self.player.loadout.equip(existing);
                let old = replaced.expect("checked non-empty slot above");
                let _ = self.player.inventory.place_at(target_slot, old);
                events.push(SimulationEvent::ItemEquipped {
                    slot,
                    item: existing,
                    replaced: Some(old),
                });
                self.stow_in_alforje(hand, events);
            }
            Some(_) => events.push(SimulationEvent::EquipmentActionRejected {
                reason: EquipmentError::SlotOccupied,
            }),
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
                let Some(hand) = self.free_hand_for(existing, false) else {
                    reject_full_inventory(events);
                    return;
                };
                let replaced = self.player.loadout.equip(existing);
                let old = replaced.expect("checked non-empty slot above");
                let _ = self.containers[index].inventory.place_at(target_slot, old);
                events.push(SimulationEvent::ItemEquipped {
                    slot,
                    item: existing,
                    replaced: Some(old),
                });
                self.stow_in_alforje(hand, events);
            }
            Some(_) => {
                events.push(SimulationEvent::EquipmentActionRejected {
                    reason: EquipmentError::SlotOccupied,
                });
            }
        }
    }
}

fn requested_aim(commands: &[PlayerCommand]) -> Option<GroundVector> {
    commands.iter().rev().find_map(|command| match command {
        PlayerCommand::Aim { direction } if !direction.is_zero() => Some(direction.normalized()),
        _ => None,
    })
}

fn requested_movement(commands: &[PlayerCommand]) -> (GroundVector, Gait) {
    commands
        .iter()
        .rev()
        .find_map(|command| match command {
            PlayerCommand::Move { direction, gait } => Some((*direction, *gait)),
            PlayerCommand::Aim { .. }
            | PlayerCommand::Attack
            | PlayerCommand::HeavyAttack
            | PlayerCommand::Guard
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
        HALL_DESERTER_ID,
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

fn reject_full_inventory(events: &mut Vec<SimulationEvent>) {
    events.push(SimulationEvent::EquipmentActionRejected {
        reason: EquipmentError::InventoryFull,
    });
}
