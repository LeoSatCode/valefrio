use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::world_serialization::WorldInstanceReady;

use crate::fire::mesh_bounds;
use crate::streaks::StreakDice;

const BREW_SHADER: &str = "shaders/cauldron_brew.wesl";
struct BrewLook {
    material: &'static str,
    deep: Vec3,
    bright: Vec3,
    strength: f32,
    cells_per_meter: f32,
    speed: f32,
    seed: f32,
    brightness: f32,
    bubbles: u32,
    bubble_size: (f32, f32),
    bubble_color: Color,
    bubble_glow: LinearRgba,
}

const BREW_LOOKS: [BrewLook; 2] = [
    BrewLook {
        material: "apothecary_brew",
        deep: Vec3::new(0.02, 0.09, 0.01),
        bright: Vec3::new(0.35, 1.0, 0.18),
        strength: 1.6,
        cells_per_meter: 14.0,
        speed: 1.0,
        seed: 4.3,
        brightness: 1.0,
        bubbles: 7,
        bubble_size: (0.022, 0.055),
        bubble_color: Color::srgb(0.48, 0.82, 0.3),
        bubble_glow: LinearRgba::rgb(1.05, 2.0, 0.6),
    },
    BrewLook {
        material: "bonfire_stew",
        deep: Vec3::new(0.36, 0.17, 0.05),
        bright: Vec3::new(1.0, 0.66, 0.3),
        strength: 0.75,
        cells_per_meter: 20.0,
        speed: 0.75,
        seed: 9.1,
        brightness: 0.85,
        bubbles: 5,
        bubble_size: (0.014, 0.034),
        bubble_color: Color::srgb(0.96, 0.7, 0.42),
        bubble_glow: LinearRgba::rgb(0.7, 0.34, 0.1),
    },
];

const BUBBLE_SEED: u32 = 0x9E37_79B9;
const BUBBLE_REACH: f32 = 0.78;
const BUBBLE_LIFETIME_SECONDS: (f32, f32) = (0.7, 1.6);
const BUBBLE_REST_SECONDS: (f32, f32) = (0.1, 0.9);
const BUBBLE_POP_START: f32 = 0.86;
const BUBBLE_POP_WIDENING: f32 = 0.6;
const BUBBLE_DOME_HEIGHT: f32 = 0.75;
const BUBBLE_POPPED_HEIGHT: f32 = 0.08;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct BrewMaterial {
    #[uniform(0)]
    deep: Vec4,
    #[uniform(1)]
    bright: Vec4,
    #[uniform(2)]
    pattern: Vec4,
}

impl Material for BrewMaterial {
    fn fragment_shader() -> ShaderRef {
        BREW_SHADER.into()
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct BrewDressed;

#[derive(Component)]
struct BrewBubble {
    surface_center: Vec3,
    size_range: (f32, f32),
    surface_radius: f32,
    spot: Vec2,
    size: f32,
    age: f32,
    lifetime: f32,
    dice: StreakDice,
}

impl BrewBubble {
    fn new(surface_center: Vec3, surface_radius: f32, size_range: (f32, f32), seed: u32) -> Self {
        let mut bubble = Self {
            surface_center,
            size_range,
            surface_radius,
            spot: Vec2::ZERO,
            size: 0.0,
            age: 0.0,
            lifetime: 1.0,
            dice: StreakDice(seed),
        };
        bubble.rise_again();
        bubble
    }

    fn rise_again(&mut self) {
        let angle = self.dice.between(0.0, std::f32::consts::TAU);
        let reach = self.dice.unit().sqrt() * self.surface_radius * BUBBLE_REACH;
        self.spot = Vec2::from_angle(angle) * reach;
        self.size = self.dice.between(self.size_range.0, self.size_range.1);
        self.lifetime = self
            .dice
            .between(BUBBLE_LIFETIME_SECONDS.0, BUBBLE_LIFETIME_SECONDS.1);
        self.age = -self
            .dice
            .between(BUBBLE_REST_SECONDS.0, BUBBLE_REST_SECONDS.1);
    }

    fn scale(&self) -> Vec3 {
        if self.age <= 0.0 {
            return Vec3::ZERO;
        }
        let progress = self.age / self.lifetime;
        if progress < BUBBLE_POP_START {
            let grown = (progress / BUBBLE_POP_START).powf(0.6) * self.size;
            return Vec3::new(grown, grown * BUBBLE_DOME_HEIGHT, grown);
        }
        let burst = (progress - BUBBLE_POP_START) / (1.0 - BUBBLE_POP_START);
        let width = self.size * (1.0 + burst * BUBBLE_POP_WIDENING);
        let height =
            self.size * BUBBLE_DOME_HEIGHT * (1.0 - burst) + BUBBLE_POPPED_HEIGHT * self.size;
        Vec3::new(width, height, width)
    }

    fn translation(&self) -> Vec3 {
        self.surface_center + Vec3::new(self.spot.x, 0.0, self.spot.y)
    }
}

pub struct CauldronBrewPlugin;

impl Plugin for CauldronBrewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<BrewMaterial>::default())
            .add_systems(Update, bubble_the_brew)
            .add_observer(dress_brew);
    }
}

fn dress_brew(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    named: Query<(&GltfMaterialName, &Mesh3d), Without<BrewDressed>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<BrewMaterial>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
) {
    for descendant in children.iter_descendants(ready.event_target()) {
        let Ok((material_name, mesh)) = named.get(descendant) else {
            continue;
        };
        let Some(look) = BREW_LOOKS
            .iter()
            .find(|look| look.material == material_name.0)
        else {
            continue;
        };
        commands
            .entity(descendant)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((
                BrewDressed,
                MeshMaterial3d(materials.add(BrewMaterial {
                    deep: look.deep.extend(1.0),
                    bright: look.bright.extend(look.strength),
                    pattern: Vec4::new(
                        look.cells_per_meter,
                        look.speed,
                        look.seed,
                        look.brightness,
                    ),
                })),
            ));
        let Some((low, high)) = meshes.get(&mesh.0).and_then(mesh_bounds) else {
            continue;
        };
        let surface_center = Vec3::new((low.x + high.x) * 0.5, high.y, (low.z + high.z) * 0.5);
        let surface_radius = (high.x - low.x).min(high.z - low.z) * 0.5;
        let bubble_mesh = meshes.add(Sphere::new(1.0).mesh().uv(10, 6));
        let bubble_material = standard_materials.add(StandardMaterial {
            base_color: look.bubble_color,
            emissive: look.bubble_glow,
            perceptual_roughness: 0.35,
            ..default()
        });
        for index in 0..look.bubbles {
            let bubble = BrewBubble::new(
                surface_center,
                surface_radius,
                look.bubble_size,
                BUBBLE_SEED ^ ((index + 1) * 2654),
            );
            commands.entity(descendant).with_child((
                Name::new("BrewBubble"),
                Mesh3d(bubble_mesh.clone()),
                MeshMaterial3d(bubble_material.clone()),
                Transform::from_translation(bubble.translation()).with_scale(bubble.scale()),
                NotShadowCaster,
                bubble,
            ));
        }
    }
}

fn bubble_the_brew(time: Res<Time>, mut bubbles: Query<(&mut BrewBubble, &mut Transform)>) {
    let elapsed = time.delta_secs();
    for (mut bubble, mut transform) in &mut bubbles {
        bubble.age += elapsed;
        if bubble.age >= bubble.lifetime {
            bubble.rise_again();
        }
        transform.translation = bubble.translation();
        transform.scale = bubble.scale();
    }
}
