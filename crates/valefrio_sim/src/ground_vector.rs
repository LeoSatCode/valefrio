use std::ops::{Add, Mul, Sub};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GroundVector {
    pub x: f32,
    pub z: f32,
}

impl GroundVector {
    pub const ZERO: Self = Self { x: 0.0, z: 0.0 };

    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.z)
    }

    pub fn distance_to(self, other: Self) -> f32 {
        (self - other).length()
    }

    pub fn is_zero(self) -> bool {
        self.length() <= f32::EPSILON
    }

    pub fn normalized(self) -> Self {
        let length = self.length();
        if length <= f32::EPSILON {
            Self::ZERO
        } else {
            self * (1.0 / length)
        }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.z * other.z
    }

    pub fn turned_toward(self, direction: Self, max_angle: f32) -> Self {
        let direction = direction.normalized();
        if direction.is_zero() {
            return self;
        }
        let current = self.z.atan2(self.x);
        let target = direction.z.atan2(direction.x);
        let difference = (target - current + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        if difference.abs() <= max_angle {
            return direction;
        }
        let angle = current + max_angle.copysign(difference);
        Self::new(angle.cos(), angle.sin())
    }

    pub fn clamped_to_unit_length(self) -> Self {
        if self.length() > 1.0 {
            self.normalized()
        } else {
            self
        }
    }
}

impl Add for GroundVector {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z)
    }
}

impl Sub for GroundVector {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z)
    }
}

impl Mul<f32> for GroundVector {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.z * factor)
    }
}
