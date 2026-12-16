use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::system::SystemParam;
use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::world_serialization::WorldInstanceReady;
use valefrio_sim::PropKind;

use crate::follow_camera::FollowCamera;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::streaks::{Streak, StreakDice, StreakMaterial, empty_streak_mesh, write_streaks};
use crate::torch_flicker::FlameFlicker;

const FIRE_SHADER: &str = "shaders/fire.wesl";
const EMBERS_SHADER: &str = "shaders/embers.wesl";
const BONFIRE_FLAME_MATERIALS: [&str; 2] = ["bonfire_flame_outer", "bonfire_flame_inner"];
const BONFIRE_FLAME_SOURCE: &str = "bonfire_flame_outer";
const HEARTH_MOUTH_MATERIAL: &str = "forge_soot";
const TORCH_FLAME_MATERIAL: &str = "torch_flame";
const FIRE_COLOR_LEVELS: f32 = 5.0;
const EMBER_CRAWL_SPEED: f32 = 1.0;
const RISING_EMBER_RATE: f32 = 7.0;
const RISING_EMBER_SPREAD: f32 = 0.35;
const RISING_EMBER_HEIGHT_MIN: f32 = 0.35;
const RISING_EMBER_HEIGHT_MAX: f32 = 0.65;
const RISING_EMBER_LIFT_MIN: f32 = 0.7;
const RISING_EMBER_LIFT_MAX: f32 = 1.4;
const RISING_EMBER_DRIFT: f32 = 0.15;
const RISING_EMBER_LIFETIME_MIN: f32 = 1.2;
const RISING_EMBER_LIFETIME_MAX: f32 = 2.6;
const RISING_EMBER_BUOYANCY: f32 = 0.5;
const RISING_EMBER_DRAG: f32 = 0.6;
const RISING_EMBER_SWIRL: f32 = 0.7;
const RISING_EMBER_WIDTH: f32 = 0.018;
const RISING_EMBER_STREAK_SECONDS: f32 = 0.04;
const RISING_EMBER_STREAK_MIN: f32 = 0.02;
const RISING_EMBER_STREAK_MAX: f32 = 0.07;
const RISING_EMBER_GLOW: f32 = 6.0;
const RISING_EMBER_HOT_SHARE: f32 = 0.2;
const RISING_EMBER_SEED: u32 = 0x85EB_CA6B;

struct FlameSheetSpec {
    offset: Vec3,
    width: f32,
    height: f32,
    speed: f32,
    glow: f32,
    redness: f32,
}

const BONFIRE_SHEETS: [FlameSheetSpec; 4] = [
    FlameSheetSpec {
        offset: Vec3::new(0.0, -0.04, 0.0),
        width: 0.8,
        height: 1.0,
        speed: 1.0,
        glow: 3.2,
        redness: 0.0,
    },
    FlameSheetSpec {
        offset: Vec3::new(-0.14, -0.04, 0.05),
        width: 0.55,
        height: 0.78,
        speed: 1.15,
        glow: 2.8,
        redness: 0.2,
    },
    FlameSheetSpec {
        offset: Vec3::new(0.15, -0.04, -0.06),
        width: 0.5,
        height: 0.7,
        speed: 1.3,
        glow: 2.8,
        redness: 0.25,
    },
    FlameSheetSpec {
        offset: Vec3::new(0.0, -0.06, 0.08),
        width: 0.38,
        height: 0.5,
        speed: 1.45,
        glow: 3.8,
        redness: -0.3,
    },
];

const HEARTH_SHEETS: [FlameSheetSpec; 2] = [
    FlameSheetSpec {
        offset: Vec3::new(-0.05, 0.06, 0.03),
        width: 0.3,
        height: 0.26,
        speed: 1.2,
        glow: 2.6,
        redness: 0.45,
    },
    FlameSheetSpec {
        offset: Vec3::new(0.06, 0.06, 0.035),
        width: 0.24,
        height: 0.2,
        speed: 1.45,
        glow: 2.4,
        redness: 0.55,
    },
];

