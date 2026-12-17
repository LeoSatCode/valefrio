use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::world_serialization::WorldInstanceReady;

use crate::fire::mesh_bounds;
use crate::follow_camera::FollowCamera;
use crate::streaks::StreakDice;

const STEAM_SHADER: &str = "shaders/steam.wesl";
const STEAM_VENT_MATERIAL: &str = "apothecary_steam_vent";
const STEAM_LEVELS: f32 = 5.0;
const FADE_IN_UNTIL: f32 = 0.15;
const FADE_OUT_FROM: f32 = 0.45;

struct SteamLook {
    material: &'static str,
    hide_source: bool,
    puffs: u32,
    spread: f32,
    lifetime: (f32, f32),
    rise_speed: (f32, f32),
    drift: f32,
    size: (f32, f32),
    opacity: f32,
    brightness: f32,
    color_near: Vec3,
    color_far: Vec3,
}

const STEAM_LOOKS: [SteamLook; 3] = [
    SteamLook {
        material: "apothecary_brew",
        hide_source: false,
        puffs: 15,
        spread: 0.5,
        lifetime: (5.6, 7.6),
        rise_speed: (0.32, 0.45),
        drift: 0.035,
        size: (0.26, 0.85),
        opacity: 0.32,
        brightness: 0.55,
        color_near: Vec3::new(0.55, 0.95, 0.45),
        color_far: Vec3::new(0.6, 0.64, 0.6),
    },
    SteamLook {
        material: STEAM_VENT_MATERIAL,
        hide_source: true,
        puffs: 7,
        spread: 0.3,
        lifetime: (3.4, 4.6),
        rise_speed: (0.2, 0.3),
        drift: 0.08,
        size: (0.14, 0.55),
        opacity: 0.38,
        brightness: 0.5,
        color_near: Vec3::new(0.78, 0.7, 0.6),
        color_far: Vec3::new(0.6, 0.6, 0.6),
    },
    SteamLook {
        material: "bonfire_stew",
        hide_source: false,
        puffs: 7,
        spread: 0.5,
        lifetime: (4.0, 5.6),
        rise_speed: (0.28, 0.4),
        drift: 0.03,
        size: (0.16, 0.6),
        opacity: 0.18,
        brightness: 0.5,
        color_near: Vec3::new(0.9, 0.8, 0.66),
        color_far: Vec3::new(0.6, 0.6, 0.62),
    },
];

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct SteamMaterial {
    #[uniform(0)]
    tint: Vec4,
    #[uniform(1)]
    shape: Vec4,
}

impl Material for SteamMaterial {
    fn fragment_shader() -> ShaderRef {
        STEAM_SHADER.into()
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

#[derive(Component)]
struct SteamDressed;

#[derive(Component)]
struct SteamPuff {
    look: usize,
    anchor: Vec3,
    radius: f32,
    start: Vec2,
    drift: Vec2,
    rise_speed: f32,
    spin: f32,
    seed: f32,
    age: f32,
    lifetime: f32,
    dice: StreakDice,
}

impl SteamPuff {
    fn new(look: usize, anchor: Vec3, radius: f32, index: u32) -> Self {
        let spec = &STEAM_LOOKS[look];
        let mut puff = Self {
            look,
            anchor,
            radius,
            start: Vec2::ZERO,
            drift: Vec2::ZERO,
            rise_speed: 0.0,
            spin: 0.0,
            seed: 0.0,
            age: 0.0,
            lifetime: 1.0,
            dice: StreakDice(0x85EB_CA6B ^ ((index + 1) * 7919 + look as u32 * 104_729)),
        };
        puff.rise_again();
        puff.age = -spec.lifetime.1 * index as f32 / spec.puffs as f32;
        puff
    }

    fn spec(&self) -> &'static SteamLook {
        &STEAM_LOOKS[self.look]
    }

    fn rise_again(&mut self) {
        let spec = self.spec();
        let angle = self.dice.between(0.0, std::f32::consts::TAU);
        let reach = self.dice.unit().sqrt() * self.radius * spec.spread;
        self.start = Vec2::from_angle(angle) * reach;
        self.drift = Vec2::from_angle(self.dice.between(0.0, std::f32::consts::TAU)) * spec.drift;
        self.rise_speed = self.dice.between(spec.rise_speed.0, spec.rise_speed.1);
        self.spin = self.dice.between(-0.5, 0.5);
        self.seed = self.dice.between(0.0, 50.0);
        self.lifetime = self.dice.between(spec.lifetime.0, spec.lifetime.1);
        self.age = 0.0;
    }

    fn progress(&self) -> f32 {
        (self.age / self.lifetime).clamp(0.0, 1.0)
    }

    fn translation(&self) -> Vec3 {
        let age = self.age.max(0.0);
        let sway = (age * 1.3 + self.seed).sin() * 0.04;
        let wander = self.drift * age.powf(1.3);
        self.anchor
            + Vec3::new(
                self.start.x + wander.x + sway,
                self.rise_speed * age,
                self.start.y + wander.y,
            )
    }

    fn size(&self) -> f32 {
        if self.age <= 0.0 {
            return 0.0;
        }
        let spec = self.spec();
        spec.size.0 + (spec.size.1 - spec.size.0) * self.progress().sqrt()
    }

    fn opacity(&self) -> f32 {
        if self.age <= 0.0 {
            return 0.0;
        }
        let progress = self.progress();
        let fading_in = (progress / FADE_IN_UNTIL).clamp(0.0, 1.0);
        let fading_out = 1.0 - ((progress - FADE_OUT_FROM) / (1.0 - FADE_OUT_FROM)).clamp(0.0, 1.0);
        self.spec().opacity * fading_in * fading_out * fading_out
    }

    fn color(&self) -> Vec3 {
        let spec = self.spec();
        spec.color_near.lerp(spec.color_far, self.progress().sqrt())
    }
}

pub struct SteamPlugin;

impl Plugin for SteamPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SteamMaterial>::default())
            .add_systems(Update, rise_the_steam)
            .add_systems(
                PostUpdate,
                turn_steam_to_camera.after(TransformSystems::Propagate),
            )
            .add_observer(dress_steam_sources);
    }
}

