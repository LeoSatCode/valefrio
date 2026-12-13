use bevy::prelude::*;
use valefrio_sim::SimulationEvent;

use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationSet};

const BAR_WIDTH: f32 = 180.0;
const BAR_HEIGHT: f32 = 6.0;
const BAR_BOTTOM: f32 = 72.0;
const TRACK_COLOR: Color = Color::srgb(0.06, 0.05, 0.05);
const FRAME_COLOR: Color = Color::srgb(0.35, 0.28, 0.19);
const FILL_COLOR: Color = Color::srgb(0.78, 0.66, 0.42);
const EXHAUSTED_FILL_COLOR: Color = Color::srgb(0.55, 0.16, 0.12);
const FADE_IN_PER_SECOND: f32 = 6.0;
const FADE_OUT_PER_SECOND: f32 = 1.5;

pub struct StaminaBarPlugin;

impl Plugin for StaminaBarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StaminaGauge>()
            .add_systems(Startup, spawn_stamina_bar)
            .add_systems(FixedUpdate, read_stamina_changes.after(SimulationSet::Step))
            .add_systems(Update, draw_stamina_bar)
            .add_systems(
                Update,
                reset_stamina_gauge
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            );
    }
}

fn reset_stamina_gauge(mut gauge: ResMut<StaminaGauge>) {
    *gauge = StaminaGauge::default();
}

#[derive(Resource)]
struct StaminaGauge {
    stamina: f32,
    exhausted: bool,
    opacity: f32,
}

impl Default for StaminaGauge {
    fn default() -> Self {
        Self {
            stamina: 1.0,
            exhausted: false,
            opacity: 0.0,
        }
    }
}

#[derive(Component)]
struct StaminaBarFrame;

#[derive(Component)]
struct StaminaBarFill;

type FillOnly = (With<StaminaBarFill>, Without<StaminaBarFrame>);

fn spawn_stamina_bar(mut commands: Commands) {
    commands
        .spawn((
            Name::new("StaminaBar"),
            StaminaBarFrame,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(BAR_BOTTOM),
                left: percent(50.0),
                margin: UiRect::left(px(-BAR_WIDTH / 2.0)),
                width: px(BAR_WIDTH),
                height: px(BAR_HEIGHT),
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BackgroundColor(TRACK_COLOR.with_alpha(0.0)),
            BorderColor::all(FRAME_COLOR.with_alpha(0.0)),
        ))
        .with_child((
            StaminaBarFill,
            Node {
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            BackgroundColor(FILL_COLOR.with_alpha(0.0)),
        ));
}

fn read_stamina_changes(
    mut outputs: MessageReader<SimulationOutput>,
    mut gauge: ResMut<StaminaGauge>,
) {
    for SimulationOutput(event) in outputs.read() {
        if let SimulationEvent::StaminaChanged { stamina, exhausted } = *event {
            gauge.stamina = stamina;
            gauge.exhausted = exhausted;
        }
    }
}

fn draw_stamina_bar(
    time: Res<Time>,
    mut gauge: ResMut<StaminaGauge>,
    mut frames: Query<(&mut BackgroundColor, &mut BorderColor), With<StaminaBarFrame>>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), FillOnly>,
) {
    let seconds = time.delta_secs();
    gauge.opacity = if gauge.stamina < 1.0 {
        (gauge.opacity + FADE_IN_PER_SECOND * seconds).min(1.0)
    } else {
        (gauge.opacity - FADE_OUT_PER_SECOND * seconds).max(0.0)
    };
    for (mut background, mut border) in &mut frames {
        background.0 = TRACK_COLOR.with_alpha(gauge.opacity * 0.85);
        *border = BorderColor::all(FRAME_COLOR.with_alpha(gauge.opacity));
    }
    let fill_color = if gauge.exhausted {
        EXHAUSTED_FILL_COLOR
    } else {
        FILL_COLOR
    };
    for (mut node, mut background) in &mut fills {
        node.width = percent(gauge.stamina * 100.0);
        background.0 = fill_color.with_alpha(gauge.opacity);
    }
}
