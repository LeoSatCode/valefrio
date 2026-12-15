use bevy::prelude::*;
use valefrio_sim::{Collider, Prop, PropKind};

use crate::occlusion_fade::{ModelOccluder, own_occluder_materials};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::torch_flicker::TorchFlame;

const FIRE_COLOR: Color = Color::srgb(1.0, 0.55, 0.22);
const LANTERN_COLOR: Color = Color::srgb(1.0, 0.68, 0.36);
const MOON_COLOR: Color = Color::srgb(0.55, 0.65, 0.95);
const MOON_ILLUMINANCE: f32 = 6.0;
const MOON_DIRECTION: Vec3 = Vec3::new(-0.4, -1.0, -0.6);

struct PropLight {
    offset: Vec3,
    intensity: f32,
    range: f32,
    color: Color,
    shadows: bool,
}

const BONFIRE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.0, 0.8, 0.0),
    intensity: 2_400_000.0,
    range: 16.0,
    color: FIRE_COLOR,
    shadows: true,
}];
const FORGE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.5, 0.9, 0.3),
    intensity: 300_000.0,
    range: 5.0,
    color: FIRE_COLOR,
    shadows: false,
}];
const APOTHECARY_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.6, 1.2, 0.2),
    intensity: 60_000.0,
    range: 3.5,
    color: LANTERN_COLOR,
    shadows: false,
}];
const SCRIBE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(-1.0, 1.15, -0.25),
    intensity: 80_000.0,
    range: 4.0,
    color: LANTERN_COLOR,
    shadows: false,
}];
const INFIRMARY_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.0, 2.0, 0.0),
    intensity: 90_000.0,
    range: 5.0,
    color: LANTERN_COLOR,
    shadows: false,
}];

pub struct RefugeArtPlugin;

impl Plugin for RefugeArtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_refuge).add_systems(
            Update,
            spawn_refuge
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        );
    }
}

fn model_path(kind: PropKind) -> &'static str {
    match kind {
        PropKind::Bonfire => "models/refuge/bonfire.glb",
        PropKind::Forge => "models/refuge/forge.glb",
        PropKind::ApothecaryTent => "models/refuge/apothecary_tent.glb",
        PropKind::ScribeDesk => "models/refuge/scribe_desk.glb",
        PropKind::Infirmary => "models/refuge/infirmary.glb",
        PropKind::PalisadeWall => "models/refuge/palisade_wall.glb",
        PropKind::DamagedPalisade => "models/refuge/palisade_damaged.glb",
        PropKind::PalisadeGate => "models/refuge/palisade_gate.glb",
        PropKind::Watchtower => "models/refuge/watchtower.glb",
        PropKind::Barricade => "models/refuge/barricade.glb",
    }
}

fn model_height(kind: PropKind) -> f32 {
    match kind {
        PropKind::Bonfire => 2.2,
        PropKind::Forge => 3.4,
        PropKind::ApothecaryTent => 3.0,
        PropKind::ScribeDesk => 2.7,
        PropKind::Infirmary => 3.3,
        PropKind::PalisadeWall => 2.7,
        PropKind::DamagedPalisade => 2.55,
        PropKind::PalisadeGate => 2.5,
        PropKind::Watchtower => 4.9,
        PropKind::Barricade => 1.6,
    }
}

fn lights(kind: PropKind) -> &'static [PropLight] {
    match kind {
        PropKind::Bonfire => BONFIRE_LIGHTS,
        PropKind::Forge => FORGE_LIGHTS,
        PropKind::ApothecaryTent => APOTHECARY_LIGHTS,
        PropKind::ScribeDesk => SCRIBE_LIGHTS,
        PropKind::Infirmary => INFIRMARY_LIGHTS,
        _ => &[],
    }
}

fn occluder_half_extents(prop: &Prop) -> Vec3 {
    let footprint = match prop.kind.collider() {
        Collider::Circle { radius } => Vec2::splat(radius),
        Collider::Box { half_extents } => Vec2::new(half_extents.x, half_extents.z),
    };
    let (sin, cos) = prop.yaw.sin_cos();
    Vec3::new(
        cos.abs() * footprint.x + sin.abs() * footprint.y,
        model_height(prop.kind) * 0.5,
        sin.abs() * footprint.x + cos.abs() * footprint.y,
    )
}

fn spawn_refuge(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
) {
    let props = simulation.0.props();
    if props.is_empty() {
        return;
    }
    for prop in props {
        let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(model_path(prop.kind)));
        commands
            .spawn((
                Name::new(format!("{:?}", prop.kind)),
                SessionEntity,
                WorldAssetRoot(scene),
                ModelOccluder::new(occluder_half_extents(prop)),
                Transform::from_xyz(prop.position.x, 0.0, prop.position.z)
                    .with_rotation(Quat::from_rotation_y(prop.yaw)),
                Visibility::default(),
            ))
            .observe(own_occluder_materials)
            .with_children(|model| {
                for light in lights(prop.kind) {
                    model.spawn((
                        Name::new("PropLight"),
                        TorchFlame {
                            base_intensity: light.intensity,
                            base_offset: light.offset,
                        },
                        PointLight {
                            color: light.color,
                            intensity: light.intensity,
                            range: light.range,
                            shadow_maps_enabled: light.shadows,
                            ..default()
                        },
                        Transform::from_translation(light.offset),
                    ));
                }
            });
    }
    commands.spawn((
        Name::new("Moonlight"),
        SessionEntity,
        DirectionalLight {
            color: MOON_COLOR,
            illuminance: MOON_ILLUMINANCE,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::default().looking_to(MOON_DIRECTION, Vec3::Y),
    ));
}
