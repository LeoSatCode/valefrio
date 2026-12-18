use std::collections::VecDeque;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::{ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use valefrio_sim::{GroundVector, SurfaceKind};

use crate::hero::HeroModel;
use crate::hero_sounds::{Foot, Footstep, Footwear};
use crate::refuge_art::is_outdoor;
use crate::refuge_ground::{GroundCover, RefugeGround, is_puddle_at};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::streaks::StreakDice;
use crate::terrain::Terrain;

const PRINT_TEXTURE: &str = "environment/refuge/footprints.png";
const PRINT_RELIEF: &str = "environment/refuge/footprints_normal.png";
const PRINT_SURFACE: &str = "environment/refuge/footprints_surface.png";
const PRINT_SIZE: Vec2 = Vec2::new(0.25, 0.5);
const PRINT_LIFT: f32 = 0.012;
const PRINT_COLUMNS: u32 = 2;
const PRINT_ROWS: u32 = 4;
const PRINT_SORT_BIAS: f32 = -100.0;
const ATLAS_COLUMNS: f32 = 3.0;
const ATLAS_ROWS: f32 = 2.0;
const ANKLE_TO_PRINT_CENTER: f32 = 0.55;
const YAW_JITTER: f32 = 0.08;
const MAX_PRINTS: usize = 180;
const PRINTS_WORN_BY_NEWER_ONES: f32 = 50.0;
const PRINT_FRESH_SECONDS: f32 = 12.0;
const PRINT_WEAR_TRANSITION_SECONDS: f32 = 3.0;
const PRINT_WORN_STRENGTH: f32 = 0.42;
const PRINT_FADE_START_SECONDS: f32 = 26.0;
const PRINT_SECONDS: f32 = 32.0;
const MIN_PRINT_SPACING: f32 = 0.12;
const ROUGH_GROUND_STRENGTH: f32 = 0.4;
const FIRM_GROUND_STRENGTH: f32 = 0.85;
const SNOW_HOLDS_PRINT: f32 = 0.45;

pub struct FootprintsPlugin;

impl Plugin for FootprintsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_footprint_trail)
            .add_systems(
                Update,
                (
                    spawn_footprint_trail
                        .in_set(SessionSet::Respawn)
                        .run_if(session_started),
                    wear_footprints,
                ),
            )
            .add_observer(leave_footprint);
    }
}

#[derive(Clone, Copy)]
enum PrintLook {
    Frost,
    Soil,
    Mud,
}

impl PrintLook {
    fn atlas_column(self) -> f32 {
        match self {
            Self::Frost => 0.0,
            Self::Soil => 1.0,
            Self::Mud => 2.0,
        }
    }
}

struct Footprint {
    center: Vec2,
    heading: Vec2,
    foot: Foot,
    footwear: Footwear,
    look: PrintLook,
    strength: f32,
    age: f32,
}

#[derive(Component)]
struct FootprintTrail {
    prints: VecDeque<Footprint>,
    dice: StreakDice,
}

fn spawn_footprint_trail(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !is_outdoor(&simulation.0) {
        return;
    }
    commands.spawn((
        Name::new("Footprints"),
        SessionEntity,
        FootprintTrail {
            prints: VecDeque::new(),
            dice: StreakDice(0x5EED),
        },
        Mesh3d(meshes.add(trail_mesh(&VecDeque::new(), &terrain))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(print_texture(&asset_server, PRINT_TEXTURE, true)),
            normal_map_texture: Some(print_texture(&asset_server, PRINT_RELIEF, false)),
            metallic_roughness_texture: Some(print_texture(&asset_server, PRINT_SURFACE, false)),
            perceptual_roughness: 1.0,
            metallic: 0.0,
            alpha_mode: AlphaMode::Blend,
            depth_bias: PRINT_SORT_BIAS,
            ..default()
        })),
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn print_texture(asset_server: &AssetServer, path: &'static str, is_srgb: bool) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = is_srgb;
            let mut descriptor = ImageSamplerDescriptor::nearest();
            descriptor.min_filter = ImageFilterMode::Linear;
            settings.sampler = ImageSampler::Descriptor(descriptor);
        })
        .load(path)
}

