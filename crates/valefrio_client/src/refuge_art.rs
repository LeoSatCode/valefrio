use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::{AreaKind, Collider, Prop, PropKind, Simulation};

use crate::ambience::InfirmaryCoughed;
use crate::occlusion_fade::{ModelOccluder, own_occluder_materials};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::torch_flicker::{FlickerPhase, TorchFlame};

const FIRE_COLOR: Color = Color::srgb(1.0, 0.52, 0.18);
const LANTERN_COLOR: Color = Color::srgb(1.0, 0.68, 0.34);
const TINCTURE_COLOR: Color = Color::srgb(0.5, 1.0, 0.35);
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

const BONFIRE_LIGHT_RADIUS: f32 = 0.50;

const BONFIRE_LIGHTS: &[PropLight] = &[
    PropLight {
        offset: Vec3::new(0.0, 0.60, 0.0),
        intensity: 780_000.0,
        range: 5.8,
        color: FIRE_COLOR,
        shadows: true,
    },
    PropLight {
        offset: Vec3::new(0.0, 0.85, 0.0),
        intensity: 280_000.0,
        range: 10.5,
        color: FIRE_COLOR,
        shadows: false,
    },
];
const FORGE_LIGHTS: &[PropLight] = &[
    PropLight {
        offset: Vec3::new(0.5, 0.9, 0.3),
        intensity: 150_000.0,
        range: 4.5,
        color: FIRE_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-0.64, 0.6, 0.4),
        intensity: 90_000.0,
        range: 2.8,
        color: FIRE_COLOR,
        shadows: false,
    },
];
const ANVIL_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(0.0, 1.35, 0.0),
    intensity: 35_000.0,
    range: 2.3,
    color: FIRE_COLOR,
    shadows: false,
}];
const APOTHECARY_LIGHTS: &[PropLight] = &[
    PropLight {
        offset: Vec3::new(0.75, 0.9, -1.02),
        intensity: 40_000.0,
        range: 2.6,
        color: LANTERN_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-1.12, 1.0, -1.36),
        intensity: 15_000.0,
        range: 1.6,
        color: LANTERN_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(0.97, 1.05, -1.2),
        intensity: 90_000.0,
        range: 4.5,
        color: TINCTURE_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-1.15, 0.95, 0.6),
        intensity: 35_000.0,
        range: 2.6,
        color: TINCTURE_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-1.15, 0.12, 0.6),
        intensity: 18_000.0,
        range: 1.6,
        color: FIRE_COLOR,
        shadows: false,
    },
];
const SCRIBE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(-1.0, 1.15, -0.25),
    intensity: 200_000.0,
    range: 6.0,
    color: LANTERN_COLOR,
    shadows: false,
}];
const STOREHOUSE_LIGHTS: &[PropLight] = &[PropLight {
    offset: Vec3::new(-1.96, 1.68, 1.55),
    intensity: 120_000.0,
    range: 5.0,
    color: LANTERN_COLOR,
    shadows: false,
}];
const INFIRMARY_INTERIOR_MIN: Vec2 = Vec2::new(-2.35, -1.65);
const INFIRMARY_INTERIOR_MAX: Vec2 = Vec2::new(1.95, 1.85);
const APOTHECARY_INTERIOR_MIN: Vec2 = Vec2::new(-2.15, -1.55);
const APOTHECARY_INTERIOR_MAX: Vec2 = Vec2::new(2.15, 1.6);
const APOTHECARY_ROOF_PARTS: &[&str] = &[
    "apothecary_roof",
    "apothecary_upper_frame",
    "apothecary_ropes",
    "apothecary_herbs_green",
    "apothecary_herbs_purple",
];
const INFIRMARY_ROOF_PARTS: &[&str] = &[
    "infirmary_roof",
    "infirmary_front_gable",
    "infirmary_crosses",
];
const PATIENT_MODEL_PATH: &str = "models/refuge/infirmary_patient.glb";
const PATIENT_OFFSET: Vec3 = Vec3::new(0.86, 0.85, 0.82);
const PATIENT_IDLE_CLIP: usize = 0;
const PATIENT_COUGH_CLIP: usize = 1;
const PATIENT_COUGH_BLEND: Duration = Duration::from_millis(220);
const PATIENT_IDLE_BLEND: Duration = Duration::from_millis(400);
const GATE_TORCH_MODEL_PATH: &str = "models/refuge/gate_torch.glb";
const GATE_TORCHES: [(Vec3, f32); 2] = [
    (Vec3::new(-1.40, 0.0, 0.55), 0.14),
    (Vec3::new(1.40, 0.0, 0.55), 0.0),
];
const GATE_TORCH_LIGHT_OFFSET: Vec3 = Vec3::new(0.0, 1.66, 0.0);
const GATE_TORCH_LIGHT_INTENSITY: f32 = 140_000.0;
const GATE_TORCH_LIGHT_RANGE: f32 = 5.0;

