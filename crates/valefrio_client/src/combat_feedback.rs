use bevy::prelude::*;
use valefrio_sim::{PLAYER_MAX_HEALTH, SimulationEvent};

use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationSet};
use crate::ui_theme::{TEXT_PRIMARY, UI_FONT_PATH, ui_text_font};

const BAR_WIDTH: f32 = 220.0;
const BAR_HEIGHT: f32 = 8.0;
const BAR_BOTTOM: f32 = 84.0;
const TRACK_COLOR: Color = Color::srgba(0.06, 0.05, 0.05, 0.85);
const FRAME_COLOR: Color = Color::srgb(0.35, 0.28, 0.19);
const FILL_COLOR: Color = Color::srgb(0.55, 0.12, 0.1);
const LOST_COLOR: Color = Color::srgb(0.85, 0.7, 0.45);
const LOST_DRAIN_PER_SECOND: f32 = 0.6;
const WOUND_COLOR: Color = Color::srgb(0.45, 0.02, 0.02);
const WOUND_FLASH_ALPHA: f32 = 0.22;
const VEIL_LAYER: i32 = 1000;
const WOUND_FADE_PER_SECOND: f32 = 1.6;
const DEATH_FADE_PER_SECOND: f32 = 1.25;
const DEATH_FADE_DELAY_SECONDS: f32 = 1.6;
const RESPAWN_FADE_PER_SECOND: f32 = 1.8;
const DEATH_TEXT_SIZE: f32 = 42.0;
const DEATH_MESSAGE: &str = "Tombaste";
const SHIELD_BLOCK_SOUND: &str = "audio/weapons/shield_block.ogg";
const SHIELD_BLOCK_VOLUME: f32 = 0.9;
const GUARD_BREAK_SOUND: &str = "audio/weapons/shield_guard_break.ogg";
const GUARD_BREAK_VOLUME: f32 = 1.0;
const BLOCKED_WOUND_FLASH_ALPHA: f32 = 0.07;

pub struct CombatFeedbackPlugin;

impl Plugin for CombatFeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HealthGauge>()
            .add_systems(Startup, spawn_combat_overlay)
            .add_systems(FixedUpdate, read_combat_events.after(SimulationSet::Step))
            .add_systems(Update, (draw_health_bar, draw_wound_and_death))
            .add_systems(
                Update,
                reset_health_gauge
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            );
    }
}

#[derive(Resource)]
struct HealthGauge {
    health: f32,
    shown_loss: f32,
    wound: f32,
    dead: bool,
    darkness: f32,
    dead_seconds: f32,
}

impl Default for HealthGauge {
    fn default() -> Self {
        Self {
            health: 1.0,
            shown_loss: 1.0,
            wound: 0.0,
            dead: false,
            darkness: 0.0,
            dead_seconds: 0.0,
        }
    }
}

#[derive(Resource)]
struct CombatSounds {
    block: Handle<AudioSource>,
    guard_break: Handle<AudioSource>,
}

#[derive(Component)]
struct HealthFill;

#[derive(Component)]
struct HealthLoss;

#[derive(Component)]
struct WoundVeil;

#[derive(Component)]
struct DeathVeil;

#[derive(Component)]
struct DeathText;

fn spawn_combat_overlay(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(CombatSounds {
        block: asset_server.load(SHIELD_BLOCK_SOUND),
        guard_break: asset_server.load(GUARD_BREAK_SOUND),
    });
    let font: Handle<Font> = asset_server.load(UI_FONT_PATH);
    commands
        .spawn((
            Name::new("HealthBar"),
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
            BackgroundColor(TRACK_COLOR),
            BorderColor::all(FRAME_COLOR),
        ))
        .with_children(|bar| {
            bar.spawn((
                HealthLoss,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(LOST_COLOR),
            ));
            bar.spawn((
                HealthFill,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(FILL_COLOR),
            ));
        });
    commands.spawn((
        Name::new("WoundVeil"),
        WoundVeil,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            height: percent(100.0),
            ..default()
        },
        BackgroundColor(WOUND_COLOR.with_alpha(0.0)),
        GlobalZIndex(VEIL_LAYER - 1),
        Pickable::IGNORE,
    ));
    commands
        .spawn((
            Name::new("DeathVeil"),
            DeathVeil,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.0),
                height: percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.0)),
            GlobalZIndex(VEIL_LAYER),
            Pickable::IGNORE,
        ))
        .with_child((
            DeathText,
            Text::new(DEATH_MESSAGE),
            ui_text_font(&font, DEATH_TEXT_SIZE),
            TextColor(TEXT_PRIMARY.with_alpha(0.0)),
            Pickable::IGNORE,
        ));
}

