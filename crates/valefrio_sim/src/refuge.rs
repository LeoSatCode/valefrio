use std::f32::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};

use crate::{
    AreaKind, Collider, Container, ContainerId, ContainerKind, DungeonLayout, FloorArea,
    GroundVector, Obstacle,
};

pub const REFUGE_PLAYER_START: GroundVector = GroundVector::new(0.0, 3.2);
pub const REFUGE_PLAYER_FACING: GroundVector = GroundVector::new(0.0, -1.0);
pub const REFUGE_BONFIRE_POSITION: GroundVector = GroundVector::ZERO;
pub const REFUGE_PALISADE_HALF_WIDTH: f32 = 12.0;
pub const REFUGE_PALISADE_BACK: f32 = -10.0;
pub const REFUGE_PALISADE_FRONT: f32 = 10.0;
pub const REFUGE_PALISADE_GATE_Z: f32 = 17.0;

const GROUND_MIN: GroundVector = GroundVector::new(-30.0, -26.0);
const GROUND_MAX: GroundVector = GroundVector::new(30.0, 28.0);
const BACK_WALL_SEGMENTS: [f32; 5] = [-10.0, -6.0, -2.0, 2.0, 6.0];
const DAMAGED_BACK_X: f32 = 10.0;
const GATE_CORRIDOR_HALF_WIDTH: f32 = 2.05;
const GATE_FUNNEL_OUTER_X: f32 = 4.5;
const GATE_FUNNEL_CORRIDOR_Z: f32 = 13.0;
const FRONT_LEFT_PALISADE_CORNERS: [GroundVector; 5] = [
    GroundVector::new(-REFUGE_PALISADE_HALF_WIDTH, REFUGE_PALISADE_FRONT),
    GroundVector::new(-8.25, REFUGE_PALISADE_FRONT),
    GroundVector::new(-GATE_FUNNEL_OUTER_X, REFUGE_PALISADE_FRONT),
    GroundVector::new(-GATE_CORRIDOR_HALF_WIDTH, GATE_FUNNEL_CORRIDOR_Z),
    GroundVector::new(-GATE_CORRIDOR_HALF_WIDTH, REFUGE_PALISADE_GATE_Z),
];
const FRONT_RIGHT_PALISADE_CORNERS: [GroundVector; 5] = [
    GroundVector::new(GATE_CORRIDOR_HALF_WIDTH, REFUGE_PALISADE_GATE_Z),
    GroundVector::new(GATE_CORRIDOR_HALF_WIDTH, GATE_FUNNEL_CORRIDOR_Z),
    GroundVector::new(GATE_FUNNEL_OUTER_X, REFUGE_PALISADE_FRONT),
    GroundVector::new(8.25, REFUGE_PALISADE_FRONT),
    GroundVector::new(REFUGE_PALISADE_HALF_WIDTH, REFUGE_PALISADE_FRONT),
];
const GATE_X: f32 = 0.0;
const SIDE_WALL_SEGMENTS: [f32; 5] = [-8.0, -4.0, 0.0, 4.0, 8.0];
const RIGHT_PALISADE_CORNERS: [GroundVector; 7] = [
    GroundVector::new(REFUGE_PALISADE_HALF_WIDTH, REFUGE_PALISADE_FRONT),
    GroundVector::new(12.3, 6.5),
    GroundVector::new(13.1, 3.0),
    GroundVector::new(13.9, -0.5),
    GroundVector::new(13.4, -3.7),
    GroundVector::new(12.7, -6.9),
    GroundVector::new(REFUGE_PALISADE_HALF_WIDTH, REFUGE_PALISADE_BACK),
];
const INFIRMARY_POSITION: GroundVector = GroundVector::new(9.2, 5.4);
const INFIRMARY_YAW: f32 = -1.92;
const NURSE_BESIDE_THE_COT: GroundVector = GroundVector::new(-0.20, 0.0);
const NURSE_YAW_OFFSET: f32 = 1.25;
const APOTHECARY_TENT_POSITION: GroundVector = GroundVector::new(-0.5, -7.0);
const APOTHECARY_TENT_YAW: f32 = 0.0;
const APOTHECARY_BY_THE_RIGHT_WALL: GroundVector = GroundVector::new(1.6, 0.0);
const APOTHECARY_YAW_OFFSET: f32 = -0.3;
const STOREHOUSE_POSITION: GroundVector = GroundVector::new(9.7, -2.5);
const STOREHOUSE_YAW: f32 = -0.95;
const STOREHOUSE_CHEST_ID: ContainerId = ContainerId(1);
const STOREHOUSE_CHEST_OFFSET: GroundVector = GroundVector::new(0.18, 1.17);
const WELL_POSITION: GroundVector = GroundVector::new(-8.5, 1.5);
const WELL_YAW: f32 = 0.3;
const BARRICADE_POSITION: GroundVector = GroundVector::new(0.0, 9.2);
const BARRICADE_YAW: f32 = 0.0;
const FORGE_POSITION: GroundVector = GroundVector::new(-6.0, -5.5);
const FORGE_YAW: f32 = 0.3;
const BLACKSMITH_IN_FRONT_OF_THE_FORGE: GroundVector = GroundVector::new(-1.35, 1.85);
const ANVIL_IN_FRONT_OF_THE_FORGE: GroundVector = GroundVector::new(-1.01, 2.40);
const ANVIL_YAW_OFFSET: f32 = 0.55;
const SCRIBE_DESK_POSITION: GroundVector = GroundVector::new(5.154, -7.05);
const SCRIBE_DESK_YAW: f32 = -0.3;
const SCRIBE_BEHIND_THE_COUNTER: GroundVector = GroundVector::new(0.0, -0.6475);
const LOG_BENCH_HIP_BACK_OFFSET: f32 = 0.14;
const WOOD_BENCH_HIP_BACK_OFFSET: f32 = 0.14;
const STUMP_SEAT_HIP_BACK_OFFSET: f32 = 0.14;
const STONE_SEAT_HIP_BACK_OFFSET: f32 = 0.10;
const SEAT_APPROACH_FORWARD: f32 = 0.633;
pub const VILLAGER_RADIUS: f32 = 0.3;
const INFIRMARY_PARTS: [(GroundVector, f32, f32); 9] = [
    (GroundVector::new(-0.20, -1.50), 2.05, 0.15),
    (GroundVector::new(-2.48, -0.02), 0.33, 1.48),
    (GroundVector::new(2.32, 0.02), 0.52, 1.58),
    (GroundVector::new(-1.62, 1.12), 0.50, 0.33),
    (GroundVector::new(-1.87, -0.15), 0.26, 0.62),
    (GroundVector::new(0.86, -0.03), 0.47, 0.99),
    (GroundVector::new(0.89, -1.22), 0.55, 0.21),
    (GroundVector::new(-1.70, -1.02), 0.31, 0.31),
    (GroundVector::new(0.09, -0.75), 0.19, 0.19),
];
const SCRIBE_DESK_PARTS: [(GroundVector, f32, f32); 3] = [
    (GroundVector::new(0.0, -0.3675), 2.3, 1.04),
    (GroundVector::new(-2.22, 0.9325), 0.08, 0.08),
    (GroundVector::new(2.22, 0.9325), 0.08, 0.08),
];
const APOTHECARY_TENT_PARTS: [(GroundVector, f32, f32); 11] = [
    (GroundVector::new(0.0, -1.63), 2.25, 0.1),
    (GroundVector::new(-2.23, -0.19), 0.1, 1.44),
    (GroundVector::new(2.23, -0.19), 0.1, 1.44),
    (GroundVector::new(-1.95, 1.6), 0.33, 0.12),
    (GroundVector::new(1.95, 1.6), 0.33, 0.12),
    (GroundVector::new(-0.1, -1.2), 1.2, 0.3),
    (GroundVector::new(-1.78, -1.3), 0.3, 0.17),
    (GroundVector::new(-1.75, -0.2), 0.3, 0.3),
    (GroundVector::new(-1.9, -0.75), 0.17, 0.22),
    (GroundVector::new(1.75, -1.1), 0.32, 0.32),
    (GroundVector::new(-1.15, 0.6), 0.36, 0.36),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropKind {
    Bonfire,
    Forge,
    Anvil,
    ApothecaryTent,
    ScribeDesk,
    Infirmary,
    PalisadeWall,
    DamagedPalisade,
    PalisadeGate,
    Watchtower,
    Barricade,
    LogBench,
    WoodBench,
    StoneSeat,
    StumpSeat,
    Storehouse,
    Well,
}

impl PropKind {
    pub const fn is_seat(self) -> bool {
        matches!(
            self,
            Self::LogBench | Self::WoodBench | Self::StoneSeat | Self::StumpSeat
        )
    }

    pub const fn collider(self) -> Collider {
        match self {
            Self::Bonfire => Collider::Circle { radius: 1.3 },
            Self::Forge => box_collider(2.2, 1.3),
            Self::Anvil => Collider::Circle { radius: 0.3 },
            Self::ApothecaryTent => box_collider(2.3, 1.7),
            Self::ScribeDesk => box_collider(2.3, 1.2),
            Self::Infirmary => box_collider(2.6, 1.85),
            Self::PalisadeWall => box_collider(2.08, 0.25),
            Self::DamagedPalisade => box_collider(2.06, 0.45),
            Self::PalisadeGate => box_collider(2.26, 0.25),
            Self::Watchtower => box_collider(1.1, 1.1),
            Self::Barricade => box_collider(1.9, 0.95),
            Self::LogBench => box_collider(0.74, 0.23),
            Self::WoodBench => box_collider(0.69, 0.18),
            Self::StoneSeat => box_collider(0.52, 0.36),
            Self::StumpSeat => Collider::Circle { radius: 0.28 },
            Self::Storehouse => box_collider(3.1, 1.7),
            Self::Well => Collider::Circle { radius: 0.98 },
        }
    }
}

const fn box_collider(half_width: f32, half_depth: f32) -> Collider {
    Collider::Box {
        half_extents: GroundVector::new(half_width, half_depth),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Prop {
    pub kind: PropKind,
    pub position: GroundVector,
    pub yaw: f32,
}

impl Prop {
    pub const fn new(kind: PropKind, position: GroundVector, yaw: f32) -> Self {
        Self {
            kind,
            position,
            yaw,
        }
    }

    pub fn seat_facing(&self) -> GroundVector {
        let toward_bonfire = REFUGE_BONFIRE_POSITION - self.position;
        if toward_bonfire.is_zero() {
            GroundVector::new(0.0, 1.0)
        } else {
            toward_bonfire.normalized()
        }
    }

    pub fn seat_position(&self) -> GroundVector {
        let back_offset = match self.kind {
            PropKind::LogBench => LOG_BENCH_HIP_BACK_OFFSET,
            PropKind::WoodBench => WOOD_BENCH_HIP_BACK_OFFSET,
            PropKind::StumpSeat => STUMP_SEAT_HIP_BACK_OFFSET,
            PropKind::StoneSeat => STONE_SEAT_HIP_BACK_OFFSET,
            _ => 0.0,
        };
        let facing = self.seat_facing();
        GroundVector::new(
            self.position.x - facing.x * back_offset,
            self.position.z - facing.z * back_offset,
        )
    }

    pub fn seat_approach_position(&self) -> GroundVector {
        let seat = self.seat_position();
        let facing = self.seat_facing();
        GroundVector::new(
            seat.x + facing.x * SEAT_APPROACH_FORWARD,
            seat.z + facing.z * SEAT_APPROACH_FORWARD,
        )
    }

    pub fn distance_from_edge(&self, point: GroundVector) -> f32 {
        let delta = point - self.position;
        match self.kind.collider() {
            Collider::Circle { radius } => (delta.length() - radius).max(0.0),
            Collider::Box { half_extents } => {
                let local = rotated(delta, -self.yaw);
                let dx = (local.x.abs() - half_extents.x).max(0.0);
                let dz = (local.z.abs() - half_extents.z).max(0.0);
                (dx * dx + dz * dz).sqrt()
            }
        }
    }

    pub fn obstacles(&self) -> Vec<Obstacle> {
        let parts: &[(GroundVector, f32, f32)] = match self.kind {
            PropKind::Infirmary => &INFIRMARY_PARTS,
            PropKind::ApothecaryTent => &APOTHECARY_TENT_PARTS,
            PropKind::ScribeDesk => &SCRIBE_DESK_PARTS,
            _ => return vec![Obstacle::new(self.position, self.yaw, self.kind.collider())],
        };
        parts
            .iter()
            .map(|&(offset, half_width, half_depth)| {
                Obstacle::new(
                    self.position + rotated(offset, self.yaw),
                    self.yaw,
                    box_collider(half_width, half_depth),
                )
            })
            .collect()
    }
}

fn rotated(offset: GroundVector, yaw: f32) -> GroundVector {
    let (sin, cos) = yaw.sin_cos();
    GroundVector::new(
        offset.x * cos + offset.z * sin,
        -offset.x * sin + offset.z * cos,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VillagerKind {
    Apothecary,
    Blacksmith,
    Nurse,
    Scribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Villager {
    pub kind: VillagerKind,
    pub position: GroundVector,
    pub yaw: f32,
}

impl Villager {
    pub fn obstacle(&self) -> Obstacle {
        Obstacle::new(
            self.position,
            self.yaw,
            Collider::Circle {
                radius: VILLAGER_RADIUS,
            },
        )
    }
}

pub fn refuge_villagers() -> Vec<Villager> {
    vec![
        Villager {
            kind: VillagerKind::Blacksmith,
            position: FORGE_POSITION + rotated(BLACKSMITH_IN_FRONT_OF_THE_FORGE, FORGE_YAW),
            yaw: FORGE_YAW,
        },
        Villager {
            kind: VillagerKind::Scribe,
            position: SCRIBE_DESK_POSITION + rotated(SCRIBE_BEHIND_THE_COUNTER, SCRIBE_DESK_YAW),
            yaw: SCRIBE_DESK_YAW,
        },
        Villager {
            kind: VillagerKind::Apothecary,
            position: APOTHECARY_TENT_POSITION
                + rotated(APOTHECARY_BY_THE_RIGHT_WALL, APOTHECARY_TENT_YAW),
            yaw: APOTHECARY_TENT_YAW + APOTHECARY_YAW_OFFSET,
        },
        Villager {
            kind: VillagerKind::Nurse,
            position: INFIRMARY_POSITION + rotated(NURSE_BESIDE_THE_COT, INFIRMARY_YAW),
            yaw: INFIRMARY_YAW + NURSE_YAW_OFFSET,
        },
    ]
}

pub fn refuge_containers() -> Vec<Container> {
    vec![
        Container::new(
            STOREHOUSE_CHEST_ID,
            ContainerKind::Chest,
            STOREHOUSE_POSITION + rotated(STOREHOUSE_CHEST_OFFSET, STOREHOUSE_YAW),
        )
        .with_yaw(STOREHOUSE_YAW),
    ]
}

pub fn refuge_layout() -> DungeonLayout {
    DungeonLayout::open(
        vec![FloorArea::new(AreaKind::Ground, GROUND_MIN, GROUND_MAX)],
        REFUGE_PLAYER_START,
    )
}

pub fn refuge_props() -> Vec<Prop> {
    let mut props = vec![
        Prop::new(PropKind::Bonfire, REFUGE_BONFIRE_POSITION, 0.0),
        Prop::new(PropKind::LogBench, GroundVector::new(-2.05, -1.45), 0.96),
        Prop::new(PropKind::WoodBench, GroundVector::new(2.30, -0.45), 1.76),
        Prop::new(PropKind::StoneSeat, GroundVector::new(0.70, -2.30), -0.30),
        Prop::new(PropKind::StumpSeat, GroundVector::new(-1.90, 1.45), 0.40),
        Prop::new(PropKind::StumpSeat, GroundVector::new(1.75, 1.65), -0.80),
        Prop::new(PropKind::Forge, FORGE_POSITION, FORGE_YAW),
        Prop::new(
            PropKind::Anvil,
            FORGE_POSITION + rotated(ANVIL_IN_FRONT_OF_THE_FORGE, FORGE_YAW),
            FORGE_YAW + ANVIL_YAW_OFFSET,
        ),
        Prop::new(
            PropKind::ApothecaryTent,
            APOTHECARY_TENT_POSITION,
            APOTHECARY_TENT_YAW,
        ),
        Prop::new(PropKind::ScribeDesk, SCRIBE_DESK_POSITION, SCRIBE_DESK_YAW),
        Prop::new(PropKind::Infirmary, INFIRMARY_POSITION, INFIRMARY_YAW),
        Prop::new(PropKind::Storehouse, STOREHOUSE_POSITION, STOREHOUSE_YAW),
        Prop::new(PropKind::Well, WELL_POSITION, WELL_YAW),
        Prop::new(PropKind::Watchtower, GroundVector::new(-10.0, -8.0), 0.0),
        Prop::new(PropKind::Barricade, BARRICADE_POSITION, BARRICADE_YAW),
        Prop::new(
            PropKind::PalisadeGate,
            GroundVector::new(GATE_X, REFUGE_PALISADE_GATE_Z),
            0.0,
        ),
        Prop::new(
            PropKind::DamagedPalisade,
            GroundVector::new(DAMAGED_BACK_X, REFUGE_PALISADE_BACK),
            0.0,
        ),
    ];
    let wall =
        |x: f32, z: f32, yaw: f32| Prop::new(PropKind::PalisadeWall, GroundVector::new(x, z), yaw);
    props.extend(
        BACK_WALL_SEGMENTS
            .iter()
            .map(|&x| wall(x, REFUGE_PALISADE_BACK, 0.0)),
    );
    props.extend(wall_polyline(&FRONT_LEFT_PALISADE_CORNERS));
    props.extend(wall_polyline(&FRONT_RIGHT_PALISADE_CORNERS));
    props.extend(
        SIDE_WALL_SEGMENTS
            .iter()
            .map(|&z| wall(-REFUGE_PALISADE_HALF_WIDTH, z, FRAC_PI_2)),
    );
    props.extend(wall_polyline(&RIGHT_PALISADE_CORNERS));
    props
}

fn wall_polyline(corners: &[GroundVector]) -> impl Iterator<Item = Prop> + '_ {
    corners.windows(2).map(|pair| {
        let start = pair[0];
        let end = pair[1];
        let center = GroundVector::new((start.x + end.x) * 0.5, (start.z + end.z) * 0.5);
        let yaw = (-(end.z - start.z)).atan2(end.x - start.x);
        Prop::new(PropKind::PalisadeWall, center, yaw)
    })
}

pub fn refuge_palisade_east(z: f32) -> f32 {
    for pair in RIGHT_PALISADE_CORNERS.windows(2) {
        let south = pair[0];
        let north = pair[1];
        if (north.z..=south.z).contains(&z) {
            let t = (south.z - z) / (south.z - north.z);
            return south.x + (north.x - south.x) * t;
        }
    }
    REFUGE_PALISADE_HALF_WIDTH
}

pub fn refuge_palisade_south(x: f32) -> f32 {
    let abs_x = x.abs();
    if abs_x <= GATE_CORRIDOR_HALF_WIDTH {
        REFUGE_PALISADE_GATE_Z
    } else if abs_x < GATE_FUNNEL_OUTER_X {
        let t =
            (abs_x - GATE_CORRIDOR_HALF_WIDTH) / (GATE_FUNNEL_OUTER_X - GATE_CORRIDOR_HALF_WIDTH);
        GATE_FUNNEL_CORRIDOR_Z + (REFUGE_PALISADE_FRONT - GATE_FUNNEL_CORRIDOR_Z) * t
    } else {
        REFUGE_PALISADE_FRONT
    }
}
