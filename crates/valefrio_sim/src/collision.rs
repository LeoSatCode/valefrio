use serde::{Deserialize, Serialize};

use crate::GroundVector;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Collider {
    Circle { radius: f32 },
    Box { half_extents: GroundVector },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Obstacle {
    pub position: GroundVector,
    pub yaw: f32,
    pub collider: Collider,
}

impl Obstacle {
    pub const fn new(position: GroundVector, yaw: f32, collider: Collider) -> Self {
        Self {
            position,
            yaw,
            collider,
        }
    }

    pub fn push_out(&self, center: GroundVector, radius: f32) -> GroundVector {
        let local = rotate(center - self.position, -self.yaw);
        let correction = match self.collider {
            Collider::Circle { radius: own } => push_out_of_circle(local, radius + own),
            Collider::Box { half_extents } => push_out_of_box(local, radius, half_extents),
        };
        rotate(correction, self.yaw)
    }

    pub fn blocks_segment(&self, from: GroundVector, to: GroundVector) -> bool {
        let start = rotate(from - self.position, -self.yaw);
        let end = rotate(to - self.position, -self.yaw);
        match self.collider {
            Collider::Circle { radius } => segment_touches_circle(start, end, radius),
            Collider::Box { half_extents } => segment_crosses_box(start, end, half_extents),
        }
    }
}

fn segment_touches_circle(start: GroundVector, end: GroundVector, radius: f32) -> bool {
    let span = end - start;
    let length_squared = span.x * span.x + span.z * span.z;
    let along = if length_squared <= f32::EPSILON {
        0.0
    } else {
        (-(start.x * span.x + start.z * span.z) / length_squared).clamp(0.0, 1.0)
    };
    (start + span * along).length() <= radius
}

fn segment_crosses_box(start: GroundVector, end: GroundVector, half: GroundVector) -> bool {
    let span = end - start;
    let mut entry: f32 = 0.0;
    let mut exit: f32 = 1.0;
    for (origin, step, extent) in [(start.x, span.x, half.x), (start.z, span.z, half.z)] {
        if step.abs() <= f32::EPSILON {
            if origin.abs() > extent {
                return false;
            }
            continue;
        }
        let first = (-extent - origin) / step;
        let second = (extent - origin) / step;
        entry = entry.max(first.min(second));
        exit = exit.min(first.max(second));
        if entry > exit {
            return false;
        }
    }
    true
}

fn rotate(vector: GroundVector, yaw: f32) -> GroundVector {
    let (sin, cos) = yaw.sin_cos();
    GroundVector::new(
        vector.x * cos + vector.z * sin,
        -vector.x * sin + vector.z * cos,
    )
}

fn push_out_of_circle(offset: GroundVector, reach: f32) -> GroundVector {
    let distance = offset.length();
    if distance >= reach {
        return GroundVector::ZERO;
    }
    if distance <= f32::EPSILON {
        return GroundVector::new(reach, 0.0);
    }
    offset * ((reach - distance) / distance)
}

fn push_out_of_box(offset: GroundVector, radius: f32, half: GroundVector) -> GroundVector {
    let closest = GroundVector::new(
        offset.x.clamp(-half.x, half.x),
        offset.z.clamp(-half.z, half.z),
    );
    let outside = offset - closest;
    let distance = outside.length();
    if distance > f32::EPSILON {
        if distance >= radius {
            return GroundVector::ZERO;
        }
        return outside * ((radius - distance) / distance);
    }
    let to_x_face = half.x - offset.x.abs();
    let to_z_face = half.z - offset.z.abs();
    if to_x_face < to_z_face {
        GroundVector::new((to_x_face + radius) * offset.x.signum(), 0.0)
    } else {
        GroundVector::new(0.0, (to_z_face + radius) * offset.z.signum())
    }
}