fn read_combat_events(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    mut gauge: ResMut<HealthGauge>,
    mixer: Res<AudioMixer>,
    sounds: Res<CombatSounds>,
) {
    let mut blocked = false;
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::PlayerBlocked { weapon, .. } => {
                blocked = true;
                if weapon.is_some() {
                    continue;
                }
                commands.spawn((
                    Name::new("ShieldBlock"),
                    mixer.mixed_sound(
                        sounds.block.clone(),
                        SoundCategory::Effects,
                        SHIELD_BLOCK_VOLUME,
                        PlaybackSettings::DESPAWN,
                    ),
                ));
            }
            SimulationEvent::PlayerGuardBroken => {
                commands.spawn((
                    Name::new("GuardBreak"),
                    mixer.mixed_sound(
                        sounds.guard_break.clone(),
                        SoundCategory::Effects,
                        GUARD_BREAK_VOLUME,
                        PlaybackSettings::DESPAWN,
                    ),
                ));
            }
            SimulationEvent::PlayerDamaged { health, .. } => {
                gauge.health = health as f32 / PLAYER_MAX_HEALTH as f32;
                gauge.wound = if blocked {
                    BLOCKED_WOUND_FLASH_ALPHA
                } else {
                    WOUND_FLASH_ALPHA
                };
            }
            SimulationEvent::PlayerDied => gauge.dead = true,
            SimulationEvent::PlayerRespawned { .. } => {
                gauge.dead = false;
                gauge.health = 1.0;
                gauge.shown_loss = 1.0;
                gauge.wound = 0.0;
            }
            _ => {}
        }
    }
}

fn reset_health_gauge(mut gauge: ResMut<HealthGauge>) {
    *gauge = HealthGauge::default();
}

type FillOnly = (With<HealthFill>, Without<HealthLoss>);
type LossOnly = (With<HealthLoss>, Without<HealthFill>);

fn draw_health_bar(
    time: Res<Time>,
    mut gauge: ResMut<HealthGauge>,
    mut fills: Query<&mut Node, FillOnly>,
    mut losses: Query<&mut Node, LossOnly>,
) {
    gauge.shown_loss =
        (gauge.shown_loss - LOST_DRAIN_PER_SECOND * time.delta_secs()).max(gauge.health);
    for mut node in &mut fills {
        node.width = percent(gauge.health * 100.0);
    }
    for mut node in &mut losses {
        node.width = percent(gauge.shown_loss * 100.0);
    }
}

fn draw_wound_and_death(
    time: Res<Time>,
    mut gauge: ResMut<HealthGauge>,
    mut wounds: Query<&mut BackgroundColor, (With<WoundVeil>, Without<DeathVeil>)>,
    mut veils: Query<&mut BackgroundColor, (With<DeathVeil>, Without<WoundVeil>)>,
    mut texts: Query<&mut TextColor, With<DeathText>>,
) {
    let seconds = time.delta_secs();
    gauge.wound = (gauge.wound - WOUND_FADE_PER_SECOND * seconds).max(0.0);
    gauge.dead_seconds = if gauge.dead {
        gauge.dead_seconds + seconds
    } else {
        0.0
    };
    gauge.darkness = if gauge.dead_seconds > DEATH_FADE_DELAY_SECONDS {
        (gauge.darkness + DEATH_FADE_PER_SECOND * seconds).min(1.0)
    } else if gauge.dead {
        gauge.darkness
    } else {
        (gauge.darkness - RESPAWN_FADE_PER_SECOND * seconds).max(0.0)
    };
    for mut background in &mut wounds {
        background.0 = WOUND_COLOR.with_alpha(gauge.wound);
    }
    for mut background in &mut veils {
        background.0 = Color::BLACK.with_alpha(gauge.darkness);
    }
    for mut color in &mut texts {
        color.0 = TEXT_PRIMARY.with_alpha(gauge.darkness);
    }
}