const TORCH_SHEETS: [FlameSheetSpec; 2] = [
    FlameSheetSpec {
        offset: Vec3::new(0.0, -0.02, 0.0),
        width: 0.28,
        height: 0.44,
        speed: 1.25,
        glow: 3.1,
        redness: 0.1,
    },
    FlameSheetSpec {
        offset: Vec3::new(0.0, -0.03, 0.02),
        width: 0.18,
        height: 0.28,
        speed: 1.5,
        glow: 3.6,
        redness: -0.2,
    },
];

struct EmberLook {
    material: &'static str,
    base: Vec3,
    glow: Vec3,
    strength: f32,
    scale: f32,
}

const EMBER_LOOKS: [EmberLook; 5] = [
    EmberLook {
        material: "bonfire_embers",
        base: Vec3::new(0.08, 0.02, 0.01),
        glow: Vec3::new(0.95, 0.28, 0.04),
        strength: 4.5,
        scale: 9.0,
    },
    EmberLook {
        material: "forge_embers",
        base: Vec3::new(0.08, 0.02, 0.01),
        glow: Vec3::new(1.0, 0.32, 0.05),
        strength: 4.0,
        scale: 14.0,
    },
    EmberLook {
        material: "forge_molten",
        base: Vec3::new(0.1, 0.03, 0.01),
        glow: Vec3::new(1.0, 0.32, 0.05),
        strength: 3.4,
        scale: 7.0,
    },
    EmberLook {
        material: HEARTH_MOUTH_MATERIAL,
        base: Vec3::new(0.025, 0.02, 0.018),
        glow: Vec3::new(1.0, 0.32, 0.05),
        strength: 0.9,
        scale: 3.0,
    },
    EmberLook {
        material: "torch_embers",
        base: Vec3::new(0.08, 0.02, 0.01),
        glow: Vec3::new(0.98, 0.30, 0.04),
        strength: 4.2,
        scale: 16.0,
    },
];

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct FireMaterial {
    #[uniform(0)]
    flame: Vec4,
    #[uniform(1)]
    palette: Vec4,
}

impl Material for FireMaterial {
    fn fragment_shader() -> ShaderRef {
        FIRE_SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct EmberMaterial {
    #[uniform(0)]
    base: Vec4,
    #[uniform(1)]
    glow: Vec4,
    #[uniform(2)]
    pattern: Vec4,
}

impl Material for EmberMaterial {
    fn fragment_shader() -> ShaderRef {
        EMBERS_SHADER.into()
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct FlameSheet;

struct RisingEmber {
    position: Vec3,
    velocity: Vec3,
    age: f32,
    lifetime: f32,
    phase: f32,
}

impl RisingEmber {
    fn advance(&mut self, delta: f32) {
        self.age += delta;
        let swirl = Vec3::new(
            (self.age * 3.1 + self.phase).sin(),
            0.0,
            (self.age * 2.7 + self.phase * 1.7).cos(),
        );
        self.velocity += (Vec3::Y * RISING_EMBER_BUOYANCY + swirl * RISING_EMBER_SWIRL) * delta;
        self.velocity *= (1.0 - RISING_EMBER_DRAG * delta).max(0.0);
        self.position += self.velocity * delta;
    }

    fn streak(&self) -> Streak {
        let length = (self.velocity.length() * RISING_EMBER_STREAK_SECONDS)
            .clamp(RISING_EMBER_STREAK_MIN, RISING_EMBER_STREAK_MAX);
        let direction = self.velocity.try_normalize().unwrap_or(Vec3::Y);
        Streak {
            tail: self.position - direction * length,
            head: self.position,
            heat: (1.0 - self.age / self.lifetime).clamp(0.0, 1.0),
        }
    }
}

#[derive(Component)]
struct RisingEmbers {
    source: Vec3,
    embers: Vec<RisingEmber>,
    dice: StreakDice,
    pending: f32,
    mesh: Handle<Mesh>,
}

pub struct FirePlugin;

impl Plugin for FirePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<FireMaterial>::default(),
            MaterialPlugin::<EmberMaterial>::default(),
        ))
        .add_systems(Startup, spawn_rising_embers)
        .add_systems(
            Update,
            spawn_rising_embers
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        )
        .add_systems(Update, (follow_flame_flicker, advance_rising_embers))
        .add_systems(
            PostUpdate,
            (turn_flame_sheets_to_camera, rebuild_rising_ember_mesh)
                .after(TransformSystems::Propagate),
        )
        .add_observer(dress_fire_meshes);
    }
}

