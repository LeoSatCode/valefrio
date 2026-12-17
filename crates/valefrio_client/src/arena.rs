use bevy::prelude::*;
use valefrio_sim::{Gait, GroundVector, SimulationEvent};

use crate::hero::{HeroModel, HeroPose, hero_model_bundle, prepare_hero_rig};
use crate::refuge_art::is_outdoor;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};
use crate::terrain::Terrain;
use crate::torch_flicker::{FlickerPhase, TorchFlame};

const TORCH_OFFSET: Vec3 = Vec3::new(0.0, 2.1, 0.0);
const TORCH_INTENSITY: f32 = 260_000.0;
const TORCH_RANGE: f32 = 6.0;
const TORCH_COLOR: Color = Color::srgb(1.0, 0.62, 0.3);
const TURN_SHARPNESS: f32 = 24.0;
const MAX_TURN_SPEED_RADIANS_PER_SECOND: f32 = 11.0;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.35, 0.4, 0.5),
            brightness: 3.0,
            ..default()
        })
        .add_systems(Startup, spawn_player)
        .add_systems(
            Update,
            spawn_player
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        )
        .add_systems(FixedUpdate, apply_player_moves.after(SimulationSet::Step))
        .add_systems(
            Update,
            (interpolate_player_transform, turn_player_toward_facing),
        );
    }
}

#[derive(Component)]
pub struct PlayerAvatar;

#[derive(Component)]
struct TargetFacing(Quat);

#[derive(Component, Default)]
struct InterpolatedPosition {
    previous: Vec3,
    current: Vec3,
}

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
) {
    let start = simulation.0.player().position;
    let initial = Vec3::new(start.x, 0.0, start.z);
    let initial_rotation = facing_rotation(simulation.0.player().facing);
    commands
        .spawn((
            Name::new("Player"),
            PlayerAvatar,
            SessionEntity,
            InterpolatedPosition {
                previous: initial,
                current: initial,
            },
            TargetFacing(initial_rotation),
            Transform::from_translation(initial).with_rotation(initial_rotation),
            Visibility::default(),
        ))
        .with_children(|player| {
            player
                .spawn(hero_model_bundle(&asset_server))
                .observe(prepare_hero_rig);
            if !is_outdoor(&simulation.0) {
                player.spawn((
                    Name::new("Torch"),
                    TorchFlame {
                        base_intensity: TORCH_INTENSITY,
                        base_offset: TORCH_OFFSET,
                        phase: FlickerPhase::default(),
                    },
                    PointLight {
                        color: TORCH_COLOR,
                        intensity: TORCH_INTENSITY,
                        range: TORCH_RANGE,
                        shadow_maps_enabled: true,
                        ..default()
                    },
                    Transform::from_translation(TORCH_OFFSET),
                ));
            }
        });
}