fn dress_steam_sources(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    named: Query<(&GltfMaterialName, &Mesh3d, &ChildOf), Without<SteamDressed>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SteamMaterial>>,
) {
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    for descendant in children.iter_descendants(ready.event_target()) {
        let Ok((material_name, mesh, child_of)) = named.get(descendant) else {
            continue;
        };
        let Some(look) = STEAM_LOOKS
            .iter()
            .position(|look| look.material == material_name.0)
        else {
            continue;
        };
        let Some((low, high)) = meshes.get(&mesh.0).and_then(mesh_bounds) else {
            continue;
        };
        let anchor = Vec3::new((low.x + high.x) * 0.5, high.y, (low.z + high.z) * 0.5);
        let radius = (high.x - low.x).max(high.z - low.z) * 0.5;
        let spec = &STEAM_LOOKS[look];
        commands.entity(descendant).insert(SteamDressed);
        let parent = if spec.hide_source {
            commands.entity(descendant).insert(Visibility::Hidden);
            child_of.parent()
        } else {
            descendant
        };
        for index in 0..spec.puffs {
            let puff = SteamPuff::new(look, anchor, radius, index);
            let material = materials.add(SteamMaterial {
                tint: puff.color().extend(puff.opacity()),
                shape: Vec4::new(puff.seed, puff.progress(), spec.brightness, STEAM_LEVELS),
            });
            let bundle = (
                Name::new("SteamPuff"),
                Mesh3d(quad.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(puff.translation())
                    .with_scale(Vec3::splat(puff.size())),
                NotShadowCaster,
                puff,
            );
            commands.entity(parent).with_child(bundle);
        }
    }
}

fn rise_the_steam(
    time: Res<Time>,
    mut puffs: Query<(
        &mut SteamPuff,
        &mut Transform,
        &MeshMaterial3d<SteamMaterial>,
    )>,
    mut materials: ResMut<Assets<SteamMaterial>>,
) {
    let elapsed = time.delta_secs();
    for (mut puff, mut transform, material) in &mut puffs {
        puff.age += elapsed;
        if puff.age >= puff.lifetime {
            puff.rise_again();
        }
        transform.translation = puff.translation();
        transform.scale = Vec3::splat(puff.size());
        if let Some(mut steam) = materials.get_mut(&material.0) {
            steam.tint = puff.color().extend(puff.opacity());
            steam.shape.x = puff.seed;
            steam.shape.y = puff.progress();
        }
    }
}

fn turn_steam_to_camera(
    cameras: Query<&GlobalTransform, With<FollowCamera>>,
    parents: Query<&GlobalTransform, Without<SteamPuff>>,
    mut puffs: Query<(&mut Transform, &ChildOf, &SteamPuff)>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let (_, camera_rotation, _) = camera.to_scale_rotation_translation();
    for (mut transform, child_of, puff) in &mut puffs {
        let Ok(parent) = parents.get(child_of.parent()) else {
            continue;
        };
        let (_, parent_rotation, _) = parent.to_scale_rotation_translation();
        let spin = Quat::from_rotation_z(puff.spin * puff.age.max(0.0));
        transform.rotation = parent_rotation.inverse() * camera_rotation * spin;
    }
}
