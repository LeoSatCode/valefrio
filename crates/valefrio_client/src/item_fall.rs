use bevy::prelude::*;
use valefrio_sim::{EquipmentItem, GroundVector, ItemKind};

const GRAVITY: f32 = 9.81;
const HAND_HEIGHT: f32 = 0.95;
pub const HAND_REACH: f32 = 0.3;
const TOSS_SPEED: f32 = 0.6;
const FIRST_TUMBLE: f32 = 1.3;
const TUMBLE_STEP: f32 = 0.45;
const TUMBLE_VARIANTS: u32 = 3;
const BOUNCE_SPEED: f32 = 0.7;
const BOUNCE_TILT: f32 = 0.18;

pub struct ItemFallPlugin;

impl Plugin for ItemFallPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ItemLanded>()
            .add_systems(Update, fall_items);
    }
}

#[derive(Message, Clone, Copy)]
pub struct ItemLanded {
    pub kind: ItemKind,
    pub position: Vec3,
}

#[derive(Component)]
pub struct ItemFall {
    kind: ItemKind,
    start: Vec3,
    target: Vec3,
    resting: Quat,
    tumble_axis: Vec3,
    tumble: f32,
    flight_seconds: f32,
    elapsed: f32,
    landed: bool,
}

impl ItemFall {
    pub fn new(item: EquipmentItem, from: GroundVector, target: Vec3, resting: Quat) -> Self {
        let floor = target.y;
        let origin = Vec3::new(from.x, floor, from.z);
        let away = (target - origin).with_y(0.0).normalize_or(Vec3::Z);
        let start = origin + away * HAND_REACH + Vec3::Y * HAND_HEIGHT;
        let flight_seconds =
            (TOSS_SPEED + (TOSS_SPEED * TOSS_SPEED + 2.0 * GRAVITY * HAND_HEIGHT).sqrt()) / GRAVITY;
        let variant = (item.id.0 % TUMBLE_VARIANTS) as f32;
        let direction = if item.id.0.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        Self {
            kind: item.kind,
            start,
            target,
            resting,
            tumble_axis: Vec3::Y.cross(away).normalize_or(Vec3::X),
            tumble: direction * (FIRST_TUMBLE + variant * TUMBLE_STEP),
            flight_seconds,
            elapsed: 0.0,
            landed: false,
        }
    }

    pub fn starting_transform(&self) -> Transform {
        self.pose()
    }

    fn bounce_seconds(&self) -> f32 {
        2.0 * BOUNCE_SPEED / GRAVITY
    }

    fn finished(&self) -> bool {
        self.elapsed >= self.flight_seconds + self.bounce_seconds()
    }

    fn pose(&self) -> Transform {
        let (center, tilt) = if self.elapsed < self.flight_seconds {
            self.in_flight()
        } else {
            self.bouncing()
        };
        let rotation = Quat::from_axis_angle(self.tumble_axis, tilt) * self.resting;
        let lift = lowest_point_below_origin(self.kind, rotation);
        Transform::from_translation(center.with_y(center.y.max(self.target.y + lift)))
            .with_rotation(rotation)
    }

    fn in_flight(&self) -> (Vec3, f32) {
        let time = self.elapsed;
        let progress = time / self.flight_seconds;
        let ground = self.start.with_y(self.target.y).lerp(self.target, progress);
        let height = self.start.y + TOSS_SPEED * time - 0.5 * GRAVITY * time * time;
        (
            ground.with_y(height.max(self.target.y)),
            self.tumble * (1.0 - progress),
        )
    }

    fn bouncing(&self) -> (Vec3, f32) {
        let time = (self.elapsed - self.flight_seconds).min(self.bounce_seconds());
        let height = BOUNCE_SPEED * time - 0.5 * GRAVITY * time * time;
        let arc = (std::f32::consts::PI * time / self.bounce_seconds()).sin();
        (
            self.target + Vec3::Y * height.max(0.0),
            -self.tumble.signum() * BOUNCE_TILT * arc,
        )
    }
}

fn item_extent(kind: ItemKind) -> Vec3 {
    match kind {
        ItemKind::ShortSword => Vec3::new(0.08, 0.04, 0.37),
        ItemKind::GreatSword => Vec3::new(0.19, 0.11, 0.74),
        ItemKind::CrackedShield => Vec3::new(0.19, 0.1, 0.3),
        ItemKind::OldPants => Vec3::new(0.22, 0.24, 0.25),
        ItemKind::RustyBoots => Vec3::new(0.28, 0.29, 0.31),
        ItemKind::RustyGloves => Vec3::new(0.42, 0.34, 0.23),
        ItemKind::RustyShoulders => Vec3::new(0.35, 0.28, 0.12),
        ItemKind::RustyTorso => Vec3::new(0.18, 0.31, 0.23),
    }
}

fn lowest_point_below_origin(kind: ItemKind, rotation: Quat) -> f32 {
    let extent = item_extent(kind);
    let mut lowest = 0.0_f32;
    for x in [-extent.x, extent.x] {
        for y in [0.0, extent.y] {
            for z in [-extent.z, extent.z] {
                lowest = lowest.min((rotation * Vec3::new(x, y, z)).y);
            }
        }
    }
    -lowest
}

fn fall_items(
    mut commands: Commands,
    time: Res<Time>,
    mut falling: Query<(Entity, &mut ItemFall, &mut Transform)>,
    mut landings: MessageWriter<ItemLanded>,
) {
    for (entity, mut fall, mut transform) in &mut falling {
        fall.elapsed += time.delta_secs();
        if !fall.landed && fall.elapsed >= fall.flight_seconds {
            fall.landed = true;
            landings.write(ItemLanded {
                kind: fall.kind,
                position: fall.target,
            });
        }
        if fall.finished() {
            *transform = Transform::from_translation(fall.target).with_rotation(fall.resting);
            commands.entity(entity).remove::<ItemFall>();
        } else {
            *transform = fall.pose();
        }
    }
}
