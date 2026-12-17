use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::math::Rect;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use valefrio_sim::{AreaKind, Collider, DungeonLayout, GroundVector, SurfaceKind, WALL_CELL_SIZE};

use crate::arena::facing_rotation;
use crate::occlusion_fade::CameraOccluder;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::surface_relief::SurfaceRelief;

const WALL_HEIGHT: f32 = 2.5;
const PILLAR_HEIGHT: f32 = 3.0;
const FLOOR_TILE_METRES: f32 = 2.0;
const WALL_TILE_METRES: f32 = 2.0;
const SURFACE_PATCH_LIFT: f32 = 0.01;
const CRACK_SURFACE_OFFSET: f32 = 0.02;
const CRACK_HEIGHT: f32 = 1.8;
const CRACK_ASPECT: f32 = 83.0 / 230.0;
const CRACK_ALPHA_CUTOFF: f32 = 0.5;
const SURFACE_ROUGHNESS: f32 = 0.95;
const WALL_ATLAS_FACE_SHARE: f32 = 320.0 / 576.0;
const PILLAR_ATLAS_FACE_SHARE: f32 = 384.0 / 512.0;
const FLOOR_VARIANT_ROLLS: u32 = 100;
const FLOOR_VARIANTS: [(&str, &str, u32); 3] = [
    (
        "environment/floor_stone_bones.png",
        "environment/floor_stone_bones_normal.png",
        8,
    ),
    (
        "environment/floor_stone_moss.png",
        "environment/floor_stone_moss_normal.png",
        38,
    ),
    (
        "environment/floor_stone.png",
        "environment/floor_stone_normal.png",
        100,
    ),
];
const WOOD_FLOOR_TEXTURE: &str = "environment/floor_wood.png";
const WOOD_FLOOR_RELIEF: &str = "environment/floor_wood_normal.png";
const WALL_ATLAS_TEXTURE: &str = "environment/wall_atlas.png";
const WALL_ATLAS_RELIEF: &str = "environment/wall_atlas_normal.png";
const PILLAR_ATLAS_TEXTURE: &str = "environment/pillar_atlas.png";
const PILLAR_ATLAS_RELIEF: &str = "environment/pillar_atlas_normal.png";
const WALL_CRACK_TEXTURE: &str = "environment/wall_crack.png";
const RGBA_BYTES: usize = 4;
const SIDE_FACES: [(Vec3, Vec3); 4] = [
    (Vec3::Z, Vec3::X),
    (Vec3::NEG_Z, Vec3::NEG_X),
    (Vec3::X, Vec3::NEG_Z),
    (Vec3::NEG_X, Vec3::Z),
];

pub struct DungeonArtPlugin;

impl Plugin for DungeonArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingMipmaps>()
            .add_systems(Startup, spawn_dungeon_art)
            .add_systems(
                Update,
                spawn_dungeon_art
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(Update, build_pending_mipmaps);
    }
}

#[derive(Default)]
struct QuadBatch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    tangents: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl QuadBatch {
    fn push(&mut self, corners: [Vec3; 4], normal: Vec3, uv: Rect) {
        let first = self.positions.len() as u32;
        let tangent = (corners[1] - corners[0]).normalize();
        let image_up = (corners[0] - corners[3]).normalize();
        let handedness = normal.cross(tangent).dot(image_up).signum();
        let corner_uvs = [
            uv.min,
            Vec2::new(uv.max.x, uv.min.y),
            uv.max,
            Vec2::new(uv.min.x, uv.max.y),
        ];
        for (corner, corner_uv) in corners.into_iter().zip(corner_uvs) {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.tangents.push(tangent.extend(handedness).to_array());
            self.uvs.push(corner_uv.to_array());
        }
        self.indices
            .extend([first, first + 3, first + 2, first, first + 2, first + 1]);
    }

