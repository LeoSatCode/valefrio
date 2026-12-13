use serde::{Deserialize, Serialize};

pub const SPRINT_DURATION_TICKS: u32 = 240;
pub const STAMINA_REFILL_TICKS: u32 = 300;
pub const STAMINA_RECOVERY_DELAY_TICKS: u32 = 60;
pub const EXHAUSTION_RECOVERY_PERCENT: u32 = 40;

const STAMINA_MAX_POINTS: u32 = 1200;
const RUN_COST_PER_TICK: u32 = STAMINA_MAX_POINTS / SPRINT_DURATION_TICKS;
const RECOVERY_PER_TICK: u32 = STAMINA_MAX_POINTS / STAMINA_REFILL_TICKS;
const EXHAUSTION_RECOVERY_POINTS: u32 = STAMINA_MAX_POINTS * EXHAUSTION_RECOVERY_PERCENT / 100;

const _: () = assert!(STAMINA_MAX_POINTS.is_multiple_of(SPRINT_DURATION_TICKS));
const _: () = assert!(STAMINA_MAX_POINTS.is_multiple_of(STAMINA_REFILL_TICKS));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamina {
    points: u32,
    recovery_delay_ticks_left: u32,
    exhausted: bool,
}

impl Default for Stamina {
    fn default() -> Self {
        Self {
            points: STAMINA_MAX_POINTS,
            recovery_delay_ticks_left: 0,
            exhausted: false,
        }
    }
}

impl Stamina {
    pub fn fraction(&self) -> f32 {
        self.points as f32 / STAMINA_MAX_POINTS as f32
    }

    pub fn is_full(&self) -> bool {
        self.points == STAMINA_MAX_POINTS
    }

    pub fn is_exhausted(&self) -> bool {
        self.exhausted
    }

    pub fn allows_running(&self) -> bool {
        !self.exhausted && self.points > 0
    }

    pub fn allows_guarding(&self) -> bool {
        !self.exhausted
    }

    pub(crate) fn spend_percent(&mut self, percent: u32) {
        self.points = self
            .points
            .saturating_sub(STAMINA_MAX_POINTS * percent / 100);
        self.recovery_delay_ticks_left = STAMINA_RECOVERY_DELAY_TICKS;
        if self.points == 0 {
            self.exhausted = true;
        }
    }

    pub(crate) fn spend_running_tick(&mut self) {
        self.points = self.points.saturating_sub(RUN_COST_PER_TICK);
        self.recovery_delay_ticks_left = STAMINA_RECOVERY_DELAY_TICKS;
        if self.points == 0 {
            self.exhausted = true;
        }
    }

    pub(crate) fn hold_tick(&mut self) {
        self.recovery_delay_ticks_left = STAMINA_RECOVERY_DELAY_TICKS;
    }

    pub(crate) fn recover_tick(&mut self) {
        if self.recovery_delay_ticks_left > 0 {
            self.recovery_delay_ticks_left -= 1;
            return;
        }
        self.points = (self.points + RECOVERY_PER_TICK).min(STAMINA_MAX_POINTS);
        if self.exhausted && self.points >= EXHAUSTION_RECOVERY_POINTS {
            self.exhausted = false;
        }
    }
}