fn mesh_bounds(mesh: &Mesh) -> Option<(Vec3, Vec3)> {
    if let Some(bounds) = mesh.final_aabb {
        return Some((bounds.min.into(), bounds.max.into()));
    }
    let Ok(VertexAttributeValues::Float32x3(positions)) =
        mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    positions
        .iter()
        .map(|position| Vec3::from_array(*position))
        .fold(None, |bounds, point| {
            Some(match bounds {
                None => (point, point),
                Some((low, high)) => (low.min(point), high.max(point)),
            })
        })
}

#[derive(SystemParam)]
struct FireAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    fire_materials: ResMut<'w, Assets<FireMaterial>>,
    ember_materials: ResMut<'w, Assets<EmberMaterial>>,
}

fn dress_fire_meshes(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    named: Query<(&GltfMaterialName, &Mesh3d, &ChildOf)>,
    mut quad: Local<Option<Handle<Mesh>>>,
    mut assets: FireAssets,
) {
    let quad = quad
        .get_or_insert_with(|| assets.meshes.add(Rectangle::new(1.0, 1.0)))
        .clone();
    for (seed, descendant) in children.iter_descendants(ready.event_target()).enumerate() {
        let Ok((material_name, mesh, child_of)) = named.get(descendant) else {
            continue;
        };
        let name = material_name.0.as_str();
        if let Some(look) = EMBER_LOOKS.iter().find(|look| look.material == name) {
            commands
                .entity(descendant)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert(MeshMaterial3d(assets.ember_materials.add(EmberMaterial {
                    base: look.base.extend(1.0),
                    glow: look.glow.extend(look.strength),
                    pattern: Vec4::new(look.scale, EMBER_CRAWL_SPEED, seed as f32 * 3.7, 1.0),
                })));
        }
        if BONFIRE_FLAME_MATERIALS.contains(&name) || name == TORCH_FLAME_MATERIAL {
            commands.entity(descendant).insert(Visibility::Hidden);
        }
        let sheets: &[FlameSheetSpec] = match name {
            BONFIRE_FLAME_SOURCE => &BONFIRE_SHEETS,
            HEARTH_MOUTH_MATERIAL => &HEARTH_SHEETS,
            TORCH_FLAME_MATERIAL => &TORCH_SHEETS,
            _ => continue,
        };
        let Some((low, high)) = assets.meshes.get(&mesh.0).and_then(mesh_bounds) else {
            continue;
        };
        let anchor = Vec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
        for (index, sheet) in sheets.iter().enumerate() {
            let seed = (seed * 7 + index) as f32 * 1.618;
            commands.entity(child_of.parent()).with_child((
                Name::new("FlameSheet"),
                FlameSheet,
                Mesh3d(quad.clone()),
                MeshMaterial3d(assets.fire_materials.add(FireMaterial {
                    flame: Vec4::new(seed, sheet.speed, sheet.glow, 1.0),
                    palette: Vec4::new(sheet.redness, FIRE_COLOR_LEVELS, 0.0, 0.0),
                })),
                Transform::from_translation(anchor + sheet.offset + Vec3::Y * sheet.height * 0.5)
                    .with_scale(Vec3::new(sheet.width, sheet.height, 1.0)),
                NotShadowCaster,
            ));
        }
    }
}

