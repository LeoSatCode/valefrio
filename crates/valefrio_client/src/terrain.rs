use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use valefrio_sim::{AreaKind, FloorArea, GroundVector, Prop, PropKind, Simulation};

use crate::refuge_ground::{
    RefugeGround, depth_inside_palisade, ground_vec, layered_noise, smooth_step, value_noise,
};
use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const CELLS_PER_METRE: f32 = 4.0;
const ROLLING_SCALE: f32 = 0.3;
const ROLLING_HEIGHT: f32 = 0.36;
const LUMP_SCALE: f32 = 1.3;
const LUMP_HEIGHT: f32 = 0.05;
const TRAIL_SMOOTHING: f32 = 0.7;
const TRAIL_DEPTH: f32 = 0.1;
const SNOWBANK_HEIGHT: f32 = 0.34;
const SNOWBANK_EDGES: (f32, f32) = (0.1, 2.8);
const MOUND_HEIGHT: f32 = 1.1;
const MOUND_SCALE: f32 = 0.16;
const MOUND_EDGES: (f32, f32) = (0.6, 7.0);
const PAD_BLEND_METRES: f32 = 1.4;
const SHADING_SLOPE_BOOST: f32 = 2.6;
const FOOT_REACH: f32 = 0.2;
const SURROUNDINGS_RADIUS_CELLS: i32 = 10;
const CREST_SNOW_EDGES: (f32, f32) = (0.03, 0.09);
const HOLLOW_SHADING: f32 = 2.6;
const HOLLOW_SHADE_RANGE: (f32, f32) = (0.7, 1.08);
const ROLLING_SEED: u32 = 41;
const LUMP_SEED: u32 = 51;
const MOUND_SEED: u32 = 61;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        let terrain = Terrain::of(&app.world().resource::<SimulationWorld>().0);
        app.insert_resource(terrain).add_systems(
            Update,
            reshape_terrain
                .after(SessionSet::Restart)
                .before(SessionSet::Respawn)
                .run_if(session_started),
        );
    }
}

fn reshape_terrain(simulation: Res<SimulationWorld>, mut terrain: ResMut<Terrain>) {
    *terrain = Terrain::of(&simulation.0);
}

#[derive(Resource, Default)]
pub struct Terrain(Option<HeightGrid>);

struct HeightGrid {
    min: Vec2,
    cells: UVec2,
    heights: Vec<f32>,
    crest_snow: Vec<f32>,
    shade: Vec<f32>,
}

struct Pad {
    center: Vec2,
    radius: f32,
    height: f32,
}

impl Terrain {
    pub fn of(simulation: &Simulation) -> Self {
        Self(
            simulation
                .layout()
                .areas()
                .iter()
                .find(|area| area.kind == AreaKind::Ground)
                .map(|area| HeightGrid::shape(simulation, area)),
        )
    }

    pub fn height_at(&self, point: Vec2) -> f32 {
        self.0
            .as_ref()
            .map_or(0.0, |grid| grid.sample(&grid.heights, point))
    }

    pub fn standing_height(&self, point: Vec2) -> f32 {
        [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
            .map(|direction| self.height_at(point + direction * FOOT_REACH))
            .into_iter()
            .fold(f32::MIN, f32::max)
    }

    pub fn crest_snow_at(&self, point: Vec2) -> f32 {
        self.0
            .as_ref()
            .map_or(0.0, |grid| grid.sample(&grid.crest_snow, point))
    }

    pub fn shade_at(&self, point: Vec2) -> f32 {
        self.0
            .as_ref()
            .map_or(1.0, |grid| grid.sample(&grid.shade, point))
    }

    pub fn point_on_ground(&self, position: GroundVector) -> Vec3 {
        Vec3::new(position.x, self.height_at(ground_vec(position)), position.z)
    }

    pub fn base_of(&self, prop: &Prop) -> Vec3 {
        if is_palisade(prop.kind) {
            Vec3::new(prop.position.x, 0.0, prop.position.z)
        } else {
            self.point_on_ground(prop.position)
        }
    }

    pub fn shading_normal(&self, point: Vec2) -> Vec3 {
        let reach = 1.0 / CELLS_PER_METRE;
        let rise = |offset: Vec2| {
            (self.height_at(point + offset) - self.height_at(point - offset)) / (2.0 * reach)
        };
        let slope = Vec2::new(rise(Vec2::X * reach), rise(Vec2::Y * reach)) * SHADING_SLOPE_BOOST;
        Vec3::new(-slope.x, 1.0, -slope.y).normalize()
    }

    pub fn mesh(&self) -> Option<Mesh> {
        let grid = self.0.as_ref()?;
        let points: Vec<Vec2> = grid.points().collect();
        let positions: Vec<[f32; 3]> = points
            .iter()
            .zip(&grid.heights)
            .map(|(point, &height)| [point.x, height, point.y])
            .collect();
        let normals: Vec<[f32; 3]> = points
            .iter()
            .map(|&point| self.shading_normal(point).to_array())
            .collect();
        let uvs = vec![[0.0, 0.0]; points.len()];
        let colors: Vec<[f32; 4]> = grid
            .shade
            .iter()
            .zip(&grid.crest_snow)
            .map(|(&shade, &snow)| [shade, snow, 0.0, 1.0])
            .collect();
        let row = grid.cells.x + 1;
        let indices = (0..grid.cells.y)
            .flat_map(|z| (0..grid.cells.x).map(move |x| z * row + x))
            .flat_map(|corner| {
                let across = corner + 1;
                let down = corner + row;
                let opposite = down + 1;
                [corner, down, opposite, corner, opposite, across]
            })
            .collect();
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(Indices::U32(indices)),
        )
    }
}

