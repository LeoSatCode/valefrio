use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use valefrio_sim::{AreaKind, GroundVector, Prop, PropKind, Simulation};

use crate::arena::PlayerAvatar;
use crate::cart_ruts::{CartRoutes, MAX_PASS_SPREAD, RUT_HALF_GAUGE};
use crate::refuge_ground::{RefugeGround, depth_inside_palisade, ground_vec, smooth_step};
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::SimulationWorld;
use crate::streaks::StreakDice;
use crate::terrain::Terrain;

const TUFT_ATLAS: &str = "environment/refuge/tufts.png";
const ATLAS_SIZE: Vec2 = Vec2::new(512.0, 384.0);
const SCATTER_STEP: f32 = 0.75;
const SCATTER_SEED: u32 = 7919;
const RUTS_KEPT_CLEAR: f32 = 0.45;
const TRAIL_KEPT_CLEAR: f32 = 0.18;
const BONFIRE_KEPT_CLEAR: f32 = 3.8;
const PROP_KEPT_CLEAR: f32 = 0.2;
const VILLAGER_KEPT_CLEAR: f32 = 0.7;
const CONTAINER_KEPT_CLEAR: f32 = 0.9;
const PALISADE_EDGES: (f32, f32) = (0.3, 2.4);
const BUILDING_EDGES: (f32, f32) = (0.1, 1.3);
const BUILDING_SHARE: f32 = 0.55;
const GRASS_SHARE: f32 = 0.45;
const OPEN_YARD_SHARE: f32 = 0.03;
const OUTSIDE_SHARE: f32 = 0.32;
const SINK_INTO_GROUND: f32 = 0.02;
const SIZE_JITTER: (f32, f32) = (0.8, 1.25);
const PUSH_REACH: f32 = 0.6;
const MAX_BEND: f32 = 0.65;
const PUSH_STIFFNESS: f32 = 36.0;
const PUSH_DAMPING: f32 = 13.0;
const RETURN_STIFFNESS: f32 = 14.0;
const RETURN_DAMPING: f32 = 9.0;
const LONGEST_STEP: f32 = 1.0 / 30.0;
const AT_REST: f32 = 0.001;

#[derive(Clone, Copy, PartialEq)]
enum TuftKind {
    Grass,
    Weeds,
    Twigs,
    Bush,
}

impl TuftKind {
    fn flexibility(self) -> Option<f32> {
        match self {
            Self::Grass => Some(1.0),
            Self::Weeds => Some(0.85),
            Self::Bush => Some(0.45),
            Self::Twigs => None,
        }
    }
}

#[derive(Component)]
struct TuftSway {
    rest: Quat,
    flexibility: f32,
    bend: Vec2,
    speed: Vec2,
}

struct TuftSprite {
    kind: TuftKind,
    atlas: Rect,
    height: f32,
}

const fn sprite(
    kind: TuftKind,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    height: f32,
) -> TuftSprite {
    TuftSprite {
        kind,
        atlas: Rect {
            min: Vec2::new(left, top),
            max: Vec2::new(right, bottom),
        },
        height,
    }
}

const SPRITES: [TuftSprite; 12] = [
    sprite(TuftKind::Grass, 0.0039, 0.0885, 0.2461, 0.3281, 0.42),
    sprite(TuftKind::Grass, 0.2754, 0.1406, 0.4746, 0.3281, 0.32),
    sprite(TuftKind::Grass, 0.5059, 0.0469, 0.7441, 0.3281, 0.55),
    sprite(TuftKind::Grass, 0.7539, 0.1146, 0.9961, 0.3281, 0.38),
    sprite(TuftKind::Weeds, 0.0195, 0.3385, 0.2285, 0.6615, 0.72),
    sprite(TuftKind::Weeds, 0.2559, 0.3385, 0.4941, 0.6615, 0.66),
    sprite(TuftKind::Weeds, 0.5215, 0.3385, 0.7285, 0.6615, 0.76),
    sprite(TuftKind::Weeds, 0.7832, 0.3594, 0.9668, 0.6615, 0.64),
    sprite(TuftKind::Twigs, 0.0039, 0.8411, 0.2461, 0.9948, 0.3),
    sprite(TuftKind::Twigs, 0.2539, 0.8490, 0.4961, 0.9948, 0.28),
    sprite(TuftKind::Twigs, 0.5039, 0.8411, 0.7461, 0.9948, 0.3),
    sprite(TuftKind::Bush, 0.7539, 0.7578, 0.9961, 0.9948, 0.58),
];

