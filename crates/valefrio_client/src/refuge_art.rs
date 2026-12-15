use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{AreaKind, Collider, Prop, PropKind, Simulation};

use crate::occlusion_fade::{ModelOccluder, own_occluder_materials};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::torch_flicker::TorchFlame;

const FIRE_COLOR: Color = Color::srgb(1.0, 0.52, 0.18);
const LANTERN_COLOR: Color = Color::srgb(1.0, 0.68, 0.34);
const MOON_COLOR: Color = Color::srgb(0.58, 0.70, 1.0);
const MOON_ILLUMINANCE: f32 = 650.0;
const MOON_DIRECTION: Vec3 = Vec3::new(0.45, -0.85, 0.45);
const DUNGEON_AMBIENT_COLOR: Color = Color::srgb(0.35, 0.4, 0.5);
const DUNGEON_AMBIENT_BRIGHTNESS: f32 = 3.0;
const OUTDOOR_AMBIENT_COLOR: Color = Color::srgb(0.45, 0.55, 0.82);
const OUTDOOR_AMBIENT_BRIGHTNESS: f32 = 160.0;

struct PropLight {
    offset: Vec3,
    intensity: f32,
    range: f32,
    color: Color,
    shadows: bool,
}

const BONFIRE_LIGHT_RADIUS: f32 = 0.35;

const BONFIRE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.0, 0.7, 0.0),
    intensity: 1_800_000.0,
    range: 16.0,
    color: FIRE_COLOR,
    shadows: true,
}];
const FORGE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.5, 0.9, 0.3),
    intensity: 550_000.0,
    range: 7.0,
    color: FIRE_COLOR,
    shadows: false,
}];
const APOTHECARY_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.6, 1.2, 0.2),
    intensity: 160_000.0,
    range: 5.5,
    color: LANTERN_COLOR,
    shadows: false,
}];
const SCRIBE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(-1.0, 1.15, -0.25),
    intensity: 200_000.0,
    range: 6.0,
    color: LANTERN_COLOR,
    shadows: false,
}];
const INFIRMARY_INTERIOR_MIN: Vec2 = Vec2::new(-2.35, -1.65);
const INFIRMARY_INTERIOR_MAX: Vec2 = Vec2::new(1.95, 1.85);
const INFIRMARY_ROOF_PARTS: &[&str] = &[
    "infirmary_roof",
    "infirmary_front_gable",
    "infirmary_crosses",
];

const INFIRMARY_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.0, 2.0, 0.0),
    intensity: 180_000.0,
    range: 6.5,
    color: LANTERN_COLOR,
    shadows: false,
}];

pub fn is_outdoor(simulation: &Simulation) -> bool {
    simulation
        .layout()
        .areas()
        .iter()
        .any(|area| area.kind == AreaKind::Ground)
}

pub struct RefugeArtPlugin;

impl Plugin for RefugeArtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_refuge, apply_ambient_light))
            .add_systems(
                Update,
                (spawn_refuge, apply_ambient_light)
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            );
    }
}

fn apply_ambient_light(simulation: Res<SimulationWorld>, mut ambient: ResMut<GlobalAmbientLight>) {
    if is_outdoor(&simulation.0) {
        ambient.color = OUTDOOR_AMBIENT_COLOR;
        ambient.brightness = OUTDOOR_AMBIENT_BRIGHTNESS;
    } else {
        ambient.color = DUNGEON_AMBIENT_COLOR;
        ambient.brightness = DUNGEON_AMBIENT_BRIGHTNESS;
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

fn disable_bonfire_shadows(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    mut commands: Commands,
) {
    for descendant in children.iter_descendants(ready.event_target()) {
        if meshes.contains(descendant) {
            commands.entity(descendant).insert(NotShadowCaster);
        }
    }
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
        let mut entity = commands.spawn((
            Name::new(format!("{:?}", prop.kind)),
            SessionEntity,
            WorldAssetRoot(scene),
            Transform::from_xyz(prop.position.x, 0.0, prop.position.z)
                .with_rotation(Quat::from_rotation_y(prop.yaw)),
            Visibility::default(),
        ));
        match prop.kind {
            PropKind::Bonfire => {
                entity.observe(disable_bonfire_shadows);
            }
            PropKind::Infirmary => {
                entity
                    .insert(ModelOccluder::roof_cutaway(
                        occluder_half_extents(prop),
                        INFIRMARY_INTERIOR_MIN,
                        INFIRMARY_INTERIOR_MAX,
                        INFIRMARY_ROOF_PARTS,
                    ))
                    .observe(own_occluder_materials);
            }
            _ => {}
        }
        entity.with_children(|model| {
            for light in lights(prop.kind) {
                let radius = if prop.kind == PropKind::Bonfire {
                    BONFIRE_LIGHT_RADIUS
                } else {
                    0.0
                };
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
                        radius,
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
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default().looking_to(MOON_DIRECTION, Vec3::Y),
    ));
}