fn apply_player_moves(
    mut outputs: MessageReader<SimulationOutput>,
    mut avatars: Query<
        (&mut InterpolatedPosition, &mut TargetFacing, &Children),
        With<PlayerAvatar>,
    >,
    mut models: Query<&mut HeroModel>,
) {
    for (mut interp, _, _) in &mut avatars {
        interp.previous = interp.current;
    }
    for SimulationOutput(event) in outputs.read() {
        for (mut interp, mut target_facing, children) in &mut avatars {
            let pose = match *event {
                SimulationEvent::PlayerMoved {
                    position,
                    facing,
                    heading,
                    gait,
                } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    for &child in children {
                        if let Ok(mut model) = models.get_mut(child) {
                            model.stride = stride_relative_to_facing(facing, heading);
                        }
                    }
                    match gait {
                        Gait::Walk => HeroPose::Walk,
                        Gait::Run => HeroPose::Run,
                    }
                }
                SimulationEvent::PlayerStopped { position } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    HeroPose::Idle
                }
                SimulationEvent::PlayerSittingDown { position, facing } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::SitDown
                }
                SimulationEvent::PlayerSatDown { position, facing } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::Sit
                }
                SimulationEvent::PlayerStandingUp { position, facing } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::StandUp
                }
                SimulationEvent::PlayerStoodUp { position, facing } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::Idle
                }
                SimulationEvent::PlayerAttacked { facing, heavy, .. } => {
                    target_facing.0 = facing_rotation(facing);
                    if heavy {
                        HeroPose::HeavyAttack
                    } else {
                        HeroPose::Attack
                    }
                }
                SimulationEvent::PlayerAttackFinished
                | SimulationEvent::PlayerReleased
                | SimulationEvent::PlayerShoveFinished => HeroPose::Idle,
                SimulationEvent::PlayerGrabbed { facing, .. } => {
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::Grabbed
                }
                SimulationEvent::PlayerShoved { .. } => HeroPose::Shove,
                SimulationEvent::PlayerDied => HeroPose::Death,
                SimulationEvent::PlayerRespawned { position, facing } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    interp.previous = interp.current;
                    target_facing.0 = facing_rotation(facing);
                    HeroPose::Idle
                }
                SimulationEvent::PlayerTurned { facing } => {
                    target_facing.0 = facing_rotation(facing);
                    continue;
                }
                SimulationEvent::PlayerLunged { position } => {
                    interp.current = Vec3::new(position.x, 0.0, position.z);
                    continue;
                }
                SimulationEvent::PlayerGuardChanged { raised } => {
                    for &child in children {
                        if let Ok(mut model) = models.get_mut(child) {
                            model.guarding = raised;
                        }
                    }
                    continue;
                }
                SimulationEvent::AttackRejected { .. }
                | SimulationEvent::PlayerBlocked { .. }
                | SimulationEvent::PlayerGuardBroken => continue,
                SimulationEvent::ItemEquipped { .. }
                | SimulationEvent::SlotUnequipped { .. }
                | SimulationEvent::ItemDropped { .. }
                | SimulationEvent::ItemPickedUp { .. }
                | SimulationEvent::ContainerOpened { .. }
                | SimulationEvent::ContainerClosed { .. }
                | SimulationEvent::ContainerUnlocked { .. }
                | SimulationEvent::ContainerOpening { .. }
                | SimulationEvent::ItemDeposited { .. }
                | SimulationEvent::ItemWithdrawn { .. }
                | SimulationEvent::InventorySlotMoved { .. }
                | SimulationEvent::ContainerSlotMoved { .. }
                | SimulationEvent::InventorySorted
                | SimulationEvent::EquipmentActionRejected { .. }
                | SimulationEvent::TriggerFired { .. }
                | SimulationEvent::RunningUnlocked
                | SimulationEvent::StaminaChanged { .. }
                | SimulationEvent::CreatureAppeared { .. }
                | SimulationEvent::CreatureMoved { .. }
                | SimulationEvent::CreatureVanished { .. }
                | SimulationEvent::CreatureActionChanged { .. }
                | SimulationEvent::CreatureStruck { .. }
                | SimulationEvent::WeaponHitBody { .. }
                | SimulationEvent::CreatureBlocked { .. }
                | SimulationEvent::CreatureDamaged { .. }
                | SimulationEvent::CreatureDied { .. }
                | SimulationEvent::CreatureSighted { .. }
                | SimulationEvent::CreatureLostFromSight { .. }
                | SimulationEvent::CreatureHealed { .. }
                | SimulationEvent::PlayerBitten { .. }
                | SimulationEvent::PlayerDamaged { .. } => continue,
            };
            let respawned = matches!(event, SimulationEvent::PlayerRespawned { .. });
            for &child in children {
                if let Ok(mut model) = models.get_mut(child)
                    && (model.wanted != HeroPose::Death || respawned)
                {
                    model.wanted = pose;
                }
            }
        }
    }
}

fn stride_relative_to_facing(facing: GroundVector, heading: GroundVector) -> Vec2 {
    let right = GroundVector::new(-facing.z, facing.x);
    Vec2::new(heading.dot(right), heading.dot(facing))
}

fn interpolate_player_transform(
    fixed_time: Res<Time<Fixed>>,
    terrain: Res<Terrain>,
    mut avatars: Query<(&InterpolatedPosition, &mut Transform), With<PlayerAvatar>>,
) {
    let alpha = fixed_time.overstep_fraction();
    for (interp, mut transform) in &mut avatars {
        let position = interp.previous.lerp(interp.current, alpha);
        transform.translation = position.with_y(terrain.standing_height(position.xz()));
    }
}

fn turn_player_toward_facing(
    time: Res<Time>,
    mut avatars: Query<(&TargetFacing, &mut Transform), With<PlayerAvatar>>,
) {
    let delta = time.delta_secs();
    let blend = 1.0 - (-TURN_SHARPNESS * delta).exp();
    let max_step = MAX_TURN_SPEED_RADIANS_PER_SECOND * delta;
    for (target, mut transform) in &mut avatars {
        let remaining = transform.rotation.angle_between(target.0);
        let step = (remaining * blend).min(max_step);
        transform.rotation = transform.rotation.rotate_towards(target.0, step);
    }
}

pub fn facing_rotation(facing: GroundVector) -> Quat {
    Quat::from_rotation_y(facing.x.atan2(facing.z))
}