    fn push_ground(&mut self, min: Vec2, max: Vec2, height: f32, tile_metres: f32) {
        self.push(
            [
                Vec3::new(min.x, height, min.y),
                Vec3::new(max.x, height, min.y),
                Vec3::new(max.x, height, max.y),
                Vec3::new(min.x, height, max.y),
            ],
            Vec3::Y,
            Rect::from_corners(min / tile_metres, max / tile_metres),
        );
    }

    fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

struct BlockArt {
    size: Vec3,
    side_u: Box<dyn Fn(Vec3, Vec3) -> (f32, f32)>,
    side_v: (f32, f32),
    top: Rect,
}

impl BlockArt {
    fn mesh(&self) -> Mesh {
        let half = self.size * 0.5;
        let mut batch = QuadBatch::default();
        for (normal, right) in SIDE_FACES {
            let center = normal * half;
            let across = right * half;
            let up = Vec3::Y * half.y;
            let (u_min, u_max) = (self.side_u)(normal, right);
            batch.push(
                [
                    center - across + up,
                    center + across + up,
                    center + across - up,
                    center - across - up,
                ],
                normal,
                Rect::new(u_min, self.side_v.0, u_max, self.side_v.1),
            );
        }
        batch.push(
            [
                Vec3::new(-half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, -half.z),
                Vec3::new(half.x, half.y, half.z),
                Vec3::new(-half.x, half.y, half.z),
            ],
            Vec3::Y,
            self.top,
        );
        batch.into_mesh()
    }
}

fn wall_block_art(cell_min: IVec2) -> BlockArt {
    let tiles_per_cell = WALL_CELL_SIZE / WALL_TILE_METRES;
    let tile_offset = move |coordinate: i32| {
        coordinate.rem_euclid(WALL_TILE_METRES as i32) as f32 * tiles_per_cell
    };
    let face_left_edge = move |normal: Vec3, right: Vec3| {
        let center = Vec2::new(cell_min.x as f32, cell_min.y as f32) + Vec2::splat(0.5);
        let face_center = center + Vec2::new(normal.x, normal.z) * 0.5;
        (face_center.dot(Vec2::new(right.x, right.z)) - 0.5).round() as i32
    };
    let top_u = tile_offset(cell_min.x);
    let top_v = WALL_ATLAS_FACE_SHARE + tile_offset(cell_min.y) * (1.0 - WALL_ATLAS_FACE_SHARE);
    BlockArt {
        size: Vec3::new(WALL_CELL_SIZE, WALL_HEIGHT, WALL_CELL_SIZE),
        side_u: Box::new(move |normal, right| {
            let start = tile_offset(face_left_edge(normal, right));
            (start, start + tiles_per_cell)
        }),
        side_v: (0.0, WALL_ATLAS_FACE_SHARE),
        top: Rect::new(
            top_u,
            top_v,
            top_u + tiles_per_cell,
            top_v + tiles_per_cell * (1.0 - WALL_ATLAS_FACE_SHARE),
        ),
    }
}

fn pillar_block_art(size: Vec3) -> BlockArt {
    BlockArt {
        size,
        side_u: Box::new(|_, _| (0.0, 1.0)),
        side_v: (0.0, PILLAR_ATLAS_FACE_SHARE),
        top: Rect::new(0.0, PILLAR_ATLAS_FACE_SHARE, 1.0, 1.0),
    }
}

#[derive(Resource, Default)]
pub struct PendingMipmaps(Vec<Handle<Image>>);

impl PendingMipmaps {
    pub fn request(&mut self, texture: Handle<Image>) {
        self.0.push(texture);
    }
}

fn build_pending_mipmaps(mut pending: ResMut<PendingMipmaps>, mut images: ResMut<Assets<Image>>) {
    if pending.0.is_empty() {
        return;
    }
    pending.0.retain(|handle| match images.get_mut(handle) {
        Some(mut image) => {
            add_mipmaps(&mut image);
            false
        }
        None => true,
    });
}

fn add_mipmaps(image: &mut Image) {
    let size = image.texture_descriptor.size;
    let (width, height) = (size.width as usize, size.height as usize);
    let layer_bytes = width * height * RGBA_BYTES;
    let Some(base) = image.data.take() else {
        return;
    };
    if image.texture_descriptor.mip_level_count > 1
        || base.len() != layer_bytes * size.depth_or_array_layers as usize
    {
        image.data = Some(base);
        return;
    }
    image.texture_descriptor.mip_level_count = width.max(height).ilog2() + 1;
    image.data = Some(
        base.chunks_exact(layer_bytes)
            .flat_map(|layer| mipmap_chain(layer, width, height))
            .collect(),
    );
}

fn mipmap_chain(base: &[u8], mut width: usize, mut height: usize) -> Vec<u8> {
    let mut levels = base.to_vec();
    let mut previous = base.to_vec();
    while width > 1 || height > 1 {
        let next_width = (width / 2).max(1);
        let next_height = (height / 2).max(1);
        let mut next = vec![0; next_width * next_height * RGBA_BYTES];
        for y in 0..next_height {
            for x in 0..next_width {
                for channel in 0..RGBA_BYTES {
                    let sum: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .iter()
                        .map(|&(dx, dy)| {
                            let source_x = (x * 2 + dx).min(width - 1);
                            let source_y = (y * 2 + dy).min(height - 1);
                            previous[(source_y * width + source_x) * RGBA_BYTES + channel] as u32
                        })
                        .sum();
                    next[(y * next_width + x) * RGBA_BYTES + channel] = (sum / 4) as u8;
                }
            }
        }
        levels.extend_from_slice(&next);
        previous = next;
        width = next_width;
        height = next_height;
    }
    levels
}

fn relief_material(texture: Handle<Image>, relief: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        normal_map_texture: Some(relief),
        ..textured_material(texture)
    }
}