fn follow_flame_flicker(
    flicker: Res<FlameFlicker>,
    sheets: Query<&MeshMaterial3d<FireMaterial>>,
    embers: Query<&MeshMaterial3d<EmberMaterial>>,
    mut fire_materials: ResMut<Assets<FireMaterial>>,
    mut ember_materials: ResMut<Assets<EmberMaterial>>,
) {
    for sheet in &sheets {
        if let Some(mut material) = fire_materials.get_mut(&sheet.0) {
            material.flame.w = flicker.0;
        }
    }
    for ember in &embers {
        if let Some(mut material) = ember_materials.get_mut(&ember.0) {
            material.pattern.w = flicker.0;
        }
    }
}

fn turn_flame_sheets_to_camera(
    cameras: Query<&GlobalTransform, With<FollowCamera>>,
    parents: Query<&GlobalTransform, Without<FlameSheet>>,
    mut sheets: Query<(&mut Transform, &GlobalTransform, &ChildOf), With<FlameSheet>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    for (mut transform, global, child_of) in &mut sheets {
        let Ok(parent) = parents.get(child_of.parent()) else {
            continue;
        };
        let toward_camera = camera.translation() - global.translation();
        let facing = Quat::from_rotation_y(toward_camera.x.atan2(toward_camera.z));
        let (_, parent_rotation, _) = parent.to_scale_rotation_translation();
        transform.rotation = parent_rotation.inverse() * facing;
    }
}

fn spawn_rising_embers(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StreakMaterial>>,
) {
    let Some(bonfire) = simulation
        .0
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Bonfire)
    else {
        return;
    };
    let mesh = meshes.add(empty_streak_mesh());
    commands.spawn((
        Name::new("RisingEmbers"),
        SessionEntity,
        RisingEmbers {
            source: Vec3::new(bonfire.position.x, 0.0, bonfire.position.z),
            embers: Vec::new(),
            dice: StreakDice(RISING_EMBER_SEED),
            pending: 0.0,
            mesh: mesh.clone(),
        },
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(StreakMaterial::glowing(
            RISING_EMBER_GLOW,
            RISING_EMBER_HOT_SHARE,
        ))),
        Transform::IDENTITY,
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn advance_rising_embers(time: Res<Time>, mut clouds: Query<&mut RisingEmbers>) {
    let delta = time.delta_secs();
    for mut cloud in &mut clouds {
        let cloud = &mut *cloud;
        cloud.pending += RISING_EMBER_RATE * delta;
        while cloud.pending >= 1.0 {
            cloud.pending -= 1.0;
            let dice = &mut cloud.dice;
            let angle = dice.unit() * std::f32::consts::TAU;
            let reach = dice.unit().sqrt() * RISING_EMBER_SPREAD;
            let position = cloud.source
                + Vec3::new(
                    angle.cos() * reach,
                    dice.between(RISING_EMBER_HEIGHT_MIN, RISING_EMBER_HEIGHT_MAX),
                    angle.sin() * reach,
                );
            let velocity = Vec3::new(
                dice.between(-RISING_EMBER_DRIFT, RISING_EMBER_DRIFT),
                dice.between(RISING_EMBER_LIFT_MIN, RISING_EMBER_LIFT_MAX),
                dice.between(-RISING_EMBER_DRIFT, RISING_EMBER_DRIFT),
            );
            let lifetime = dice.between(RISING_EMBER_LIFETIME_MIN, RISING_EMBER_LIFETIME_MAX);
            let phase = dice.unit() * std::f32::consts::TAU;
            cloud.embers.push(RisingEmber {
                position,
                velocity,
                age: 0.0,
                lifetime,
                phase,
            });
        }
        for ember in &mut cloud.embers {
            ember.advance(delta);
        }
        cloud.embers.retain(|ember| ember.age < ember.lifetime);
    }
}

fn rebuild_rising_ember_mesh(
    cameras: Query<&GlobalTransform, With<FollowCamera>>,
    mut clouds: Query<(&RisingEmbers, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    for (cloud, mut visibility) in &mut clouds {
        if cloud.embers.is_empty() {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let Some(mut mesh) = meshes.get_mut(&cloud.mesh) else {
            continue;
        };
        let streaks: Vec<Streak> = cloud.embers.iter().map(RisingEmber::streak).collect();
        write_streaks(&mut mesh, camera, &streaks, RISING_EMBER_WIDTH);
    }
}
