use bevy::asset::RenderAssetUsages;
use bevy::image::{
    ImageAddressMode, ImageArrayLayout, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use valefrio_sim::{
    AreaKind, FloorArea, GroundVector, Prop, PropKind, REFUGE_BONFIRE_POSITION,
    REFUGE_PALISADE_BACK, REFUGE_PALISADE_HALF_WIDTH, Simulation, refuge_palisade_east,
    refuge_palisade_south,
};

use crate::cart_ruts::{CartRoutes, MAX_RUT_POINTS, shader_value_noise};
use crate::dungeon_art::PendingMipmaps;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::surface_relief::ReliefShown;
use crate::terrain::Terrain;

const GROUND_SHADER: &str = "shaders/refuge_ground.wesl";
const LAYER_COLORS: &str = "environment/refuge/ground_layers.png";
const LAYER_NORMALS: &str = "environment/refuge/ground_layers_normal.png";
const LAYER_COUNT: u32 = 5;
const COVER_CELLS_PER_METRE: f32 = 8.0;
const NOISE_OCTAVES: [(f32, f32); 4] = [(1.0, 0.45), (2.3, 0.27), (5.1, 0.17), (11.0, 0.11)];
const LAYER_ANISOTROPY: u16 = 16;
const BROAD_NOISE_SCALE: f32 = 0.22;
const GRASS_NOISE_SCALE: f32 = 0.3;
const FINE_NOISE_SCALE: f32 = 0.6;
const FINE_SEED: u32 = 31;
const SNOW_OUTSIDE: f32 = 0.92;
const SNOW_IN_THE_YARD: f32 = 0.26;
const SNOW_DRIFT_EDGES: (f32, f32) = (-0.8, 3.2);
const FIRE_MELTS_SNOW: (f32, f32) = (4.0, 7.5);
const FIRE_DRIES_GROUND: (f32, f32) = (2.2, 5.2);
const GATE_TRAIL_EDGES: (f32, f32) = (0.9, 1.9);
const STATION_TRAIL_EDGES: (f32, f32) = (0.5, 1.4);
const STATION_TRAIL_STRENGTH: f32 = 0.85;
const TRAIL_BEYOND_THE_GATE: f32 = 23.0;
const SHELTER_EDGES: (f32, f32) = (1.2, 3.4);
const FORGE_GRAVEL_IN_FRONT: f32 = 1.6;
const FORGE_GRAVEL_EDGES: (f32, f32) = (0.9, 2.8);
const WELL_GRAVEL_EDGES: (f32, f32) = (1.1, 2.8);
const GRAVEL_STRENGTH: f32 = 0.9;
const PUDDLES_SMALLER_WITHIN: f32 = 5.5;
const PUDDLES_FULL_SIZE_BEYOND: f32 = 10.0;
const PUDDLE_BLOB_SCALE: f32 = 0.66;
const PUDDLE_DETAIL_SCALE: f32 = 1.65;
const PUDDLE_SPOT_THRESHOLD: f32 = 0.64;
const PUDDLE_CENTER_SHRINK: f32 = 0.09;
const PUDDLE_SPOT_SHARPNESS: f32 = 4.0;
const PUDDLE_HOLLOW_PULL: f32 = 0.3;
const PUDDLE_RUT_PATCH_SCALE: f32 = 0.8;
const PUDDLE_RUT_THRESHOLD: f32 = 0.4;
const PUDDLE_RUT_CENTER_SHRINK: f32 = 0.08;
const PUDDLE_RUT_SHARPNESS: f32 = 3.5;
const YARD_POOL_MAIN_CENTER: Vec2 = Vec2::new(-0.35, 4.45);
const YARD_POOL_MAIN_RADII: Vec2 = Vec2::new(1.65, 0.92);
const YARD_POOL_LOBE_CENTER: Vec2 = Vec2::new(0.95, 4.35);
const YARD_POOL_LOBE_RADII: Vec2 = Vec2::new(0.85, 0.62);
const YARD_POOL_NOISE_SCALE: f32 = 1.35;
const YARD_POOL_NOISE_STRENGTH: f32 = 0.42;
const YARD_POOL_DEPTH: f32 = 0.95;

pub struct RefugeGroundPlugin;

impl Plugin for RefugeGroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
            .add_systems(Startup, spawn_refuge_ground)
            .add_systems(
                Update,
                (
                    spawn_refuge_ground
                        .in_set(SessionSet::Respawn)
                        .run_if(session_started),
                    apply_ground_relief,
                ),
            );
    }
}

