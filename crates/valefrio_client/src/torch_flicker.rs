use bevy::prelude::*;

const FLICKER_STRENGTH: f32 = 0.12;
const GUST_STRENGTH: f32 = 0.13;
const SWAY_REACH: f32 = 0.06;
const JITTER_REACH: f32 = 0.025;
const LIFT_REACH: f32 = 0.04;
const PHASE_SPREAD_SECONDS: f32 = 600.0;

pub struct TorchFlickerPlugin;

impl Plugin for TorchFlickerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, flicker_torches);
    }
}

#[derive(Component, Clone, Copy, Default, PartialEq, Debug)]
pub struct FlickerPhase(pub f32);

impl FlickerPhase {
    pub fn at(position: Vec3) -> Self {
        let scrambled = (position.x * 12.9898 + position.z * 78.233).sin() * 43_758.547;
        Self(scrambled.fract().abs() * PHASE_SPREAD_SECONDS)
    }
}

#[derive(Component)]
pub struct TorchFlame {
    pub base_intensity: f32,
    pub base_offset: Vec3,
    pub phase: FlickerPhase,
}

pub fn flicker_scale(seconds: f32, phase: FlickerPhase) -> f32 {
    flame_at(seconds + phase.0).intensity_scale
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
    mut torches: Query<(&TorchFlame, &mut PointLight, &mut Transform)>,
) {
    for (torch, mut light, mut transform) in &mut torches {
        let flame = flame_at(time.elapsed_secs() + torch.phase.0);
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

    #[test]
    fn nearby_fires_flicker_out_of_step() {
        let forge = FlickerPhase::at(Vec3::new(-6.0, 0.0, -5.5));
        let scribe = FlickerPhase::at(Vec3::new(4.9, 0.0, -6.5));
        assert!((forge.0 - scribe.0).abs() > 1.0);
        assert!((0.0..PHASE_SPREAD_SECONDS).contains(&forge.0));
        assert_eq!(forge, FlickerPhase::at(Vec3::new(-6.0, 3.0, -5.5)));
    }
}
