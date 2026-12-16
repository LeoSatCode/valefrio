use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

const STREAK_SHADER: &str = "shaders/streaks.wesl";

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StreakMaterial {
    #[uniform(0)]
    glow: Vec4,
}

impl StreakMaterial {
    pub fn glowing(glow: f32, hot_share: f32) -> Self {
        Self {
            glow: Vec4::new(glow, hot_share, 0.0, 0.0),
        }
    }
}

impl Material for StreakMaterial {
    fn fragment_shader() -> ShaderRef {
        STREAK_SHADER.into()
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

pub struct StreaksPlugin;

impl Plugin for StreaksPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<StreakMaterial>::default());
    }
}

pub struct Streak {
    pub tail: Vec3,
    pub head: Vec3,
    pub heat: f32,
}

pub struct StreakDice(pub u32);

impl StreakDice {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

pub fn empty_streak_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0, 0.0]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

pub fn write_streaks(mesh: &mut Mesh, camera: &GlobalTransform, streaks: &[Streak], width: f32) {
    let camera_position = camera.translation();
    let camera_right = camera.right().as_vec3();
    let mut positions = Vec::with_capacity(streaks.len() * 4);
    let mut shapes = Vec::with_capacity(streaks.len() * 4);
    let mut heats = Vec::with_capacity(streaks.len() * 4);
    let mut indices = Vec::with_capacity(streaks.len() * 12);
    for streak in streaks {
        let along = streak.head - streak.tail;
        let toward_camera = camera_position - (streak.tail + streak.head) * 0.5;
        let side = along
            .cross(toward_camera)
            .try_normalize()
            .unwrap_or(camera_right)
            * (width * 0.5);
        let first = positions.len() as u32;
        positions.extend([
            (streak.tail - side).to_array(),
            (streak.tail + side).to_array(),
            (streak.head + side).to_array(),
            (streak.head - side).to_array(),
        ]);
        shapes.extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        heats.extend([[streak.heat, 0.0]; 4]);
        indices.extend([
            first,
            first + 1,
            first + 2,
            first,
            first + 2,
            first + 3,
            first,
            first + 2,
            first + 1,
            first,
            first + 3,
            first + 2,
        ]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, shapes);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, heats);
    mesh.insert_indices(Indices::U32(indices));
}