#[allow(clippy::too_many_arguments)]
fn leave_footprint(
    footstep: On<Footstep>,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    heroes: Query<Entity, With<HeroModel>>,
    children: Query<&Children>,
    bones: Query<(&Name, &GlobalTransform)>,
    mut trails: Query<&mut FootprintTrail>,
) {
    let (Ok(hero), Ok(mut trail)) = (heroes.single(), trails.single_mut()) else {
        return;
    };
    let (ankle_bone, toe_bone) = foot_bones(footstep.foot);
    let bone_on_ground = |wanted: &str| {
        children.iter_descendants(hero).find_map(|bone| {
            let (name, transform) = bones.get(bone).ok()?;
            (name.as_str() == wanted).then(|| transform.translation().xz())
        })
    };
    let (Some(ankle), Some(toe)) = (bone_on_ground(ankle_bone), bone_on_ground(toe_bone)) else {
        return;
    };
    let Some(foot_heading) = (toe - ankle).try_normalize() else {
        return;
    };
    let center = ankle.lerp(toe, ANKLE_TO_PRINT_CENTER);
    let stepped_there_already = trail.prints.iter().rev().take(2).any(|print| {
        print.foot == footstep.foot && print.center.distance(center) < MIN_PRINT_SPACING
    });
    if stepped_there_already
        || simulation
            .0
            .surface_at(GroundVector::new(center.x, center.y))
            != SurfaceKind::Dirt
        || is_puddle_at(&simulation.0, &terrain, center)
    {
        return;
    }
    let mut cover = RefugeGround::of(&simulation.0).cover_at(center);
    cover.snow = cover.snow.max(terrain.crest_snow_at(center));
    let (look, strength) = print_on(&cover);
    let heading =
        Vec2::from_angle(trail.dice.between(-YAW_JITTER, YAW_JITTER)).rotate(foot_heading);
    trail.prints.push_back(Footprint {
        center,
        heading,
        foot: footstep.foot,
        footwear: Footwear::worn_by(&simulation.0.player().loadout),
        look,
        strength,
        age: 0.0,
    });
    while trail.prints.len() > MAX_PRINTS {
        trail.prints.pop_front();
    }
}

fn foot_bones(foot: Foot) -> (&'static str, &'static str) {
    match foot {
        Foot::Left => ("mixamorig:LeftFoot", "mixamorig:LeftToeBase"),
        Foot::Right => ("mixamorig:RightFoot", "mixamorig:RightToeBase"),
    }
}

fn print_on(cover: &GroundCover) -> (PrintLook, f32) {
    let rough = cover.gravel + cover.grass;
    if cover.snow >= SNOW_HOLDS_PRINT {
        (PrintLook::Frost, 1.0)
    } else if rough > cover.mud.max(cover.dirt) {
        (PrintLook::Soil, ROUGH_GROUND_STRENGTH)
    } else if cover.dirt > cover.mud {
        (PrintLook::Soil, FIRM_GROUND_STRENGTH)
    } else {
        (PrintLook::Mud, 1.0)
    }
}

fn wear_footprints(
    time: Res<Time>,
    terrain: Res<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut trails: Query<(&mut FootprintTrail, &Mesh3d)>,
) {
    for (mut trail, mesh) in &mut trails {
        if trail.prints.is_empty() {
            continue;
        }
        for print in &mut trail.prints {
            print.age += time.delta_secs();
        }
        while trail
            .prints
            .front()
            .is_some_and(|print| print.age >= PRINT_SECONDS)
        {
            trail.prints.pop_front();
        }
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            *mesh = trail_mesh(&trail.prints, &terrain);
        }
    }
}

fn print_stage_factor(age: f32) -> f32 {
    if age <= PRINT_FRESH_SECONDS {
        1.0
    } else if age < PRINT_FRESH_SECONDS + PRINT_WEAR_TRANSITION_SECONDS {
        let share = (age - PRINT_FRESH_SECONDS) / PRINT_WEAR_TRANSITION_SECONDS;
        1.0 + (PRINT_WORN_STRENGTH - 1.0) * share
    } else if age <= PRINT_FADE_START_SECONDS {
        PRINT_WORN_STRENGTH
    } else {
        let fade_duration = PRINT_SECONDS - PRINT_FADE_START_SECONDS;
        let remaining = ((PRINT_SECONDS - age) / fade_duration).clamp(0.0, 1.0);
        PRINT_WORN_STRENGTH * remaining
    }
}