fn textured_material(texture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(texture),
        perceptual_roughness: SURFACE_ROUGHNESS,
        ..default()
    }
}

fn block_of(cell: IVec2) -> IVec2 {
    cell.div_euclid(IVec2::splat(FLOOR_TILE_METRES as i32))
}

fn block_roll(block: IVec2) -> u32 {
    let mut hash =
        (block.x as u32).wrapping_mul(0x9E37_79B1) ^ (block.y as u32).wrapping_mul(0x85EB_CA77);
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0xC2B2_AE3D);
    hash ^= hash >> 13;
    hash % FLOOR_VARIANT_ROLLS
}

fn floor_variant(cell: IVec2) -> usize {
    let roll = block_roll(block_of(cell));
    FLOOR_VARIANTS
        .iter()
        .position(|&(_, _, threshold)| roll < threshold)
        .unwrap_or(FLOOR_VARIANTS.len() - 1)
}

fn is_ground_cell(layout: &DungeonLayout, cell: IVec2) -> bool {
    let center = GroundVector::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5);
    layout
        .areas()
        .iter()
        .any(|area| area.kind == AreaKind::Ground && area.contains(center))
}

fn walkable_cells(layout: &DungeonLayout) -> Vec<IVec2> {
    let mut min = IVec2::MAX;
    let mut max = IVec2::MIN;
    for area in layout.areas() {
        min = min.min(IVec2::new(
            area.min.x.floor() as i32,
            area.min.z.floor() as i32,
        ));
        max = max.max(IVec2::new(
            area.max.x.ceil() as i32,
            area.max.z.ceil() as i32,
        ));
    }
    let mut cells = Vec::new();
    for z in min.y..max.y {
        for x in min.x..max.x {
            let center = valefrio_sim::GroundVector::new(x as f32 + 0.5, z as f32 + 0.5);
            if layout.is_walkable(center) {
                cells.push(IVec2::new(x, z));
            }
        }
    }
    cells
}

#[derive(bevy::ecs::system::SystemParam)]
struct ArtAssets<'w> {
    asset_server: Res<'w, AssetServer>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    pending_mipmaps: ResMut<'w, PendingMipmaps>,
}

