use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Collider, GroundVector, Obstacle};

pub const WALL_CELL_SIZE: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AreaKind {
    Room,
    Corridor,
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloorArea {
    pub kind: AreaKind,
    pub min: GroundVector,
    pub max: GroundVector,
}

impl FloorArea {
    pub fn new(kind: AreaKind, corner: GroundVector, opposite_corner: GroundVector) -> Self {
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

    pub fn center(&self) -> GroundVector {
        (self.min + self.max) * 0.5
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DungeonLayout {
    areas: Vec<FloorArea>,
    walls: Vec<Obstacle>,
    player_start: GroundVector,
}

impl DungeonLayout {
    pub fn new(areas: Vec<FloorArea>, player_start: GroundVector) -> Self {
        let walls = build_walls(&areas);
        Self {
            areas,
            walls,
            player_start,
        }
    }

    pub fn open(areas: Vec<FloorArea>, player_start: GroundVector) -> Self {
        Self {
            areas,
            walls: Vec::new(),
            player_start,
        }
    }

    pub fn test_level() -> Self {
        Self::new(
            vec![
                FloorArea::new(
                    AreaKind::Room,
                    GroundVector::new(-10.0, -10.0),
                    GroundVector::new(10.0, 7.0),
                ),
                FloorArea::new(
                    AreaKind::Corridor,
                    GroundVector::new(10.0, 0.0),
                    GroundVector::new(18.0, 2.0),
                ),
                FloorArea::new(
                    AreaKind::Room,
                    GroundVector::new(18.0, -3.0),
                    GroundVector::new(25.0, 4.0),
                ),
                FloorArea::new(
                    AreaKind::Corridor,
                    GroundVector::new(21.0, 4.0),
                    GroundVector::new(23.0, 12.0),
                ),
                FloorArea::new(
                    AreaKind::Room,
                    GroundVector::new(18.0, 12.0),
                    GroundVector::new(25.0, 18.0),
                ),
            ],
            GroundVector::new(22.0, 15.5),
        )
    }

    pub fn areas(&self) -> &[FloorArea] {
        &self.areas
    }

    pub fn rooms(&self) -> impl Iterator<Item = &FloorArea> {
        self.areas.iter().filter(|area| area.kind == AreaKind::Room)
    }

    pub fn player_start(&self) -> GroundVector {
        self.player_start
    }

    pub fn walls(&self) -> &[Obstacle] {
        &self.walls
    }

    pub fn is_walkable(&self, position: GroundVector) -> bool {
        self.areas.iter().any(|area| area.contains(position))
    }
}

fn build_walls(areas: &[FloorArea]) -> Vec<Obstacle> {
    let walkable: BTreeSet<(i32, i32)> = areas.iter().flat_map(cells_of).collect();
    let mut wall_cells = BTreeSet::new();
    for &(x, z) in &walkable {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let neighbor = (x + dx, z + dz);
                if !walkable.contains(&neighbor) {
                    wall_cells.insert(neighbor);
                }
            }
        }
    }
    let half = WALL_CELL_SIZE * 0.5;
    wall_cells
        .into_iter()
        .map(|(x, z)| {
            Obstacle::new(
                GroundVector::new(x as f32 + half, z as f32 + half),
                0.0,
                Collider::Box {
                    half_extents: GroundVector::new(half, half),
                },
            )
        })
        .collect()
}

fn cells_of(area: &FloorArea) -> impl Iterator<Item = (i32, i32)> {
    let min_x = area.min.x.floor() as i32;
    let max_x = area.max.x.ceil() as i32;
    let min_z = area.min.z.floor() as i32;
    let max_z = area.max.z.ceil() as i32;
    (min_x..max_x).flat_map(move |x| (min_z..max_z).map(move |z| (x, z)))
}
