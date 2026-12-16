use std::f32::consts::TAU;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::follow_camera::FollowCamera;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::streaks::{Streak, StreakDice, StreakMaterial, empty_streak_mesh, write_streaks};

const SPARK_GLOW: f32 = 9.0;
const SPARKS_PER_STRIKE_MIN: u32 = 16;
const SPARKS_PER_STRIKE_MAX: u32 = 24;
const SPARK_SPEED_MIN: f32 = 1.8;
const SPARK_SPEED_MAX: f32 = 4.2;
const SPARK_ELEVATION_MIN: f32 = 0.25;
const SPARK_ELEVATION_MAX: f32 = 1.2;
const SPARK_LIFETIME_MIN: f32 = 0.35;
const SPARK_LIFETIME_MAX: f32 = 0.85;
const SPARK_SPAWN_SPREAD: f32 = 0.04;
const SPARK_GRAVITY: f32 = 9.8;
const SPARK_DRAG: f32 = 1.2;
const SPARK_FLOOR_HEIGHT: f32 = 0.01;
const SPARK_BOUNCE_DAMPING: f32 = 0.3;
const SPARK_BOUNCE_FRICTION: f32 = 0.5;
const SPARK_WIDTH: f32 = 0.02;
const SPARK_STREAK_SECONDS: f32 = 0.03;
const SPARK_STREAK_MIN: f32 = 0.03;
const SPARK_STREAK_MAX: f32 = 0.22;
const SPARK_HOT_SHARE: f32 = 0.35;
const FLASH_SECONDS: f32 = 0.12;
const FLASH_INTENSITY: f32 = 140_000.0;
const FLASH_RANGE: f32 = 3.5;
const FLASH_HEIGHT: f32 = 0.25;
const FLASH_COLOR: Color = Color::srgb(1.0, 0.62, 0.28);
const DICE_SEED: u32 = 0x9E37_79B9;

#[derive(Message, Clone, Copy)]
pub struct AnvilStruck {
    pub position: Vec3,
}

struct Spark {
    position: Vec3,
    velocity: Vec3,
    age: f32,
    lifetime: f32,
    bounced: bool,
}

impl Spark {
    fn remaining(&self) -> f32 {
        (1.0 - self.age / self.lifetime).clamp(0.0, 1.0)
    }

    fn advance(&mut self, delta: f32) {
        self.age += delta;
        self.velocity.y -= SPARK_GRAVITY * delta;
        self.velocity *= (1.0 - SPARK_DRAG * delta).max(0.0);
        self.position += self.velocity * delta;
        if self.position.y <= SPARK_FLOOR_HEIGHT && self.velocity.y < 0.0 {
            self.position.y = SPARK_FLOOR_HEIGHT;
            if self.bounced {
                self.velocity = Vec3::ZERO;
            } else {
                self.bounced = true;
                self.velocity.y = -self.velocity.y * SPARK_BOUNCE_DAMPING;
                self.velocity.x *= SPARK_BOUNCE_FRICTION;
                self.velocity.z *= SPARK_BOUNCE_FRICTION;
            }
        }
    }

    fn streak(&self) -> Streak {
        let length = (self.velocity.length() * SPARK_STREAK_SECONDS)
            .clamp(SPARK_STREAK_MIN, SPARK_STREAK_MAX);
        let direction = self.velocity.try_normalize().unwrap_or(Vec3::Y);
        Streak {
            tail: self.position - direction * length,
            head: self.position,
            heat: self.remaining(),
        }
    }
}

#[derive(Resource)]
struct AnvilSparks {
    sparks: Vec<Spark>,
    dice: StreakDice,
    mesh: Handle<Mesh>,
}

#[derive(Component)]
struct SparkCloud;

#[derive(Component)]
struct StrikeFlash {
    seconds_left: f32,
}

pub struct AnvilSparksPlugin;

impl Plugin for AnvilSparksPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AnvilStruck>()
            .add_systems(Startup, spawn_spark_cloud)
            .add_systems(
                Update,
                clear_sparks
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(
                Update,
                (emit_sparks, advance_sparks, fade_strike_flashes).chain(),
            )
            .add_systems(
                PostUpdate,
                rebuild_spark_mesh.after(TransformSystems::Propagate),
            );
    }
}

