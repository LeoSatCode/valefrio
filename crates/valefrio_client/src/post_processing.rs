use bevy::camera::Hdr;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::ImageSampler;
use bevy::picking::Pickable;
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;

use crate::follow_camera::FollowCamera;
use crate::refuge_art::is_outdoor;
use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;

const SCREEN_HEIGHT: u32 = 540;
const DEFAULT_ASPECT_RATIO: f32 = 16.0 / 9.0;
const COLOR_LEVELS: f32 = 32.0;
const DITHER_STRENGTH: f32 = 0.6;
const DUNGEON_GRADING: Vec4 = Vec4::new(0.6, 0.3, 0.6, 0.6);
const OUTDOOR_GRADING: Vec4 = Vec4::new(0.22, 0.2, 0.35, 0.45);
const BLOOM_INTENSITY: f32 = 0.08;
const BLOOM_THRESHOLD: f32 = 0.6;
const BLOOM_THRESHOLD_SOFTNESS: f32 = 0.3;
const SCREEN_SHADER: &str = "shaders/post_processing.wesl";

pub struct PostProcessingPlugin;

impl Plugin for PostProcessingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<RetroScreenMaterial>::default())
            .add_systems(PreStartup, create_retro_screen)
            .add_systems(Startup, spawn_presenter)
            .add_systems(
                Update,
                apply_screen_grading
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(Update, fit_screen_to_window)
            .add_observer(render_follow_camera_to_screen);
    }
}

#[derive(Resource)]
pub struct RetroScreen {
    image: Handle<Image>,
    material: Option<Handle<RetroScreenMaterial>>,
    size: UVec2,
}

impl RetroScreen {
    pub fn window_point_to_screen(&self, point: Vec2, window_size: Vec2) -> Vec2 {
        point * self.size.as_vec2() / window_size.max(Vec2::ONE)
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct RetroScreenMaterial {
    #[uniform(0)]
    resolution_and_palette: Vec4,
    #[uniform(1)]
    grading: Vec4,
    #[texture(2)]
    #[sampler(3)]
    screen: Handle<Image>,
}

impl RetroScreenMaterial {
    fn new(screen: Handle<Image>, size: UVec2, outdoor: bool) -> Self {
        Self {
            resolution_and_palette: Self::resolution_and_palette(size),
            grading: Self::grading(outdoor),
            screen,
        }
    }

    fn resolution_and_palette(size: UVec2) -> Vec4 {
        Vec4::new(size.x as f32, size.y as f32, COLOR_LEVELS, DITHER_STRENGTH)
    }

    fn grading(outdoor: bool) -> Vec4 {
        if outdoor {
            OUTDOOR_GRADING
        } else {
            DUNGEON_GRADING
        }
    }
}

impl UiMaterial for RetroScreenMaterial {
    fn fragment_shader() -> ShaderRef {
        SCREEN_SHADER.into()
    }
}

fn screen_size_for(aspect_ratio: f32) -> UVec2 {
    let width = (SCREEN_HEIGHT as f32 * aspect_ratio).round().max(1.0) as u32;
    UVec2::new(width, SCREEN_HEIGHT)
}

fn create_retro_screen(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = screen_size_for(DEFAULT_ASPECT_RATIO);
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    commands.insert_resource(RetroScreen {
        image: images.add(image),
        material: None,
        size,
    });
}

fn spawn_presenter(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    mut screen: ResMut<RetroScreen>,
    mut materials: ResMut<Assets<RetroScreenMaterial>>,
) {
    let material = materials.add(RetroScreenMaterial::new(
        screen.image.clone(),
        screen.size,
        is_outdoor(&simulation.0),
    ));
    screen.material = Some(material.clone());
    commands.spawn((Name::new("PresenterCamera"), Camera2d, IsDefaultUiCamera));
    commands.spawn((
        Name::new("RetroScreen"),
        Node {
            width: percent(100),
            height: percent(100),
            position_type: PositionType::Absolute,
            ..default()
        },
        MaterialNode(material),
        GlobalZIndex(i32::MIN),
        Pickable::IGNORE,
    ));
}

fn apply_screen_grading(
    simulation: Res<SimulationWorld>,
    screen: Res<RetroScreen>,
    mut materials: ResMut<Assets<RetroScreenMaterial>>,
) {
    if let Some(handle) = &screen.material
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.grading = RetroScreenMaterial::grading(is_outdoor(&simulation.0));
    }
}

fn render_follow_camera_to_screen(
    added: On<Add<FollowCamera>>,
    screen: Res<RetroScreen>,
    mut cameras: Query<&mut Camera>,
    mut commands: Commands,
) {
    if let Ok(mut camera) = cameras.get_mut(added.entity) {
        camera.order = -1;
    }
    commands.entity(added.entity).insert((
        RenderTarget::Image(screen.image.clone().into()),
        Msaa::Off,
        Hdr,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: BLOOM_INTENSITY,
            composite_mode: BloomCompositeMode::Additive,
            prefilter: BloomPrefilter {
                threshold: BLOOM_THRESHOLD,
                threshold_softness: BLOOM_THRESHOLD_SOFTNESS,
            },
            ..Bloom::NATURAL
        },
    ));
}

fn fit_screen_to_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut screen: ResMut<RetroScreen>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<RetroScreenMaterial>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let window_size = window.size();
    if window_size.x < 1.0 || window_size.y < 1.0 {
        return;
    }
    let size = screen_size_for(window_size.x / window_size.y);
    if size == screen.size {
        return;
    }
    if let Some(mut image) = images.get_mut(&screen.image) {
        image.resize(Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        });
    }
    if let Some(handle) = &screen.material
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.resolution_and_palette = RetroScreenMaterial::resolution_and_palette(size);
    }
    screen.size = size;
}