impl ArtAssets<'_> {
    fn pixel_texture(&mut self, path: &'static str) -> Handle<Image> {
        self.load_texture(path, true)
    }

    fn relief_texture(&mut self, path: &'static str) -> Handle<Image> {
        self.load_texture(path, false)
    }

    fn load_texture(&mut self, path: &'static str, is_srgb: bool) -> Handle<Image> {
        let texture = self
            .asset_server
            .load_builder()
            .with_settings(move |settings: &mut ImageLoaderSettings| {
                settings.is_srgb = is_srgb;
                let mut descriptor = ImageSamplerDescriptor::nearest();
                descriptor.min_filter = ImageFilterMode::Linear;
                descriptor.mipmap_filter = ImageFilterMode::Linear;
                descriptor.set_address_mode(ImageAddressMode::Repeat);
                settings.sampler = ImageSampler::Descriptor(descriptor);
            })
            .load(path);
        self.pending_mipmaps.0.push(texture.clone());
        texture
    }
}

fn spawn_dungeon_art(
    mut commands: Commands,
    mut assets: ArtAssets,
    simulation: Res<SimulationWorld>,
) {
    spawn_floor(&mut commands, &mut assets, simulation.0.layout());
    spawn_surface_patches(&mut commands, &mut assets, &simulation);
    spawn_walls(&mut commands, &mut assets, simulation.0.layout());
    spawn_pillars(&mut commands, &mut assets, &simulation);
    spawn_wall_cracks(&mut commands, &mut assets, &simulation);
}

fn spawn_floor(commands: &mut Commands, assets: &mut ArtAssets, layout: &DungeonLayout) {
    let mut batches: Vec<QuadBatch> = FLOOR_VARIANTS
        .iter()
        .map(|_| QuadBatch::default())
        .collect();
    for cell in walkable_cells(layout) {
        if is_ground_cell(layout, cell) {
            continue;
        }
        let min = cell.as_vec2();
        batches[floor_variant(cell)].push_ground(min, min + Vec2::ONE, 0.0, FLOOR_TILE_METRES);
    }
    for ((path, relief_path, _), batch) in FLOOR_VARIANTS.iter().zip(batches) {
        if batch.is_empty() {
            continue;
        }
        let texture = assets.pixel_texture(path);
        let relief = assets.relief_texture(relief_path);
        commands.spawn((
            Name::new("Floor"),
            SessionEntity,
            Mesh3d(assets.meshes.add(batch.into_mesh())),
            MeshMaterial3d(
                assets
                    .materials
                    .add(relief_material(texture, relief.clone())),
            ),
            SurfaceRelief(relief),
        ));
    }
}

fn spawn_surface_patches(
    commands: &mut Commands,
    assets: &mut ArtAssets,
    simulation: &SimulationWorld,
) {
    let mut wood = QuadBatch::default();
    for patch in simulation.0.surface_patches() {
        if patch.kind == SurfaceKind::Wood {
            wood.push_ground(
                Vec2::new(patch.min.x, patch.min.z),
                Vec2::new(patch.max.x, patch.max.z),
                SURFACE_PATCH_LIFT,
                FLOOR_TILE_METRES,
            );
        }
    }
    if wood.is_empty() {
        return;
    }
    let texture = assets.pixel_texture(WOOD_FLOOR_TEXTURE);
    let relief = assets.relief_texture(WOOD_FLOOR_RELIEF);
    commands.spawn((
        Name::new("WoodenFloor"),
        SessionEntity,
        Mesh3d(assets.meshes.add(wood.into_mesh())),
        MeshMaterial3d(
            assets
                .materials
                .add(relief_material(texture, relief.clone())),
        ),
        SurfaceRelief(relief),
    ));
}

