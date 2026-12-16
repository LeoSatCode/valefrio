use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::world_serialization::WorldInstanceReady;

use crate::fire::mesh_bounds;
use crate::streaks::StreakDice;

const BREW_SHADER: &str = "shaders/cauldron_brew.wesl";
const BREW_MATERIAL: &str = "apothecary_brew";
const BREW_DEEP: Vec3 = Vec3::new(0.02, 0.09, 0.01);
const BREW_BRIGHT: Vec3 = Vec3::new(0.35, 1.0, 0.18);
const BREW_STRENGTH: f32 = 1.6;
const BREW_CELLS_PER_METER: f32 = 14.0;
const BREW_SPEED: f32 = 1.0;
const BREW_SEED: f32 = 4.3;
const BREW_BRIGHTNESS: f32 = 1.0;

const BUBBLE_COUNT: u32 = 7;
const BUBBLE_REACH: f32 = 0.78;
const BUBBLE_SIZE: (f32, f32) = (0.022, 0.055);
const BUBBLE_LIFETIME_SECONDS: (f32, f32) = (0.7, 1.6);
const BUBBLE_REST_SECONDS: (f32, f32) = (0.1, 0.9);
const BUBBLE_POP_START: f32 = 0.86;
const BUBBLE_POP_WIDENING: f32 = 0.6;
const BUBBLE_DOME_HEIGHT: f32 = 0.75;
const BUBBLE_POPPED_HEIGHT: f32 = 0.08;
const BUBBLE_COLOR: Color = Color::srgb(0.48, 0.82, 0.3);
const BUBBLE_GLOW: LinearRgba = LinearRgba::rgb(1.05, 2.0, 0.6);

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
    surface_radius: f32,
    spot: Vec2,
    size: f32,
    age: f32,
    lifetime: f32,
    dice: StreakDice,
}

impl BrewBubble {
    fn new(surface_center: Vec3, surface_radius: f32, seed: u32) -> Self {
        let mut bubble = Self {
            surface_center,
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
        self.size = self.dice.between(BUBBLE_SIZE.0, BUBBLE_SIZE.1);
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
        if material_name.0 != BREW_MATERIAL {
            continue;
        }
        commands
            .entity(descendant)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((
                BrewDressed,
                MeshMaterial3d(materials.add(BrewMaterial {
                    deep: BREW_DEEP.extend(1.0),
                    bright: BREW_BRIGHT.extend(BREW_STRENGTH),
                    pattern: Vec4::new(
                        BREW_CELLS_PER_METER,
                        BREW_SPEED,
                        BREW_SEED,
                        BREW_BRIGHTNESS,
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
            base_color: BUBBLE_COLOR,
            emissive: BUBBLE_GLOW,
            perceptual_roughness: 0.35,
            ..default()
        });
        for index in 0..BUBBLE_COUNT {
            let bubble = BrewBubble::new(
                surface_center,
                surface_radius,
                0x9E37_79B9 ^ ((index + 1) * 2654),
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