impl HeightGrid {
    fn shape(simulation: &Simulation, area: &FloorArea) -> Self {
        let min = ground_vec(area.min);
        let cells = ((ground_vec(area.max) - min) * CELLS_PER_METRE).as_uvec2();
        let ground = RefugeGround::of(simulation);
        let pads: Vec<Pad> = simulation.props().iter().filter_map(pad_under).collect();
        let palisade: Vec<&Prop> = simulation
            .props()
            .iter()
            .filter(|prop| is_palisade(prop.kind))
            .collect();
        let mut grid = Self {
            min,
            cells,
            heights: Vec::new(),
            crest_snow: Vec::new(),
            shade: Vec::new(),
        };
        let (heights, on_pads): (Vec<f32>, Vec<f32>) = grid
            .points()
            .map(|point| level_for_pads(open_height(&ground, &palisade, point), &pads, point))
            .unzip();
        let surroundings = grid.averaged(&heights);
        let prominence: Vec<f32> = heights
            .iter()
            .zip(&surroundings)
            .map(|(height, around)| height - around)
            .collect();
        grid.crest_snow = prominence
            .iter()
            .zip(&on_pads)
            .map(|(&rise, &pad)| smooth_step(CREST_SNOW_EDGES, rise) * (1.0 - pad))
            .collect();
        grid.shade = prominence
            .iter()
            .map(|rise| {
                (1.0 + rise * HOLLOW_SHADING).clamp(HOLLOW_SHADE_RANGE.0, HOLLOW_SHADE_RANGE.1)
            })
            .collect();
        grid.heights = heights;
        grid
    }

    fn averaged(&self, values: &[f32]) -> Vec<f32> {
        let width = (self.cells.x + 1) as i32;
        let height = (self.cells.y + 1) as i32;
        let blurred = |values: &[f32], step: (i32, i32)| -> Vec<f32> {
            (0..height)
                .flat_map(|z| (0..width).map(move |x| (x, z)))
                .map(|(x, z)| {
                    let total: f32 = (-SURROUNDINGS_RADIUS_CELLS..=SURROUNDINGS_RADIUS_CELLS)
                        .map(|offset| {
                            let along_x = (x + offset * step.0).clamp(0, width - 1);
                            let along_z = (z + offset * step.1).clamp(0, height - 1);
                            values[(along_z * width + along_x) as usize]
                        })
                        .sum();
                    total / (2 * SURROUNDINGS_RADIUS_CELLS + 1) as f32
                })
                .collect()
        };
        blurred(&blurred(values, (1, 0)), (0, 1))
    }

    fn points(&self) -> impl Iterator<Item = Vec2> + use<> {
        let (min, cells) = (self.min, self.cells);
        (0..=cells.y).flat_map(move |z| {
            (0..=cells.x).map(move |x| min + Vec2::new(x as f32, z as f32) / CELLS_PER_METRE)
        })
    }

    fn sample(&self, field: &[f32], point: Vec2) -> f32 {
        let on_grid =
            ((point - self.min) * CELLS_PER_METRE).clamp(Vec2::ZERO, self.cells.as_vec2());
        let cell = on_grid.as_uvec2().min(self.cells - UVec2::ONE);
        let local = on_grid - cell.as_vec2();
        let corner =
            |x: u32, z: u32| field[((cell.y + z) * (self.cells.x + 1) + cell.x + x) as usize];
        let near = corner(0, 0);
        let opposite = corner(1, 1);
        if local.y > local.x {
            let down = corner(0, 1);
            near + local.y * (down - near) + local.x * (opposite - down)
        } else {
            let across = corner(1, 0);
            near + local.x * (across - near) + local.y * (opposite - across)
        }
    }
}

fn is_palisade(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::PalisadeWall | PropKind::DamagedPalisade | PropKind::PalisadeGate
    )
}

fn pad_under(prop: &Prop) -> Option<Pad> {
    let (radius, height) = match prop.kind {
        PropKind::Bonfire => (3.4, -0.16),
        PropKind::Forge => (2.6, 0.1),
        PropKind::Anvil => (1.3, 0.1),
        PropKind::ApothecaryTent | PropKind::Infirmary => (2.8, 0.1),
        PropKind::ScribeDesk => (2.6, 0.1),
        PropKind::Storehouse => (2.3, 0.1),
        PropKind::Well => (1.2, 0.14),
        PropKind::Watchtower => (1.9, 0.12),
        PropKind::Barricade => (1.4, 0.06),
        PropKind::PalisadeGate => (1.6, 0.0),
        PropKind::PalisadeWall
        | PropKind::DamagedPalisade
        | PropKind::LogBench
        | PropKind::WoodBench
        | PropKind::StoneSeat
        | PropKind::StumpSeat => return None,
    };
    Some(Pad {
        center: ground_vec(prop.position),
        radius,
        height,
    })
}