#[derive(Component)]
struct InfirmaryPatient {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    cough: AnimationNodeIndex,
    player_entity: Option<Entity>,
    coughing: bool,
}

const INFIRMARY_LIGHTS: &[PropLight] = &[
    PropLight {
        offset: Vec3::new(-1.63, 1.82, 1.10),
        intensity: 110_000.0,
        range: 5.0,
        color: LANTERN_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-0.55, 1.88, 0.52),
        intensity: 110_000.0,
        range: 5.0,
        color: LANTERN_COLOR,
        shadows: false,
    },
    PropLight {
        offset: Vec3::new(-1.76, 0.85, -1.08),
        intensity: 40_000.0,
        range: 2.5,
        color: FIRE_COLOR,
        shadows: false,
    },
];

pub fn is_outdoor(simulation: &Simulation) -> bool {
    simulation
        .layout()
        .areas()
        .iter()
        .any(|area| area.kind == AreaKind::Ground)
}

pub fn gate_torch_flames(gate: &Prop) -> impl Iterator<Item = Vec3> + '_ {
    let rotation = Quat::from_rotation_y(gate.yaw);
    GATE_TORCHES.iter().map(move |(offset, _)| {
        Vec3::new(gate.position.x, 0.0, gate.position.z)
            + rotation * (*offset + GATE_TORCH_LIGHT_OFFSET)
    })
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
            )
            .add_systems(Update, drive_patient_cough);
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
        PropKind::Anvil => "models/refuge/anvil.glb",
        PropKind::ApothecaryTent => "models/refuge/apothecary_tent.glb",
        PropKind::ScribeDesk => "models/refuge/scribe_desk.glb",
        PropKind::Infirmary => "models/refuge/infirmary.glb",
        PropKind::PalisadeWall => "models/refuge/palisade_wall.glb",
        PropKind::DamagedPalisade => "models/refuge/palisade_damaged.glb",
        PropKind::PalisadeGate => "models/refuge/palisade_gate.glb",
        PropKind::Watchtower => "models/refuge/watchtower.glb",
        PropKind::Barricade => "models/refuge/barricade.glb",
        PropKind::LogBench => "models/refuge/log_bench.glb",
        PropKind::WoodBench => "models/refuge/wood_bench.glb",
        PropKind::StoneSeat => "models/refuge/stone_seat.glb",
        PropKind::StumpSeat => "models/refuge/stump_seat.glb",
        PropKind::Storehouse => "models/refuge/storehouse.glb",
        PropKind::Well => "models/refuge/well.glb",
    }
}

fn model_height(kind: PropKind) -> f32 {
    match kind {
        PropKind::Bonfire => 2.2,
        PropKind::Forge => 3.4,
        PropKind::Anvil => 0.9,
        PropKind::ApothecaryTent => 3.12,
        PropKind::ScribeDesk => 2.7,
        PropKind::Infirmary => 3.3,
        PropKind::PalisadeWall => 2.7,
        PropKind::DamagedPalisade => 2.55,
        PropKind::PalisadeGate => 2.5,
        PropKind::Watchtower => 4.9,
        PropKind::Barricade => 1.6,
        PropKind::LogBench => 0.39,
        PropKind::WoodBench => 0.45,
        PropKind::StoneSeat => 0.46,
        PropKind::StumpSeat => 0.41,
        PropKind::Storehouse => 3.47,
        PropKind::Well => 2.84,
    }
}