pub struct RefugeTuftsPlugin;

impl Plugin for RefugeTuftsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_tufts).add_systems(
            Update,
            (
                spawn_tufts
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
                sway_tufts,
            ),
        );
    }
}

#[derive(Clone, Copy)]
enum Surroundings {
    Palisade,
    Building,
    Outside,
}

struct Tuft {
    sprite: usize,
    position: Vec2,
    yaw: f32,
    scale: f32,
}

fn spawn_tufts(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tufts = scatter(&simulation.0);
    if tufts.is_empty() {
        return;
    }
    let texture = asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::nearest();
        })
        .load(TUFT_ATLAS);
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        alpha_mode: AlphaMode::Mask(0.5),
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    });
    let sprite_meshes: Vec<Handle<Mesh>> = SPRITES
        .iter()
        .map(|sprite| meshes.add(crossed_quads(sprite)))
        .collect();
    for tuft in tufts {
        let ground = terrain.height_at(tuft.position) - SINK_INTO_GROUND;
        let rest = Quat::from_rotation_y(tuft.yaw);
        let mut entity = commands.spawn((
            Name::new("Tuft"),
            SessionEntity,
            Mesh3d(sprite_meshes[tuft.sprite].clone()),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
            Transform::from_xyz(tuft.position.x, ground, tuft.position.y)
                .with_rotation(rest)
                .with_scale(Vec3::splat(tuft.scale)),
        ));
        if let Some(flexibility) = SPRITES[tuft.sprite].kind.flexibility() {
            entity.insert(TuftSway {
                rest,
                flexibility,
                bend: Vec2::ZERO,
                speed: Vec2::ZERO,
            });
        }
    }
}

fn sway_tufts(
    time: Res<Time>,
    heroes: Query<&Transform, (With<PlayerAvatar>, Without<TuftSway>)>,
    mut tufts: Query<(&mut Transform, &mut TuftSway)>,
) {
    let Ok(hero) = heroes.single() else {
        return;
    };
    let hero = hero.translation.xz();
    let step = time.delta_secs().min(LONGEST_STEP);
    for (mut transform, mut sway) in &mut tufts {
        let away = transform.translation.xz() - hero;
        let distance = away.length();
        let pushed = distance < PUSH_REACH;
        if !pushed && sway.bend.length() < AT_REST && sway.speed.length() < AT_REST {
            if sway.bend != Vec2::ZERO {
                sway.bend = Vec2::ZERO;
                sway.speed = Vec2::ZERO;
                transform.rotation = sway.rest;
            }
            continue;
        }
        let (target, stiffness, damping) = if pushed {
            (
                away.try_normalize().unwrap_or(Vec2::X)
                    * (1.0 - distance / PUSH_REACH).sqrt()
                    * MAX_BEND
                    * sway.flexibility,
                PUSH_STIFFNESS,
                PUSH_DAMPING,
            )
        } else {
            (Vec2::ZERO, RETURN_STIFFNESS, RETURN_DAMPING)
        };
        let sway = &mut *sway;
        step_bend(
            &mut sway.bend,
            &mut sway.speed,
            target,
            stiffness,
            damping,
            step,
        );
        transform.rotation = bent(sway.bend) * sway.rest;
    }
}

fn step_bend(
    bend: &mut Vec2,
    speed: &mut Vec2,
    target: Vec2,
    stiffness: f32,
    damping: f32,
    step: f32,
) {
    let pull = (target - *bend) * stiffness - *speed * damping;
    *speed += pull * step;
    *bend += *speed * step;
}

