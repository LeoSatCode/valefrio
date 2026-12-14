use serde::{Deserialize, Serialize};

use crate::{CreatureId, EquipmentItem, GroundItem, GroundVector, ItemInstanceId, ItemKind};

pub const PLAYER_MAX_HEALTH: u32 = 100;
pub const PLAYER_RESPAWN_TICKS: u32 = 180;
pub const STRIKE_ARC_COSINE: f32 = 0.35;
pub const DESERTER_SWORD: EquipmentItem = EquipmentItem {
    id: ItemInstanceId(201),
    kind: ItemKind::ShortSword,
    level: 1,
};
pub const DESERTER_SHIELD: EquipmentItem = EquipmentItem {
    id: ItemInstanceId(202),
    kind: ItemKind::CrackedShield,
    level: 1,
};
pub const DESERTER_WEAPON: ItemKind = DESERTER_SWORD.kind;
pub const DESERTER_WEAPON_DROP_FORWARD: f32 = 0.25;
pub const DESERTER_WEAPON_DROP_SIDE: f32 = 0.45;
pub const HEAVY_ATTACK_STAMINA_PERCENT: u32 = 35;
pub const HEAVY_ATTACK_GUARD_BREAK_PERCENT: u32 = 30;
pub const SHORT_SWORD_ATTACK_STAMINA_PERCENT: u32 = 15;
pub const GREAT_SWORD_ATTACK_STAMINA_PERCENT: u32 = 20;
pub const GREAT_SWORD_SWING: WeaponSwing = WeaponSwing {
    duration_ticks: 110,
    strike_tick: 42,
    damage: 35,
    reach: 2.2,
    heavy: false,
    stamina_cost_percent: GREAT_SWORD_ATTACK_STAMINA_PERCENT,
    guard_break_percent: 0,
    lunge: Lunge::NONE,
};
pub const SHORT_SWORD_SWING: WeaponSwing = WeaponSwing {
    duration_ticks: 92,
    strike_tick: 40,
    damage: 25,
    reach: 1.8,
    heavy: false,
    stamina_cost_percent: SHORT_SWORD_ATTACK_STAMINA_PERCENT,
    guard_break_percent: 0,
    lunge: Lunge::NONE,
};
pub const GREAT_SWORD_HEAVY_SWING: WeaponSwing = WeaponSwing {
    duration_ticks: 130,
    strike_tick: 68,
    damage: 55,
    reach: 2.3,
    heavy: true,
    stamina_cost_percent: HEAVY_ATTACK_STAMINA_PERCENT,
    guard_break_percent: HEAVY_ATTACK_GUARD_BREAK_PERCENT,
    lunge: Lunge::NONE,
};
pub const SHORT_SWORD_HEAVY_SWING: WeaponSwing = WeaponSwing {
    duration_ticks: 104,
    strike_tick: 53,
    damage: 40,
    reach: 1.8,
    heavy: true,
    stamina_cost_percent: HEAVY_ATTACK_STAMINA_PERCENT,
    guard_break_percent: HEAVY_ATTACK_GUARD_BREAK_PERCENT,
    lunge: Lunge {
        start_tick: 12,
        end_tick: 57,
        distance: 1.15,
    },
};
pub const PLAYER_GUARD_WALK_SPEED: f32 = 1.0;
pub const PLAYER_GUARD_ARC_COSINE: f32 = 0.3;
pub const PLAYER_GUARD_BREAK_TICKS: u32 = 45;
pub const PLAYER_SHOVE_TICKS: u32 = 30;
pub const CRACKED_SHIELD_GUARD: ShieldGuard = ShieldGuard {
    blocked_percent: 70,
    stamina_cost_percent: 40,
};
pub const DESERTER_MAX_HEALTH: u32 = 100;
pub const DESERTER_STRIKE_DAMAGE: u32 = 25;
pub const DESERTER_GUARD_WALK_SPEED: f32 = 0.9;
pub const DESERTER_ENGAGE_RANGE: f32 = 1.5;
pub const DESERTER_STRIKE_REACH: f32 = 1.9;
pub const DESERTER_STRIKE_ARC_COSINE: f32 = 0.5;
pub const DESERTER_WINDUP_TICKS: u32 = 60;
pub const DESERTER_AIM_LOCK_TICKS: u32 = 20;
pub const DESERTER_RECOVERY_TICKS: u32 = 80;
pub const DESERTER_WINDED_TICKS: u32 = 150;
pub const DESERTER_GUARD_TICKS: u32 = 90;
pub const DESERTER_GUARD_AFTER_STRIKE_PERCENT: u32 = 35;
pub const DESERTER_REACT_TO_SWING_PERCENT: u32 = 50;
pub const DESERTER_REACTION_TICKS: u32 = 12;
pub const DESERTER_GUARD_LINGER_TICKS: u32 = 20;
pub const DESERTER_PERCEPTION_MARGIN: f32 = 0.6;
pub const DESERTER_GUARD_ARC_COSINE: f32 = PLAYER_GUARD_ARC_COSINE;
pub const DESERTER_SHIELD_GUARD: ShieldGuard = CRACKED_SHIELD_GUARD;
pub const DESERTER_BLOCK_PUSHBACK_TICKS: u32 = 10;
pub const DESERTER_BLOCK_PUSHBACK_DISTANCE: f32 = 0.25;
pub const DESERTER_HEAVY_BLOCK_PUSHBACK_DISTANCE: f32 = 0.40;
pub const DESERTER_FLINCH_TICKS: u32 = 45;
pub const DESERTER_GUARD_BROKEN_TICKS: u32 = 80;
pub const DESERTER_STRIKES_PER_BREATH: u32 = 2;
pub const DESERTER_DESPERATE_HEALTH: u32 = 30;
pub const DESERTER_DISARM_TICKS: u32 = 90;
pub const DESERTER_DESPERATE_SPEED: f32 = 1.3;
pub const DESERTER_LUNGE_RANGE: f32 = 2.2;
pub const DESERTER_CROUCH_TICKS: u32 = 36;
pub const DESERTER_LUNGE_AIM_LOCK_TICKS: u32 = 10;
pub const DESERTER_LUNGE_SPEED: f32 = 6.0;
pub const DESERTER_LUNGE_TICKS: u32 = 25;
pub const DESERTER_GRAB_REACH: f32 = 0.9;
pub const DESERTER_GRAB_HOLD_DISTANCE: f32 = 0.7;
pub const DESERTER_GRAB_TICKS: u32 = 72;
pub const DESERTER_BITE_DAMAGE: u32 = 20;
pub const DESERTER_STUMBLE_TICKS: u32 = 60;
pub const DESERTER_SHOVED_TICKS: u32 = 60;
pub const DESERTER_SHOVE_SLIDE_TICKS: u32 = 24;
pub const DESERTER_SHOVE_DISTANCE: f32 = 1.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Striker {
    Player,
    Creature(CreatureId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreatureAction {
    Idle,
    Approach,
    WindUp,
    Recover,
    Guard,
    GuardBroken,
    Winded,
    Flinch,
    Disarm,
    Crouch,
    Lunge,
    Grab,
    Stumble,
    Shoved,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub creature_id: CreatureId,
    pub health: u32,
    pub action: CreatureAction,
    pub ticks_left: u32,
    pub breath: u32,
    pub desperate: bool,
    pub dropped_weapons: Option<[GroundItem; 2]>,
    pub pushback_ticks_left: u32,
    pub pushback_step: GroundVector,
    pub home: GroundVector,
    pub home_facing: GroundVector,
}

impl Fighter {
    pub fn deserter(
        creature_id: CreatureId,
        home: GroundVector,
        home_facing: GroundVector,
    ) -> Self {
        Self {
            creature_id,
            health: DESERTER_MAX_HEALTH,
            action: CreatureAction::Idle,
            ticks_left: 0,
            breath: DESERTER_STRIKES_PER_BREATH,
            desperate: false,
            dropped_weapons: None,
            pushback_ticks_left: 0,
            pushback_step: GroundVector::ZERO,
            home,
            home_facing,
        }
    }

    pub fn is_aiming(&self) -> bool {
        match self.action {
            CreatureAction::WindUp => self.ticks_left > DESERTER_AIM_LOCK_TICKS,
            CreatureAction::Crouch => self.ticks_left > DESERTER_LUNGE_AIM_LOCK_TICKS,
            CreatureAction::Approach
            | CreatureAction::Recover
            | CreatureAction::Guard
            | CreatureAction::Winded
            | CreatureAction::Grab => true,
            CreatureAction::Idle
            | CreatureAction::GuardBroken
            | CreatureAction::Flinch
            | CreatureAction::Disarm
            | CreatureAction::Lunge
            | CreatureAction::Stumble
            | CreatureAction::Shoved => false,
        }
    }

    pub fn can_raise_shield_in_time(&self) -> bool {
        !self.desperate
            && matches!(
                self.action,
                CreatureAction::Idle | CreatureAction::Approach | CreatureAction::Guard
            )
    }

    pub fn blocks_from(
        &self,
        position: GroundVector,
        facing: GroundVector,
        attacker: GroundVector,
    ) -> bool {
        self.action == CreatureAction::Guard
            && within_arc(
                position,
                facing,
                attacker,
                f32::INFINITY,
                DESERTER_GUARD_ARC_COSINE,
            )
    }

    pub fn restored(self) -> Self {
        Self::deserter(self.creature_id, self.home, self.home_facing)
    }
}

pub fn deserter_weapon_drops(position: GroundVector, facing: GroundVector) -> [GroundItem; 2] {
    let side = GroundVector::new(-facing.z, facing.x) * DESERTER_WEAPON_DROP_SIDE;
    let ahead = position + facing * DESERTER_WEAPON_DROP_FORWARD;
    [
        GroundItem {
            item: DESERTER_SWORD,
            position: ahead + side,
        },
        GroundItem {
            item: DESERTER_SHIELD,
            position: ahead - side,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeaponSwing {
    pub duration_ticks: u32,
    pub strike_tick: u32,
    pub damage: u32,
    pub reach: f32,
    pub heavy: bool,
    pub stamina_cost_percent: u32,
    pub guard_break_percent: u32,
    pub lunge: Lunge,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lunge {
    pub start_tick: u32,
    pub end_tick: u32,
    pub distance: f32,
}

impl Lunge {
    pub const NONE: Lunge = Lunge {
        start_tick: 0,
        end_tick: 0,
        distance: 0.0,
    };

    pub fn step_at(self, elapsed_ticks: u32) -> f32 {
        if elapsed_ticks <= self.start_tick || elapsed_ticks > self.end_tick {
            return 0.0;
        }
        self.distance / (self.end_tick - self.start_tick) as f32
    }
}

impl WeaponSwing {
    pub const fn ticks_left_at_strike(self) -> u32 {
        self.duration_ticks - self.strike_tick
    }
}

pub const fn weapon_swing(weapon: ItemKind) -> Option<WeaponSwing> {
    match weapon {
        ItemKind::GreatSword => Some(GREAT_SWORD_SWING),
        ItemKind::ShortSword => Some(SHORT_SWORD_SWING),
        ItemKind::RustyTorso
        | ItemKind::RustyShoulders
        | ItemKind::RustyGloves
        | ItemKind::OldPants
        | ItemKind::RustyBoots
        | ItemKind::CrackedShield => None,
    }
}

pub const fn heavy_weapon_swing(weapon: ItemKind) -> Option<WeaponSwing> {
    match weapon {
        ItemKind::GreatSword => Some(GREAT_SWORD_HEAVY_SWING),
        ItemKind::ShortSword => Some(SHORT_SWORD_HEAVY_SWING),
        ItemKind::RustyTorso
        | ItemKind::RustyShoulders
        | ItemKind::RustyGloves
        | ItemKind::OldPants
        | ItemKind::RustyBoots
        | ItemKind::CrackedShield => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldGuard {
    pub blocked_percent: u32,
    pub stamina_cost_percent: u32,
}

impl ShieldGuard {
    pub const fn damage_through(self, amount: u32) -> u32 {
        amount - amount * self.blocked_percent / 100
    }
}

pub const fn shield_guard(shield: ItemKind) -> Option<ShieldGuard> {
    match shield {
        ItemKind::CrackedShield => Some(CRACKED_SHIELD_GUARD),
        ItemKind::RustyTorso
        | ItemKind::RustyShoulders
        | ItemKind::RustyGloves
        | ItemKind::OldPants
        | ItemKind::RustyBoots
        | ItemKind::GreatSword
        | ItemKind::ShortSword => None,
    }
}

pub fn within_arc(
    origin: GroundVector,
    facing: GroundVector,
    target: GroundVector,
    reach: f32,
    arc_cosine: f32,
) -> bool {
    let offset = target - origin;
    if offset.length() > reach {
        return false;
    }
    let direction = offset.normalized();
    direction.is_zero() || facing.x * direction.x + facing.z * direction.z >= arc_cosine
}
