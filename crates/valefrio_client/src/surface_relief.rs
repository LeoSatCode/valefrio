use bevy::prelude::*;

use crate::ui_theme::{TEXT_PRIMARY, UI_FONT_PATH, ui_text_font};

const TOGGLE_KEY: KeyCode = KeyCode::F6;
const NOTICE_SECONDS: f32 = 2.0;
const NOTICE_FADE_SECONDS: f32 = 0.5;
const NOTICE_TEXT_SIZE: f32 = 18.0;
const NOTICE_TOP: f32 = 16.0;
const RELIEF_ON: &str = "Relevo: aceso";
const RELIEF_OFF: &str = "Relevo: apagado";

pub struct SurfaceReliefPlugin;

impl Plugin for SurfaceReliefPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ReliefShown>()
            .init_resource::<ReliefNoticeTimer>()
            .add_systems(Startup, spawn_relief_notice)
            .add_systems(
                Update,
                (
                    adopt_model_relief,
                    toggle_relief,
                    apply_relief,
                    fade_relief_notice,
                )
                    .chain(),
            );
    }
}

#[derive(Component)]
pub struct SurfaceRelief(pub Handle<Image>);

#[derive(Resource)]
pub struct ReliefShown(pub bool);

impl Default for ReliefShown {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Resource, Default)]
struct ReliefNoticeTimer(f32);

type NewPartsWithoutRelief = (
    Added<MeshMaterial3d<StandardMaterial>>,
    Without<SurfaceRelief>,
);

#[derive(Component)]
struct ReliefNotice;

fn spawn_relief_notice(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load(UI_FONT_PATH);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(NOTICE_TOP),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            ReliefNotice,
            Text::new(RELIEF_ON),
            ui_text_font(&font, NOTICE_TEXT_SIZE),
            TextColor(TEXT_PRIMARY.with_alpha(0.0)),
        ));
}

fn adopt_model_relief(
    mut commands: Commands,
    parts: Query<(Entity, &MeshMaterial3d<StandardMaterial>), NewPartsWithoutRelief>,
    materials: Res<Assets<StandardMaterial>>,
) {
    for (entity, material) in &parts {
        if let Some(relief) = materials
            .get(&material.0)
            .and_then(|material| material.normal_map_texture.clone())
        {
            commands.entity(entity).insert(SurfaceRelief(relief));
        }
    }
}

fn toggle_relief(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut shown: ResMut<ReliefShown>,
    mut notice: ResMut<ReliefNoticeTimer>,
) {
    if keyboard.just_pressed(TOGGLE_KEY) {
        shown.0 = !shown.0;
        notice.0 = NOTICE_SECONDS;
    }
}

fn apply_relief(
    shown: Res<ReliefShown>,
    surfaces: Query<(Ref<SurfaceRelief>, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (relief, material) in &surfaces {
        if !shown.is_changed() && !relief.is_added() {
            continue;
        }
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let wanted = shown.0.then(|| relief.0.clone());
        if material.normal_map_texture != wanted {
            material.normal_map_texture = wanted;
        }
    }
}

fn fade_relief_notice(
    time: Res<Time>,
    shown: Res<ReliefShown>,
    mut timer: ResMut<ReliefNoticeTimer>,
    mut notice: Query<(&mut Text, &mut TextColor), With<ReliefNotice>>,
) {
    if timer.0 <= 0.0 {
        return;
    }
    timer.0 = (timer.0 - time.delta_secs()).max(0.0);
    let alpha = (timer.0 / NOTICE_FADE_SECONDS).min(1.0);
    let label = if shown.0 { RELIEF_ON } else { RELIEF_OFF };
    for (mut text, mut color) in &mut notice {
        if text.0 != label {
            text.0 = label.to_string();
        }
        color.0 = TEXT_PRIMARY.with_alpha(alpha);
    }
}