fn lights(kind: PropKind) -> &'static [PropLight] {
    match kind {
        PropKind::Bonfire => BONFIRE_LIGHTS,
        PropKind::Forge => FORGE_LIGHTS,
        PropKind::Anvil => ANVIL_LIGHTS,
        PropKind::ApothecaryTent => APOTHECARY_LIGHTS,
        PropKind::ScribeDesk => SCRIBE_LIGHTS,
        PropKind::Infirmary => INFIRMARY_LIGHTS,
        PropKind::Storehouse => STOREHOUSE_LIGHTS,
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
    mut graphs: ResMut<Assets<AnimationGraph>>,
    simulation: Res<SimulationWorld>,
) {
    let props = simulation.0.props();
    if props.is_empty() {
        return;
    }
    for prop in props {
        let phase = FlickerPhase::at(Vec3::new(prop.position.x, 0.0, prop.position.z));
        let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(model_path(prop.kind)));
        let mut entity = commands.spawn((
            Name::new(format!("{:?}", prop.kind)),
            SessionEntity,
            WorldAssetRoot(scene),
            Transform::from_xyz(prop.position.x, 0.0, prop.position.z)
                .with_rotation(Quat::from_rotation_y(prop.yaw)),
            Visibility::default(),
            phase,
        ));
        match prop.kind {
            PropKind::Bonfire => {
                entity.observe(disable_bonfire_shadows);
            }
            PropKind::ApothecaryTent => {
                entity
                    .insert(ModelOccluder::roof_cutaway(
                        occluder_half_extents(prop),
                        APOTHECARY_INTERIOR_MIN,
                        APOTHECARY_INTERIOR_MAX,
                        APOTHECARY_ROOF_PARTS,
                    ))
                    .observe(own_occluder_materials);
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
                let idle_clip = asset_server.load(
                    GltfAssetLabel::Animation(PATIENT_IDLE_CLIP).from_asset(PATIENT_MODEL_PATH),
                );
                let cough_clip = asset_server.load(
                    GltfAssetLabel::Animation(PATIENT_COUGH_CLIP).from_asset(PATIENT_MODEL_PATH),
                );
                let mut graph = AnimationGraph::new();
                let idle = graph.add_clip(idle_clip, 1.0, graph.root);
                let cough = graph.add_clip(cough_clip, 1.0, graph.root);
                let patient_scene =
                    asset_server.load(GltfAssetLabel::Scene(0).from_asset(PATIENT_MODEL_PATH));
                let patient_graph = graphs.add(graph);
                entity.with_children(|infirmary| {
                    infirmary
                        .spawn((
                            Name::new("InfirmaryPatient"),
                            InfirmaryPatient {
                                graph: patient_graph,
                                idle,
                                cough,
                                player_entity: None,
                                coughing: false,
                            },
                            WorldAssetRoot(patient_scene),
                            Transform::from_translation(PATIENT_OFFSET)
                                .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                            Visibility::default(),
                        ))
                        .observe(start_patient_breathing);
                });
            }
            PropKind::PalisadeGate => {
                let torch_scene =
                    asset_server.load(GltfAssetLabel::Scene(0).from_asset(GATE_TORCH_MODEL_PATH));
                let flames = gate_torch_flames(prop);
                entity.with_children(|gate| {
                    for ((offset, tilt_z), flame) in GATE_TORCHES.into_iter().zip(flames) {
                        let torch_phase = FlickerPhase::at(flame);
                        gate.spawn((
                            Name::new("GateTorch"),
                            WorldAssetRoot(torch_scene.clone()),
                            Transform::from_translation(offset)
                                .with_rotation(Quat::from_rotation_z(tilt_z)),
                            Visibility::default(),
                            torch_phase,
                        ))
                        .with_children(|torch| {
                            torch.spawn((
                                Name::new("GateTorchLight"),
                                TorchFlame {
                                    base_intensity: GATE_TORCH_LIGHT_INTENSITY,
                                    base_offset: GATE_TORCH_LIGHT_OFFSET,
                                    phase: torch_phase,
                                },
                                PointLight {
                                    color: FIRE_COLOR,
                                    intensity: GATE_TORCH_LIGHT_INTENSITY,
                                    range: GATE_TORCH_LIGHT_RANGE,
                                    shadow_maps_enabled: false,
                                    ..default()
                                },
                                Transform::from_translation(GATE_TORCH_LIGHT_OFFSET),
                            ));
                        });
                    }
                });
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
                        phase,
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

fn start_patient_breathing(
    ready: On<WorldInstanceReady>,
    mut patients: Query<&mut InfirmaryPatient>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut commands: Commands,
) {
    let root = ready.event_target();
    let Ok(mut patient) = patients.get_mut(root) else {
        return;
    };
    for descendant in children.iter_descendants(root) {
        if let Ok(mut player) = players.get_mut(descendant) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, patient.idle, Duration::ZERO)
                .repeat();
            commands
                .entity(descendant)
                .insert((AnimationGraphHandle(patient.graph.clone()), transitions));
            patient.player_entity = Some(descendant);
        }
    }
}

fn drive_patient_cough(
    mut coughed: MessageReader<InfirmaryCoughed>,
    mut patients: Query<&mut InfirmaryPatient>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let triggered = coughed.read().next().is_some();
    for mut patient in &mut patients {
        let Some(player_entity) = patient.player_entity else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player_entity) else {
            continue;
        };
        if triggered {
            transitions.play(&mut player, patient.cough, PATIENT_COUGH_BLEND);
            patient.coughing = true;
            continue;
        }
        if patient.coughing
            && player
                .animation(patient.cough)
                .is_none_or(|active| active.is_finished())
        {
            transitions
                .play(&mut player, patient.idle, PATIENT_IDLE_BLEND)
                .repeat();
            patient.coughing = false;
        }
    }
}