fn spawn_spark_cloud(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StreakMaterial>>,
) {
    let mesh = meshes.add(empty_streak_mesh());
    commands.spawn((
        Name::new("AnvilSparks"),
        SparkCloud,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(materials.add(StreakMaterial::glowing(SPARK_GLOW, SPARK_HOT_SHARE))),
        Transform::IDENTITY,
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.insert_resource(AnvilSparks {
        sparks: Vec::new(),
        dice: StreakDice(DICE_SEED),
        mesh,
    });
}

fn clear_sparks(mut sparks: ResMut<AnvilSparks>) {
    sparks.sparks.clear();
}

fn emit_sparks(
    mut commands: Commands,
    mut strikes: MessageReader<AnvilStruck>,
    mut cloud: ResMut<AnvilSparks>,
) {
    for strike in strikes.read() {
        let count = cloud.dice.between(
            SPARKS_PER_STRIKE_MIN as f32,
            SPARKS_PER_STRIKE_MAX as f32 + 1.0,
        ) as u32;
        for _ in 0..count {
            let dice = &mut cloud.dice;
            let azimuth = dice.unit() * TAU;
            let elevation = dice.between(SPARK_ELEVATION_MIN, SPARK_ELEVATION_MAX);
            let speed = dice.between(SPARK_SPEED_MIN, SPARK_SPEED_MAX);
            let direction = Vec3::new(
                azimuth.cos() * elevation.cos(),
                elevation.sin(),
                azimuth.sin() * elevation.cos(),
            );
            let offset = Vec3::new(
                dice.between(-SPARK_SPAWN_SPREAD, SPARK_SPAWN_SPREAD),
                0.0,
                dice.between(-SPARK_SPAWN_SPREAD, SPARK_SPAWN_SPREAD),
            );
            let lifetime = dice.between(SPARK_LIFETIME_MIN, SPARK_LIFETIME_MAX);
            cloud.sparks.push(Spark {
                position: strike.position + offset,
                velocity: direction * speed,
                age: 0.0,
                lifetime,
                bounced: false,
            });
        }
        commands.spawn((
            Name::new("AnvilStrikeFlash"),
            SessionEntity,
            StrikeFlash {
                seconds_left: FLASH_SECONDS,
            },
            PointLight {
                color: FLASH_COLOR,
                intensity: FLASH_INTENSITY,
                range: FLASH_RANGE,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(strike.position + Vec3::Y * FLASH_HEIGHT),
        ));
    }
}

fn advance_sparks(time: Res<Time>, mut cloud: ResMut<AnvilSparks>) {
    let delta = time.delta_secs();
    for spark in &mut cloud.sparks {
        spark.advance(delta);
    }
    cloud.sparks.retain(|spark| spark.age < spark.lifetime);
}

fn fade_strike_flashes(
    time: Res<Time>,
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut StrikeFlash, &mut PointLight)>,
) {
    for (entity, mut flash, mut light) in &mut flashes {
        flash.seconds_left -= time.delta_secs();
        if flash.seconds_left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let strength = flash.seconds_left / FLASH_SECONDS;
        light.intensity = FLASH_INTENSITY * strength * strength;
    }
}

fn rebuild_spark_mesh(
    cloud: Res<AnvilSparks>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&GlobalTransform, With<FollowCamera>>,
    mut clouds: Query<&mut Visibility, With<SparkCloud>>,
) {
    let Ok(mut visibility) = clouds.single_mut() else {
        return;
    };
    if cloud.sparks.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    let Ok(camera) = cameras.single() else {
        return;
    };
    let Some(mut mesh) = meshes.get_mut(&cloud.mesh) else {
        return;
    };
    let streaks: Vec<Streak> = cloud.sparks.iter().map(Spark::streak).collect();
    write_streaks(&mut mesh, camera, &streaks, SPARK_WIDTH);
}
