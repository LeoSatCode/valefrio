use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use valefrio_sim::{
    Collider, Prop, PropKind, REFUGE_PALISADE_BACK, REFUGE_PALISADE_GATE_Z,
    REFUGE_PALISADE_HALF_WIDTH,
};

use crate::follow_camera::FollowCamera;
use crate::refuge_art::{gate_torch_flames, is_outdoor};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const MIST_SHADER: &str = "shaders/refuge_mist.wesl";
const MAX_WARM_LIGHTS: usize = 8;
const MAX_FOOTPRINTS: usize = 16;
const MIST_MOONLIT_COLOR: Vec3 = Vec3::new(0.07, 0.09, 0.13);
const MIST_DENSITY: f32 = 0.45;
const MIST_NOISE_SCALE: f32 = 0.45;
const MIST_WIND: Vec2 = Vec2::new(0.15, 0.0);
const MIST_ELONGATION: f32 = 4.0;
const MIST_STEPS: f32 = 12.0;
const MIST_HEIGHT: f32 = 1.3;
const MIST_FLOOR: f32 = -0.2;
const MIST_EDGE_FADE: f32 = 1.5;
const MIST_CLEARANCE: f32 = 0.9;
const MIST_BEYOND_GATE: f32 = 2.5;
const BONFIRE_CLEAR_RADIUS: f32 = 2.2;
const FIRE_GLOW: Vec3 = Vec3::new(1.0, 0.45, 0.14);
const LANTERN_GLOW: Vec3 = Vec3::new(1.0, 0.6, 0.3);
const TINCTURE_GLOW: Vec3 = Vec3::new(0.5, 0.9, 0.35);
const GATE_TORCH_GLOW_RADIUS: f32 = 1.8;
const GATE_TORCH_GLOW_STRENGTH: f32 = 0.35;

struct WarmGlow {
    height: f32,
    radius: f32,
    color: Vec3,
    strength: f32,
}

#[derive(Clone, Copy, Debug, ShaderType)]
struct MistSettings {
    moonlit_color: Vec4,
    motion: Vec4,
    shape: Vec4,
    center: Vec4,
    half_extents: Vec4,
    warm_positions: [Vec4; MAX_WARM_LIGHTS],
    warm_colors: [Vec4; MAX_WARM_LIGHTS],
    footprint_placements: [Vec4; MAX_FOOTPRINTS],
    footprint_sizes: [Vec4; MAX_FOOTPRINTS],
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct MistMaterial {
    #[uniform(0)]
    settings: MistSettings,
}

impl Material for MistMaterial {
    fn fragment_shader() -> ShaderRef {
        MIST_SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub struct RefugeMistPlugin;

impl Plugin for RefugeMistPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<MistMaterial>::default())
            .add_systems(Startup, spawn_mist)
            .add_systems(
                Update,
                spawn_mist
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(Update, match_depth_prepass_to_mist);
    }
}

fn clears_mist(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::Bonfire
            | PropKind::Forge
            | PropKind::Anvil
            | PropKind::ApothecaryTent
            | PropKind::ScribeDesk
            | PropKind::Infirmary
            | PropKind::Watchtower
            | PropKind::Barricade
            | PropKind::Storehouse
            | PropKind::Well
    )
}

fn footprints(props: &[Prop]) -> ([Vec4; MAX_FOOTPRINTS], [Vec4; MAX_FOOTPRINTS]) {
    let mut placements = [Vec4::ZERO; MAX_FOOTPRINTS];
    let mut sizes = [Vec4::ZERO; MAX_FOOTPRINTS];
    let clearing = props
        .iter()
        .filter(|prop| clears_mist(prop.kind))
        .take(MAX_FOOTPRINTS);
    for (index, prop) in clearing.enumerate() {
        placements[index] = Vec4::new(prop.position.x, prop.position.z, prop.yaw, 1.0);
        sizes[index] = match (prop.kind, prop.kind.collider()) {
            (PropKind::Bonfire, _) => Vec4::new(BONFIRE_CLEAR_RADIUS, 0.0, 0.0, 0.0),
            (_, Collider::Circle { radius }) => Vec4::new(radius, 0.0, 0.0, 0.0),
            (_, Collider::Box { half_extents }) => {
                Vec4::new(half_extents.x, half_extents.z, 1.0, 0.0)
            }
        };
    }
    (placements, sizes)
}