fn spawn_walls(commands: &mut Commands, assets: &mut ArtAssets, layout: &DungeonLayout) {
    let texture = assets.pixel_texture(WALL_ATLAS_TEXTURE);
    let relief = assets.relief_texture(WALL_ATLAS_RELIEF);
    let half_extents = Vec3::new(WALL_CELL_SIZE, WALL_HEIGHT, WALL_CELL_SIZE) * 0.5;
    let tile_cells = WALL_TILE_METRES as i32;
    let mut meshes_by_phase: HashMap<IVec2, Handle<Mesh>> = HashMap::new();
    for wall in layout.walls() {
        let cell_min = IVec2::new(
            (wall.position.x - WALL_CELL_SIZE * 0.5).round() as i32,
            (wall.position.z - WALL_CELL_SIZE * 0.5).round() as i32,
        );
        let phase = cell_min.rem_euclid(IVec2::splat(tile_cells));
        let mesh = meshes_by_phase
            .entry(phase)
            .or_insert_with(|| assets.meshes.add(wall_block_art(phase).mesh()))
            .clone();
        commands.spawn((
            Name::new("Wall"),
            SessionEntity,
            Mesh3d(mesh),
            MeshMaterial3d(
                assets
                    .materials
                    .add(relief_material(texture.clone(), relief.clone())),
            ),
            SurfaceRelief(relief.clone()),
            Transform::from_xyz(wall.position.x, WALL_HEIGHT * 0.5, wall.position.z),
            CameraOccluder::new(half_extents),
        ));
    }
}

fn spawn_pillars(commands: &mut Commands, assets: &mut ArtAssets, simulation: &SimulationWorld) {
    let texture = assets.pixel_texture(PILLAR_ATLAS_TEXTURE);
    let relief = assets.relief_texture(PILLAR_ATLAS_RELIEF);
    for obstacle in simulation.0.obstacles() {
        let has_relief = matches!(obstacle.collider, Collider::Box { .. });
        let (mesh, footprint) = match obstacle.collider {
            Collider::Box { half_extents } => {
                let size = Vec3::new(half_extents.x * 2.0, PILLAR_HEIGHT, half_extents.z * 2.0);
                (
                    pillar_block_art(size).mesh(),
                    Vec2::new(half_extents.x, half_extents.z),
                )
            }
            Collider::Circle { radius } => (
                Cylinder::new(radius, PILLAR_HEIGHT).into(),
                Vec2::splat(radius),
            ),
        };
        let material = if has_relief {
            relief_material(texture.clone(), relief.clone())
        } else {
            textured_material(texture.clone())
        };
        let mut pillar = commands.spawn((
            Name::new("Pillar"),
            SessionEntity,
            Mesh3d(assets.meshes.add(mesh)),
            MeshMaterial3d(assets.materials.add(material)),
            CameraOccluder::new(Vec3::new(footprint.x, PILLAR_HEIGHT * 0.5, footprint.y)),
            Transform::from_xyz(
                obstacle.position.x,
                PILLAR_HEIGHT * 0.5,
                obstacle.position.z,
            )
            .with_rotation(Quat::from_rotation_y(obstacle.yaw)),
        ));
        if has_relief {
            pillar.insert(SurfaceRelief(relief.clone()));
        }
    }
}

fn spawn_wall_cracks(
    commands: &mut Commands,
    assets: &mut ArtAssets,
    simulation: &SimulationWorld,
) {
    let texture = assets.pixel_texture(WALL_CRACK_TEXTURE);
    let material = assets.materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Mask(CRACK_ALPHA_CUTOFF),
        ..textured_material(texture)
    });
    let mesh = assets
        .meshes
        .add(Rectangle::new(CRACK_HEIGHT * CRACK_ASPECT, CRACK_HEIGHT));
    for crack in simulation.0.wall_cracks() {
        let face = crack.position + crack.facing * CRACK_SURFACE_OFFSET;
        commands.spawn((
            Name::new("WallCrack"),
            SessionEntity,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(face.x, CRACK_HEIGHT * 0.5, face.z)
                .with_rotation(facing_rotation(crack.facing)),
        ));
    }
}
