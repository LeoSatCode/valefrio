use serde::{Deserialize, Serialize};

use crate::GroundVector;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SurfaceKind {
    #[default]
    Stone,
    Wood,
    Dirt,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SurfacePatch {
    pub kind: SurfaceKind,
    pub min: GroundVector,
    pub max: GroundVector,
}

impl SurfacePatch {
    pub fn new(kind: SurfaceKind, corner: GroundVector, opposite_corner: GroundVector) -> Self {
        Self {
            kind,
            min: GroundVector::new(
                corner.x.min(opposite_corner.x),
                corner.z.min(opposite_corner.z),
            ),
            max: GroundVector::new(
                corner.x.max(opposite_corner.x),
                corner.z.max(opposite_corner.z),
            ),
        }
    }

    pub fn contains(&self, position: GroundVector) -> bool {
        (self.min.x..=self.max.x).contains(&position.x)
            && (self.min.z..=self.max.z).contains(&position.z)
    }
}
