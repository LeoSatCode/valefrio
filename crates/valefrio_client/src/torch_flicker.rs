use bevy::prelude::*;

const FLICKER_STRENGTH: f32 = 0.12;
const GUST_STRENGTH: f32 = 0.13;
const SWAY_REACH: f32 = 0.06;
const JITTER_REACH: f32 = 0.025;
const LIFT_REACH: f32 = 0.04;

pub struct TorchFlickerPlugin;

impl Plugin for TorchFlickerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FlameFlicker(1.0))
            .add_systems(Update, flicker_torches);
    }
}

#[derive(Resource)]
pub struct FlameFlicker(pub f32);

#[derive(Component)]
pub struct TorchFlame {
    pub base_intensity: f32,
    pub base_offset: Vec3,
}

struct Flame {
    intensity_scale: f32,
    offset: Vec3,
}

fn flame_at(seconds: f32) -> Flame {
    let flicker = 0.55 * (seconds * 7.3).sin()
        + 0.3 * (seconds * 11.9 + 1.7).sin()
        + 0.15 * (seconds * 17.3 + 4.1).sin();
    let gust = (seconds * 1.3).sin() * (seconds * 0.71 + 2.0).sin();
    let sway = Vec3::new(
        SWAY_REACH * (seconds * 2.3).sin() + JITTER_REACH * (seconds * 8.1 + 0.5).sin(),
        LIFT_REACH * flicker,
        SWAY_REACH * (seconds * 1.9 + 1.1).sin() + JITTER_REACH * (seconds * 9.7 + 2.3).sin(),
    );
    Flame {
        intensity_scale: 1.0 + FLICKER_STRENGTH * flicker + GUST_STRENGTH * gust,
        offset: sway,
    }
}

fn flicker_torches(
    time: Res<Time>,
    mut flicker: ResMut<FlameFlicker>,
    mut torches: Query<(&TorchFlame, &mut PointLight, &mut Transform)>,
) {
    let flame = flame_at(time.elapsed_secs());
    flicker.0 = flame.intensity_scale;
    for (torch, mut light, mut transform) in &mut torches {
        light.intensity = torch.base_intensity * flame.intensity_scale;
        transform.translation = torch.base_offset + flame.offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flame_stays_close_to_the_torch() {
        for step in 0..20_000 {
            let flame = flame_at(step as f32 * 0.013);
            assert!((0.75..=1.25).contains(&flame.intensity_scale));
            assert!(flame.offset.length() < 0.14);
        }
    }
}