fn bent(bend: Vec2) -> Quat {
    let angle = bend.length();
    if angle < AT_REST {
        return Quat::IDENTITY;
    }
    Quat::from_axis_angle(Vec3::new(bend.y, 0.0, -bend.x) / angle, angle)
}

#[cfg(test)]
fn tip_after_bending(bend: Vec2) -> Vec3 {
    bent(bend) * Vec3::Y
}

fn crossed_quads(sprite: &TuftSprite) -> Mesh {
    let aspect = sprite.atlas.width() * ATLAS_SIZE.x / (sprite.atlas.height() * ATLAS_SIZE.y);
    let half_width = sprite.height * aspect * 0.5;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for turn in [0.0, FRAC_PI_2] {
        let across = Vec3::new(turn.cos(), 0.0, turn.sin()) * half_width;
        let first = positions.len() as u32;
        for (side, up) in [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push((across * side + Vec3::Y * sprite.height * up).to_array());
            let u = if side < 0.0 {
                sprite.atlas.min.x
            } else {
                sprite.atlas.max.x
            };
            let v = if up > 0.0 {
                sprite.atlas.min.y
            } else {
                sprite.atlas.max.y
            };
            uvs.push([u, v]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

fn scatter(simulation: &Simulation) -> Vec<Tuft> {
    let route = CartRoutes::of(simulation);
    let Some(area) = simulation
        .layout()
        .areas()
        .iter()
        .find(|area| area.kind == AreaKind::Ground)
    else {
        return Vec::new();
    };
    let ground = RefugeGround::of(simulation);
    let (min, max) = (ground_vec(area.min), ground_vec(area.max));
    let mut dice = StreakDice(SCATTER_SEED);
    let mut tufts = Vec::new();
    let mut z = min.y;
    while z < max.y {
        let mut x = min.x;
        while x < max.x {
            let point = Vec2::new(x, z) + Vec2::new(dice.unit(), dice.unit()) * SCATTER_STEP;
            let draw = dice.unit();
            let on_the_ruts = route.as_ref().is_some_and(|route| {
                route.distance_to_center(point) < RUT_HALF_GAUGE + MAX_PASS_SPREAD + RUTS_KEPT_CLEAR
            });
            if let Some(surroundings) = room_for_a_tuft(simulation, &ground, point)
                .filter(|_| !on_the_ruts)
                .filter(|&(_, share)| draw < share)
                .map(|(surroundings, _)| surroundings)
            {
                tufts.push(Tuft {
                    sprite: pick_sprite(surroundings, &mut dice),
                    position: point,
                    yaw: dice.between(0.0, TAU),
                    scale: dice.between(SIZE_JITTER.0, SIZE_JITTER.1),
                });
            }
            x += SCATTER_STEP;
        }
        z += SCATTER_STEP;
    }
    tufts
}

fn room_for_a_tuft(
    simulation: &Simulation,
    ground: &RefugeGround,
    point: Vec2,
) -> Option<(Surroundings, f32)> {
    if ground.smooth_trail_share(point) > TRAIL_KEPT_CLEAR || point.length() < BONFIRE_KEPT_CLEAR {
        return None;
    }
    let position = GroundVector::new(point.x, point.y);
    let crowded = simulation
        .villagers()
        .iter()
        .any(|villager| ground_vec(villager.position).distance(point) < VILLAGER_KEPT_CLEAR)
        || simulation
            .containers()
            .iter()
            .any(|container| ground_vec(container.position).distance(point) < CONTAINER_KEPT_CLEAR);
    if crowded {
        return None;
    }
    let (mut to_palisade, mut to_building) = (f32::MAX, f32::MAX);
    for prop in simulation.props() {
        let distance = prop.distance_from_edge(position);
        if distance < PROP_KEPT_CLEAR {
            return None;
        }
        if is_palisade(prop) {
            to_palisade = to_palisade.min(distance);
        } else if !prop.kind.is_seat() {
            to_building = to_building.min(distance);
        }
    }
    if depth_inside_palisade(point) < 0.0 {
        return Some((Surroundings::Outside, OUTSIDE_SHARE));
    }
    let by_palisade = 1.0 - smooth_step(PALISADE_EDGES, to_palisade);
    let by_building = BUILDING_SHARE * (1.0 - smooth_step(BUILDING_EDGES, to_building));
    let in_grass = GRASS_SHARE * ground.cover_at(point).grass;
    let share = by_palisade
        .max(by_building)
        .max(in_grass)
        .max(OPEN_YARD_SHARE);
    let surroundings = if by_building > by_palisade {
        Surroundings::Building
    } else {
        Surroundings::Palisade
    };
    Some((surroundings, share))
}

fn is_palisade(prop: &Prop) -> bool {
    matches!(
        prop.kind,
        PropKind::PalisadeWall | PropKind::DamagedPalisade | PropKind::PalisadeGate
    )
}

fn pick_sprite(surroundings: Surroundings, dice: &mut StreakDice) -> usize {
    let odds: [(TuftKind, f32); 4] = match surroundings {
        Surroundings::Palisade => [
            (TuftKind::Grass, 0.5),
            (TuftKind::Weeds, 0.25),
            (TuftKind::Twigs, 0.15),
            (TuftKind::Bush, 0.1),
        ],
        Surroundings::Building => [
            (TuftKind::Grass, 0.5),
            (TuftKind::Weeds, 0.15),
            (TuftKind::Twigs, 0.3),
            (TuftKind::Bush, 0.05),
        ],
        Surroundings::Outside => [
            (TuftKind::Grass, 0.4),
            (TuftKind::Weeds, 0.3),
            (TuftKind::Twigs, 0.12),
            (TuftKind::Bush, 0.18),
        ],
    };
    let mut roll = dice.unit();
    let kind = odds
        .iter()
        .find(|(_, chance)| {
            roll -= chance;
            roll < 0.0
        })
        .map_or(TuftKind::Grass, |(kind, _)| *kind);
    let choices: Vec<usize> = (0..SPRITES.len())
        .filter(|&index| SPRITES[index].kind == kind)
        .collect();
    choices[((dice.unit() * choices.len() as f32) as usize).min(choices.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tuft_bends_away_from_whoever_pushes_it() {
        let tip = tip_after_bending(Vec2::new(0.5, 0.0));
        assert!(tip.x > 0.4 && tip.z.abs() < 0.001);
        let tip = tip_after_bending(Vec2::new(0.0, -0.5));
        assert!(tip.z < -0.4 && tip.x.abs() < 0.001);
    }

    #[test]
    fn a_released_tuft_returns_upright_without_overshooting() {
        let mut bend = Vec2::new(MAX_BEND, 0.0);
        let mut speed = Vec2::ZERO;
        for _ in 0..240 {
            step_bend(
                &mut bend,
                &mut speed,
                Vec2::ZERO,
                RETURN_STIFFNESS,
                RETURN_DAMPING,
                1.0 / 60.0,
            );
            assert!(bend.x >= -AT_REST, "overshot to {}", bend.x);
        }
        assert!(bend.length() < 0.01);
    }

    #[test]
    fn tufts_grow_only_in_the_refuge_and_never_on_its_trails() {
        assert!(scatter(&Simulation::new()).is_empty());
        let simulation = Simulation::at_refuge();
        let ground = RefugeGround::of(&simulation);
        let tufts = scatter(&simulation);
        let inside = tufts
            .iter()
            .filter(|tuft| depth_inside_palisade(tuft.position) >= 0.0)
            .count();
        println!("{} tufts, {inside} inside the palisade", tufts.len());
        assert!(inside > 60);
        for tuft in &tufts {
            assert!(ground.smooth_trail_share(tuft.position) <= TRAIL_KEPT_CLEAR);
            assert!(tuft.position.length() >= BONFIRE_KEPT_CLEAR);
        }
    }
}