fn print_opacity(print: &Footprint, newer_prints: usize) -> f32 {
    let time_factor = print_stage_factor(print.age);
    let room_left =
        ((MAX_PRINTS - newer_prints.min(MAX_PRINTS)) as f32 / PRINTS_WORN_BY_NEWER_ONES).min(1.0);
    print.strength * time_factor.min(room_left)
}

fn trail_mesh(prints: &VecDeque<Footprint>, terrain: &Terrain) -> Mesh {
    let mut positions = vec![[0.0, 0.0, 0.0]; 3];
    let mut normals = vec![[0.0, 1.0, 0.0]; 3];
    let mut tangents = vec![[1.0, 0.0, 0.0, 1.0]; 3];
    let mut uvs = vec![[0.0, 0.0]; 3];
    let mut colors = vec![[1.0, 1.0, 1.0, 0.0]; 3];
    let mut indices = vec![0, 1, 2];
    let cell = Vec2::new(1.0 / ATLAS_COLUMNS, 1.0 / ATLAS_ROWS);
    for (index, print) in prints.iter().enumerate() {
        let first = positions.len() as u32;
        let forward = Vec3::new(print.heading.x, 0.0, print.heading.y);
        let right = forward.cross(Vec3::Y);
        let outward = match print.foot {
            Foot::Left => -right,
            Foot::Right => right,
        };
        let handedness = Vec3::Y.cross(outward).dot(forward).signum();
        let row = match print.footwear {
            Footwear::Shod => 0.0,
            Footwear::Barefoot => 1.0,
        };
        let cell_start = Vec2::new(print.look.atlas_column(), row) * cell;
        let opacity = print_opacity(print, prints.len() - 1 - index);
        for down in 0..=PRINT_ROWS {
            for across in 0..=PRINT_COLUMNS {
                let share = Vec2::new(
                    across as f32 / PRINT_COLUMNS as f32,
                    down as f32 / PRINT_ROWS as f32,
                );
                let point = print.center
                    + outward.xz() * (share.x - 0.5) * PRINT_SIZE.x
                    + print.heading * (0.5 - share.y) * PRINT_SIZE.y;
                let normal = terrain.shading_normal(point);
                let tangent = outward.reject_from_normalized(normal).normalize();
                positions.push([point.x, terrain.height_at(point) + PRINT_LIFT, point.y]);
                normals.push(normal.to_array());
                tangents.push(tangent.extend(handedness).to_array());
                uvs.push((cell_start + share * cell).to_array());
                colors.push([1.0, 1.0, 1.0, opacity]);
            }
        }
        let row_length = PRINT_COLUMNS + 1;
        for down in 0..PRINT_ROWS {
            for across in 0..PRINT_COLUMNS {
                let corner = first + down * row_length + across;
                let next = corner + 1;
                let below = corner + row_length;
                let opposite = below + 1;
                indices.extend(match print.foot {
                    Foot::Left => [corner, next, opposite, corner, opposite, below],
                    Foot::Right => [corner, below, opposite, corner, opposite, next],
                });
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprints_wear_in_two_stages_before_fading_out() {
        assert!((print_stage_factor(0.0) - 1.0).abs() < 1e-5);
        assert!((print_stage_factor(PRINT_FRESH_SECONDS) - 1.0).abs() < 1e-5);
        let mid_wear =
            print_stage_factor(PRINT_FRESH_SECONDS + PRINT_WEAR_TRANSITION_SECONDS * 0.5);
        assert!(mid_wear < 1.0 && mid_wear > PRINT_WORN_STRENGTH);
        assert!((print_stage_factor(20.0) - PRINT_WORN_STRENGTH).abs() < 1e-5);
        assert!((print_stage_factor(PRINT_FADE_START_SECONDS) - PRINT_WORN_STRENGTH).abs() < 1e-5);
        let mid_fade = print_stage_factor((PRINT_FADE_START_SECONDS + PRINT_SECONDS) * 0.5);
        assert!(mid_fade < PRINT_WORN_STRENGTH && mid_fade > 0.0);
        assert_eq!(print_stage_factor(PRINT_SECONDS), 0.0);
    }
}