type GroundMaterial = ExtendedMaterial<StandardMaterial, GroundBlend>;

#[derive(Clone, Copy, Debug, ShaderType)]
struct GroundSettings {
    area: Vec4,
    relief: Vec4,
    rut_bounds: Vec4,
    rut_ends: Vec4,
    puddles: Vec4,
    rut_points: [Vec4; MAX_RUT_POINTS],
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
struct GroundBlend {
    #[uniform(100)]
    settings: GroundSettings,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    layer_colors: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    layer_normals: Handle<Image>,
    #[texture(104)]
    #[sampler(105)]
    cover_map: Handle<Image>,
}

impl MaterialExtension for GroundBlend {
    fn fragment_shader() -> ShaderRef {
        GROUND_SHADER.into()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GroundCover {
    pub mud: f32,
    pub dirt: f32,
    pub snow: f32,
    pub gravel: f32,
    pub grass: f32,
}

struct Station {
    center: Vec2,
    doorstep: Vec2,
    sheltered: bool,
}

pub struct RefugeGround {
    bonfire: Vec2,
    gate: Option<Vec2>,
    stations: Vec<Station>,
    gravel_patches: Vec<(Vec2, (f32, f32))>,
}

impl RefugeGround {
    pub fn of(simulation: &Simulation) -> Self {
        let props = simulation.props();
        let center_of = |kind: PropKind| {
            props
                .iter()
                .find(|prop| prop.kind == kind)
                .map(|prop| ground_vec(prop.position))
        };
        let forge_yard = props
            .iter()
            .find(|prop| prop.kind == PropKind::Forge)
            .map(|forge| {
                (
                    in_front_of(forge, FORGE_GRAVEL_IN_FRONT),
                    FORGE_GRAVEL_EDGES,
                )
            });
        let well_yard = center_of(PropKind::Well).map(|well| (well, WELL_GRAVEL_EDGES));
        Self {
            bonfire: ground_vec(REFUGE_BONFIRE_POSITION),
            gate: center_of(PropKind::PalisadeGate),
            stations: props.iter().filter_map(station_at).collect(),
            gravel_patches: forge_yard.into_iter().chain(well_yard).collect(),
        }
    }

    pub fn cover_at(&self, point: Vec2) -> GroundCover {
        let broad = layered_noise(point * BROAD_NOISE_SCALE, 1);
        let drying = layered_noise(point * BROAD_NOISE_SCALE, 11);
        let growing = layered_noise(point * GRASS_NOISE_SCALE, 21);
        let fine = layered_noise(point * FINE_NOISE_SCALE, FINE_SEED);
        let from_fire = point.distance(self.bonfire);
        let trail = self.trail_at(point, fine);
        let shelter = self
            .stations
            .iter()
            .filter(|station| station.sheltered)
            .map(|station| {
                let distance = point.distance(station.center) + fine * 3.0 + drying * 2.5;
                1.0 - smooth_step(SHELTER_EDGES, distance)
            })
            .fold(0.0, f32::max);

        let drift = smooth_step(SNOW_DRIFT_EDGES, depth_inside_palisade(point));
        let snow = (SNOW_OUTSIDE.lerp(SNOW_IN_THE_YARD, drift) + broad * 2.0).clamp(0.0, 1.0)
            * smooth_step(FIRE_MELTS_SNOW, from_fire + drying * 3.0)
            * (1.0 - 0.95 * trail)
            * (1.0 - shelter);
        let gravel = self
            .gravel_patches
            .iter()
            .map(|&(center, edges)| {
                let distance = point.distance(center) + fine * 3.0 + drying * 2.0;
                GRAVEL_STRENGTH * (1.0 - smooth_step(edges, distance))
            })
            .fold(0.0, f32::max);
        let dirt = (1.0 - smooth_step(FIRE_DRIES_GROUND, from_fire + drying * 4.0 + fine * 2.5))
            .max(shelter * 0.9)
            .max((drying * 3.0).clamp(0.0, 0.8) * (1.0 - trail));
        let grass =
            (growing * 4.5).clamp(0.0, 0.85) * (1.0 - trail) * smooth_step((3.5, 6.0), from_fire);

        let mut uncovered = 1.0 - snow;
        let mut take = |share: f32| {
            let taken = share * uncovered;
            uncovered -= taken;
            taken
        };
        let gravel = take(gravel);
        let dirt = take(dirt);
        let grass = take(grass);
        GroundCover {
            mud: uncovered,
            dirt,
            snow,
            gravel,
            grass,
        }
    }

    pub fn smooth_trail_share(&self, point: Vec2) -> f32 {
        self.trail_at(
            point,
            value_noise(point * FINE_NOISE_SCALE, FINE_SEED) - 0.5,
        )
    }

    fn trail_at(&self, point: Vec2, fine: f32) -> f32 {
        let wander = fine * 1.6;
        let to_gate = self.gate.map_or(0.0, |gate| {
            let outside = gate + Vec2::Y * TRAIL_BEYOND_THE_GATE;
            let distance = distance_to_segment(point, self.bonfire, gate)
                .min(distance_to_segment(point, gate, outside));
            1.0 - smooth_step(GATE_TRAIL_EDGES, distance + wander)
        });
        self.stations
            .iter()
            .map(|station| {
                let distance = distance_to_segment(point, self.bonfire, station.doorstep);
                STATION_TRAIL_STRENGTH * (1.0 - smooth_step(STATION_TRAIL_EDGES, distance + wander))
            })
            .fold(to_gate, f32::max)
    }
}

fn station_at(prop: &Prop) -> Option<Station> {
    let (doorstep, sheltered) = match prop.kind {
        PropKind::Forge | PropKind::ScribeDesk => (2.2, true),
        PropKind::ApothecaryTent => (2.4, true),
        PropKind::Infirmary => (2.0, true),
        PropKind::Storehouse => (1.9, true),
        PropKind::Well => (1.3, false),
        _ => return None,
    };
    Some(Station {
        center: ground_vec(prop.position),
        doorstep: in_front_of(prop, doorstep),
        sheltered,
    })
}

fn in_front_of(prop: &Prop, distance: f32) -> Vec2 {
    ground_vec(prop.position) + Vec2::new(prop.yaw.sin(), prop.yaw.cos()) * distance
}

pub fn depth_inside_palisade(point: Vec2) -> f32 {
    (point.x + REFUGE_PALISADE_HALF_WIDTH)
        .min(refuge_palisade_east(point.y) - point.x)
        .min(point.y - REFUGE_PALISADE_BACK)
        .min(refuge_palisade_south(point.x) - point.y)
}

pub fn ground_vec(vector: GroundVector) -> Vec2 {
    Vec2::new(vector.x, vector.z)
}

pub fn smooth_step((start, end): (f32, f32), value: f32) -> f32 {
    let share = ((value - start) / (end - start)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn distance_to_segment(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let span = end - start;
    let along =
        ((point - start).dot(span) / span.length_squared().max(f32::EPSILON)).clamp(0.0, 1.0);
    point.distance(start + span * along)
}

fn lattice(x: i32, z: i32, seed: u32) -> f32 {
    let mixed = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((z as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_274_126_177));
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    ((mixed ^ (mixed >> 16)) & 0xffff) as f32 / 65535.0
}

pub fn value_noise(point: Vec2, seed: u32) -> f32 {
    let cell = point.floor().as_ivec2();
    let local = point - point.floor();
    let blend = local * local * (Vec2::splat(3.0) - 2.0 * local);
    let corner = |x: i32, z: i32| lattice(cell.x + x, cell.y + z, seed);
    let near = corner(0, 0).lerp(corner(1, 0), blend.x);
    let far = corner(0, 1).lerp(corner(1, 1), blend.x);
    near.lerp(far, blend.y)
}

pub fn layered_noise(point: Vec2, seed: u32) -> f32 {
    NOISE_OCTAVES
        .iter()
        .zip(seed..)
        .map(|(&(scale, weight), octave_seed)| weight * value_noise(point * scale, octave_seed))
        .sum::<f32>()
        - 0.5
}

fn cover_map(ground: &RefugeGround, area: &FloorArea) -> Image {
    let min = ground_vec(area.min);
    let cells = ((ground_vec(area.max) - min) * COVER_CELLS_PER_METRE).as_uvec2();
    let mut pixels = Vec::with_capacity((cells.x * cells.y * 4) as usize);
    for row in 0..cells.y {
        for column in 0..cells.x {
            let cell = Vec2::new(column as f32, row as f32) + Vec2::splat(0.5);
            let cover = ground.cover_at(min + cell / COVER_CELLS_PER_METRE);
            pixels.extend(
                [cover.dirt, cover.snow, cover.gravel, cover.grass]
                    .map(|share| (share * 255.0).round() as u8),
            );
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: cells.x,
            height: cells.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

fn layered_texture(asset_server: &AssetServer, path: &'static str, is_srgb: bool) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = is_srgb;
            settings.array_layout = Some(ImageArrayLayout::RowCount { rows: LAYER_COUNT });
            let mut descriptor = ImageSamplerDescriptor::linear();
            descriptor.anisotropy_clamp = LAYER_ANISOTROPY;
            descriptor.set_address_mode(ImageAddressMode::Repeat);
            settings.sampler = ImageSampler::Descriptor(descriptor);
        })
        .load(path)
}

#[allow(clippy::too_many_arguments)]
fn spawn_refuge_ground(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    asset_server: Res<AssetServer>,
    relief: Res<ReliefShown>,
    terrain: Res<Terrain>,
    mut pending_mipmaps: ResMut<PendingMipmaps>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let Some(mesh) = terrain.mesh() else {
        return;
    };
    let mesh = meshes.add(mesh);
    let route = CartRoutes::of(&simulation.0);
    let rut_ends = route.as_ref().map_or(Vec4::ZERO, CartRoutes::route_ends);
    let rut_bounds = route.as_ref().map_or(Vec4::ZERO, CartRoutes::bounds);
    let rut_points = route
        .as_ref()
        .map_or([Vec4::ZERO; MAX_RUT_POINTS], CartRoutes::packed_points);
    let ground = RefugeGround::of(&simulation.0);
    for area in simulation.0.layout().areas() {
        if area.kind != AreaKind::Ground {
            continue;
        }
        let min = ground_vec(area.min);
        let size = ground_vec(area.max) - min;
        let layer_colors = layered_texture(&asset_server, LAYER_COLORS, true);
        let layer_normals = layered_texture(&asset_server, LAYER_NORMALS, false);
        pending_mipmaps.request(layer_colors.clone());
        pending_mipmaps.request(layer_normals.clone());
        commands.spawn((
            Name::new("RefugeGround"),
            SessionEntity,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(
                materials.add(GroundMaterial {
                    base: StandardMaterial::default(),
                    extension: GroundBlend {
                        settings: GroundSettings {
                            area: min.extend(size.x).extend(size.y),
                            relief: relief_setting(&relief),
                            rut_bounds,
                            rut_ends,
                            puddles: ground_vec(REFUGE_BONFIRE_POSITION)
                                .extend(PUDDLES_SMALLER_WITHIN)
                                .extend(PUDDLES_FULL_SIZE_BEYOND),
                            rut_points,
                        },
                        layer_colors,
                        layer_normals,
                        cover_map: images.add(cover_map(&ground, area)),
                    },
                }),
            ),
            NotShadowCaster,
        ));
    }
}

fn relief_setting(relief: &ReliefShown) -> Vec4 {
    Vec4::new(if relief.0 { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0)
}

fn yard_pool(point: Vec2) -> f32 {
    let main_dist = ((point - YARD_POOL_MAIN_CENTER) / YARD_POOL_MAIN_RADII).length();
    let lobe_dist = ((point - YARD_POOL_LOBE_CENTER) / YARD_POOL_LOBE_RADII).length();
    let warp = (shader_value_noise(point * YARD_POOL_NOISE_SCALE + Vec2::new(14.2, 6.8)) - 0.5)
        * YARD_POOL_NOISE_STRENGTH;
    let dist = main_dist.min(lobe_dist) + warp;
    (1.0 - dist) * YARD_POOL_DEPTH
}

pub fn is_puddle_at(simulation: &Simulation, terrain: &Terrain, point: Vec2) -> bool {
    if !simulation
        .layout()
        .areas()
        .iter()
        .any(|area| area.kind == AreaKind::Ground)
    {
        return false;
    }
    let pool = yard_pool(point);
    let ground = RefugeGround::of(simulation);
    let cover = ground.cover_at(point);
    let snow = cover.snow.max(terrain.crest_snow_at(point));
    let keep = (1.0 - snow) / (1.0 - cover.snow).max(0.001);
    let mud = cover.mud * keep;
    let dirt = cover.dirt * keep;
    let gravel = cover.gravel * keep;
    let grass = cover.grass * keep;
    let wet_ground =
        smooth_step((0.35, 0.7), mud + dirt * 0.4) * (1.0 - smooth_step((0.45, 0.8), snow));
    let ground_softness =
        (mud + snow * 0.95 + dirt * 0.72 + gravel * 0.55 + grass * 0.65).clamp(0.55, 1.0);
    let rut = CartRoutes::of(simulation)
        .map_or(0.0, |routes| routes.rut_profile(point) * ground_softness);
    let hollow = 1.0 - smooth_step((0.78, 1.02), terrain.shade_at(point));
    let bonfire = ground_vec(REFUGE_BONFIRE_POSITION);
    let center_share = 1.0
        - smooth_step(
            (PUDDLES_SMALLER_WITHIN, PUDDLES_FULL_SIZE_BEYOND),
            point.distance(bonfire),
        );
    let blobs = shader_value_noise(point * PUDDLE_BLOB_SCALE + Vec2::new(23.1, 7.9)) * 0.6
        + shader_value_noise(point * PUDDLE_DETAIL_SCALE + Vec2::new(3.3, 41.7)) * 0.4;
    let spot_threshold = PUDDLE_SPOT_THRESHOLD + center_share * PUDDLE_CENTER_SHRINK;
    let spot =
        (blobs + (hollow - 0.5) * PUDDLE_HOLLOW_PULL - spot_threshold) * PUDDLE_SPOT_SHARPNESS;
    let rut_patch = shader_value_noise(point * PUDDLE_RUT_PATCH_SCALE + Vec2::new(31.7, 13.3));
    let rut_threshold = PUDDLE_RUT_THRESHOLD + center_share * PUDDLE_RUT_CENTER_SHRINK;
    let groove = (rut.clamp(0.0, 1.0) * rut_patch - rut_threshold) * PUDDLE_RUT_SHARPNESS;
    let base = (-1.0_f32).lerp(spot.max(groove), wet_ground);
    base.max(pool) > 0.0
}

fn apply_ground_relief(
    relief: Res<ReliefShown>,
    grounds: Query<&MeshMaterial3d<GroundMaterial>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    if !relief.is_changed() {
        return;
    }
    for ground in &grounds {
        if let Some(mut material) = materials.get_mut(&ground.0) {
            material.extension.settings.relief.x = relief_setting(&relief).x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puddles_exist_only_in_the_refuge_and_not_under_the_bonfire() {
        let dungeon = Simulation::new();
        let dungeon_terrain = Terrain::of(&dungeon);
        assert!(!is_puddle_at(&dungeon, &dungeon_terrain, Vec2::ZERO));

        let refuge = Simulation::at_refuge();
        let refuge_terrain = Terrain::of(&refuge);
        assert!(!is_puddle_at(
            &refuge,
            &refuge_terrain,
            ground_vec(REFUGE_BONFIRE_POSITION)
        ));

        let mut found = false;
        for z in -12..=16 {
            for x in -12..=12 {
                if is_puddle_at(
                    &refuge,
                    &refuge_terrain,
                    Vec2::new(x as f32 * 0.5, z as f32 * 0.5),
                ) {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }
        assert!(found);
    }
}