fn open_height(ground: &RefugeGround, palisade: &[&Prop], point: Vec2) -> f32 {
    let trail = ground.smooth_trail_share(point);
    let rolling = layered_noise(point * ROLLING_SCALE, ROLLING_SEED) * ROLLING_HEIGHT;
    let lumps = (value_noise(point * LUMP_SCALE, LUMP_SEED) - 0.5) * LUMP_HEIGHT;
    let position = GroundVector::new(point.x, point.y);
    let to_palisade = palisade
        .iter()
        .map(|wall| wall.distance_from_edge(position))
        .fold(f32::MAX, f32::min);
    let snowbank = SNOWBANK_HEIGHT * (1.0 - smooth_step(SNOWBANK_EDGES, to_palisade));
    let mounds = if depth_inside_palisade(point) < 0.0 {
        let swell = 0.5 + layered_noise(point * MOUND_SCALE, MOUND_SEED);
        MOUND_HEIGHT * swell * smooth_step(MOUND_EDGES, to_palisade) * (1.0 - trail)
    } else {
        0.0
    };
    (rolling + lumps) * (1.0 - TRAIL_SMOOTHING * trail) - TRAIL_DEPTH * trail + snowbank + mounds
}

fn level_for_pads(height: f32, pads: &[Pad], point: Vec2) -> (f32, f32) {
    let mut strongest = 0.0_f32;
    let mut total = 0.0;
    let mut weighted = 0.0;
    for pad in pads {
        let share = 1.0
            - smooth_step(
                (pad.radius, pad.radius + PAD_BLEND_METRES),
                point.distance(pad.center),
            );
        strongest = strongest.max(share);
        total += share;
        weighted += share * pad.height;
    }
    if total <= 0.0 {
        return (height, 0.0);
    }
    (height.lerp(weighted / total, strongest), strongest)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX_WALKABLE_SLOPE: f32 = 0.4;
    const LEVEL_TOLERANCE: f32 = 0.012;

    #[test]
    fn the_dungeon_stays_flat() {
        let terrain = Terrain::of(&Simulation::new());
        assert_eq!(terrain.height_at(Vec2::new(3.0, -2.0)), 0.0);
    }

    #[test]
    fn everyone_and_everything_in_the_refuge_stands_on_level_ground() {
        let simulation = Simulation::at_refuge();
        let terrain = Terrain::of(&simulation);
        let buildings = simulation
            .props()
            .iter()
            .filter(|prop| !is_palisade(prop.kind))
            .map(|prop| (format!("{:?}", prop.kind), prop.position, 0.8));
        let villagers = simulation
            .villagers()
            .iter()
            .map(|villager| (format!("{:?}", villager.kind), villager.position, 0.4));
        for (name, position, reach) in buildings.chain(villagers) {
            let center = ground_vec(position);
            let level = terrain.height_at(center);
            for step in 0..16 {
                let around = Vec2::from_angle(step as f32 * std::f32::consts::TAU / 16.0) * reach;
                let difference = (terrain.height_at(center + around) - level).abs();
                assert!(difference < LEVEL_TOLERANCE, "{name} tilts by {difference}");
            }
        }
    }

    #[test]
    fn the_yard_rolls_but_is_never_too_steep_to_walk() {
        let simulation = Simulation::at_refuge();
        let terrain = Terrain::of(&simulation);
        let (mut lowest, mut highest, mut steepest) = (f32::MAX, f32::MIN, 0.0_f32);
        for z in -90..=160 {
            for x in -120..=140 {
                let point = Vec2::new(x as f32, z as f32) * 0.1;
                if depth_inside_palisade(point) < 0.6 {
                    continue;
                }
                let height = terrain.height_at(point);
                lowest = lowest.min(height);
                highest = highest.max(height);
                for offset in [Vec2::X, Vec2::Y] {
                    let rise = terrain.height_at(point + offset * 0.3) - height;
                    steepest = steepest.max((rise / 0.3).abs());
                }
            }
        }
        println!("yard from {lowest} to {highest}, steepest {steepest}");
        assert!(steepest < MAX_WALKABLE_SLOPE, "slope {steepest}");
        assert!(highest - lowest > 0.35, "only {} m", highest - lowest);
    }

    #[test]
    fn the_palisade_never_floats_above_the_ground() {
        let simulation = Simulation::at_refuge();
        let terrain = Terrain::of(&simulation);
        for wall in simulation
            .props()
            .iter()
            .filter(|prop| is_palisade(prop.kind))
        {
            let height = terrain.height_at(ground_vec(wall.position));
            assert!(height > -LEVEL_TOLERANCE, "{:?} at {height}", wall.position);
        }
    }
}