fn warm_glow(kind: PropKind) -> Option<WarmGlow> {
    let glow = |height: f32, radius: f32, color: Vec3, strength: f32| WarmGlow {
        height,
        radius,
        color,
        strength,
    };
    match kind {
        PropKind::Bonfire => Some(glow(0.5, 4.0, FIRE_GLOW, 0.9)),
        PropKind::Forge => Some(glow(0.8, 2.6, FIRE_GLOW, 0.7)),
        PropKind::ApothecaryTent => Some(glow(1.0, 2.0, TINCTURE_GLOW, 0.22)),
        PropKind::ScribeDesk | PropKind::Infirmary | PropKind::Storehouse => {
            Some(glow(1.4, 2.0, LANTERN_GLOW, 0.25))
        }
        _ => None,
    }
}

fn warm_lights(props: &[Prop]) -> ([Vec4; MAX_WARM_LIGHTS], [Vec4; MAX_WARM_LIGHTS]) {
    let mut positions = [Vec4::ZERO; MAX_WARM_LIGHTS];
    let mut colors = [Vec4::ZERO; MAX_WARM_LIGHTS];
    let prop_glows = props.iter().filter_map(|prop| {
        warm_glow(prop.kind).map(|glow| {
            (
                Vec4::new(prop.position.x, glow.height, prop.position.z, glow.radius),
                glow.color * glow.strength,
            )
        })
    });
    let torch_glows = props
        .iter()
        .filter(|prop| prop.kind == PropKind::PalisadeGate)
        .flat_map(gate_torch_flames)
        .map(|flame| {
            (
                flame.extend(GATE_TORCH_GLOW_RADIUS),
                FIRE_GLOW * GATE_TORCH_GLOW_STRENGTH,
            )
        });
    for (index, (position, color)) in prop_glows
        .chain(torch_glows)
        .take(MAX_WARM_LIGHTS)
        .enumerate()
    {
        positions[index] = position;
        colors[index] = color.extend(1.0);
    }
    (positions, colors)
}

fn mist_front() -> f32 {
    REFUGE_PALISADE_GATE_Z + MIST_BEYOND_GATE
}

fn spawn_mist(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MistMaterial>>,
) {
    let props = simulation.0.props();
    if props.is_empty() || !is_outdoor(&simulation.0) {
        return;
    }
    let (warm_positions, warm_colors) = warm_lights(props);
    let (footprint_placements, footprint_sizes) = footprints(props);
    let half_extents = Vec3::new(
        REFUGE_PALISADE_HALF_WIDTH,
        MIST_HEIGHT * 0.5,
        (mist_front() - REFUGE_PALISADE_BACK) * 0.5,
    );
    let center = Vec3::new(
        0.0,
        MIST_FLOOR + half_extents.y,
        (mist_front() + REFUGE_PALISADE_BACK) * 0.5,
    );
    let settings = MistSettings {
        moonlit_color: MIST_MOONLIT_COLOR.extend(1.0),
        motion: Vec4::new(MIST_WIND.x, MIST_WIND.y, MIST_ELONGATION, MIST_STEPS),
        shape: Vec4::new(
            MIST_DENSITY,
            MIST_NOISE_SCALE,
            MIST_EDGE_FADE,
            MIST_CLEARANCE,
        ),
        center: center.extend(0.0),
        half_extents: half_extents.extend(0.0),
        warm_positions,
        warm_colors,
        footprint_placements,
        footprint_sizes,
    };
    commands.spawn((
        Name::new("RefugeMist"),
        SessionEntity,
        Mesh3d(meshes.add(Cuboid::from_size(half_extents * 2.0))),
        MeshMaterial3d(materials.add(MistMaterial { settings })),
        Transform::from_translation(center),
        NotShadowCaster,
    ));
}

fn match_depth_prepass_to_mist(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    cameras: Query<(Entity, Has<DepthPrepass>), With<FollowCamera>>,
) {
    let wants_depth = is_outdoor(&simulation.0);
    for (camera, has_depth) in &cameras {
        if wants_depth && !has_depth {
            commands.entity(camera).insert(DepthPrepass);
        } else if !wants_depth && has_depth {
            commands.entity(camera).remove::<DepthPrepass>();
        }
    }
}
