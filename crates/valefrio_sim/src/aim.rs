use crate::GroundVector;

pub const PLAYER_TURN_SPEED: f32 = 3.0 * std::f32::consts::PI;
pub const PLAYER_GUARD_TURN_SPEED: f32 = 1.5 * std::f32::consts::PI;
pub const PLAYER_SIDESTEP_SPEED_FACTOR: f32 = 0.85;
pub const PLAYER_BACKPEDAL_SPEED_FACTOR: f32 = 0.7;

pub fn stride_speed_factor(facing: GroundVector, heading: GroundVector) -> f32 {
    let alignment = facing.normalized().dot(heading.normalized());
    if alignment >= 0.0 {
        PLAYER_SIDESTEP_SPEED_FACTOR + (1.0 - PLAYER_SIDESTEP_SPEED_FACTOR) * alignment
    } else {
        PLAYER_SIDESTEP_SPEED_FACTOR
            + (PLAYER_SIDESTEP_SPEED_FACTOR - PLAYER_BACKPEDAL_SPEED_FACTOR) * alignment
    }
}
