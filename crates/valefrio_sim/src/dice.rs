use serde::{Deserialize, Serialize};

pub const DEFAULT_DICE_SEED: u64 = 0x5EED_0FDE_5EA7_E5ED;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dice {
    Seeded(u64),
    Loaded(bool),
}

impl Default for Dice {
    fn default() -> Self {
        Self::seeded(DEFAULT_DICE_SEED)
    }
}

impl Dice {
    pub const fn seeded(seed: u64) -> Self {
        Self::Seeded(seed | 1)
    }

    pub fn chance(&mut self, percent: u32) -> bool {
        match self {
            Self::Loaded(outcome) => *outcome,
            Self::Seeded(state) => {
                *state ^= *state << 13;
                *state ^= *state >> 7;
                *state ^= *state << 17;
                (*state % 100) < u64::from(percent)
            }
        }
    }
}
