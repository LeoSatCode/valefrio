use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{
    Slider, SliderDragState, SliderPrecision, SliderRange, SliderStep, SliderThumb, SliderValue,
    TrackClick, ValueChange,
};

use crate::audio_mixer::{AudioMixer, SoundCategory, VolumeControl};
use crate::inventory_ui::{InventoryUiState, handle_hotkeys};
use crate::session::RestartRequested;
use crate::simulation_bridge::SimulationWorld;
use crate::ui_theme::{
    BORDER_OUTER, CHEST_HEADER_BG, CHEST_INNER_BORDER, CLOSE_BG, CLOSE_HOVER_BG, SLOT_BG,
    SLOT_BORDER, SLOT_HOVER_BG, TEXT_ACCENT, TEXT_MUTED, TEXT_PRIMARY, UI_FONT_PATH, WINDOW_BG,
    ui_text_font,
};

const BACKDROP_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
const MENU_Z_INDEX: i32 = 50;
const TRAVEL_KEY: KeyCode = KeyCode::F5;
const TRAVEL_MENU_WIDTH: f32 = 300.0;
const MAIN_MENU_WIDTH: f32 = 300.0;
const AUDIO_MENU_WIDTH: f32 = 360.0;
const SLIDER_HEIGHT: f32 = 18.0;
const TRACK_HEIGHT: f32 = 8.0;
const THUMB_WIDTH: f32 = 10.0;
const PERCENT_MAX: f32 = 100.0;
const SLIDER_STEP: f32 = 5.0;
const FILL_COLOR: Color = Color::srgb(0.55, 0.38, 0.17);
const DIVIDER_COLOR: Color = Color::srgba(0.35, 0.28, 0.19, 0.55);
const THUMB_ACTIVE_COLOR: Color = Color::srgb(1.0, 0.84, 0.52);

pub struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseMenuState>()
            .add_systems(Startup, load_menu_font)
            .add_systems(
                Update,
                (
                    toggle_pause_menu.before(handle_hotkeys),
                    sync_pause_menu,
                    sync_volume_sliders,
                )
                    .chain(),
            );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseMenuScreen {
    Main,
    AudioSettings,
    Travel,
}

#[derive(Resource, Default)]
pub struct PauseMenuState {
    screen: Option<PauseMenuScreen>,
    dirty: bool,
}

impl PauseMenuState {
    pub fn is_open(&self) -> bool {
        self.screen.is_some()
    }

    pub fn show(&mut self, screen: Option<PauseMenuScreen>) {
        self.screen = screen;
        self.dirty = true;
    }
}

pub fn pause_menu_closed(state: Res<PauseMenuState>) -> bool {
    !state.is_open()
}

#[derive(Resource)]
struct MenuFont(Handle<Font>);

#[derive(Component)]
struct PauseMenuRoot;

#[derive(Component, Clone, Copy)]
enum MenuButton {
    TravelToCheckpoint,
    TravelToBeginning,
    TravelToRefuge,
    OpenTravel,
    OpenAudioSettings,
    Back,
    Close,
}

#[derive(Component, Clone, Copy)]
struct VolumeSlider(VolumeControl);

#[derive(Component)]
struct VolumeThumb;

#[derive(Component)]
struct VolumeFill;

#[derive(Component)]
struct VolumeLabel(VolumeControl);

fn load_menu_font(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(MenuFont(asset_server.load(UI_FONT_PATH)));
}

fn toggle_pause_menu(
    keys: Res<ButtonInput<KeyCode>>,
    inventory_ui: Res<InventoryUiState>,
    simulation: Res<SimulationWorld>,
    mut state: ResMut<PauseMenuState>,
) {
    if keys.just_pressed(TRAVEL_KEY) {
        let next = match state.screen {
            Some(PauseMenuScreen::Travel) => None,
            _ => Some(PauseMenuScreen::Travel),
        };
        state.show(next);
        return;
    }
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    let next = match state.screen {
        Some(PauseMenuScreen::AudioSettings | PauseMenuScreen::Travel) => {
            Some(PauseMenuScreen::Main)
        }
        Some(PauseMenuScreen::Main) => None,
        None if inventory_ui.any_open() || simulation.0.open_container_id().is_some() => return,
        None => Some(PauseMenuScreen::Main),
    };
    state.show(next);
}

fn sync_pause_menu(
    mut commands: Commands,
    mut state: ResMut<PauseMenuState>,
    roots: Query<Entity, With<PauseMenuRoot>>,
    font: Res<MenuFont>,
    mut mixer: ResMut<AudioMixer>,
) {
    if !state.dirty {
        return;
    }
    state.dirty = false;
    if state.screen != Some(PauseMenuScreen::AudioSettings) && mixer.has_unsaved_changes() {
        mixer.save();
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(screen) = state.screen else {
        return;
    };
    commands
        .spawn((
            Name::new("PauseMenu"),
            PauseMenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.0),
                height: percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BACKDROP_COLOR),
            GlobalZIndex(MENU_Z_INDEX),
        ))
        .with_children(|backdrop| match screen {
            PauseMenuScreen::Main => spawn_main_screen(backdrop, &font.0),
            PauseMenuScreen::AudioSettings => spawn_audio_screen(backdrop, &mixer, &font.0),
            PauseMenuScreen::Travel => spawn_travel_screen(backdrop, &font.0),
        });
}

fn spawn_main_screen(parent: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    spawn_menu_window(parent, "PAUSA", MAIN_MENU_WIDTH, font, |body| {
        spawn_menu_button(
            body,
            "Configurações de Áudio",
            MenuButton::OpenAudioSettings,
            font,
        );
        spawn_menu_button(body, "Viagem", MenuButton::OpenTravel, font);
        spawn_footer_hint(body, "[ESC] Retornar ao jogo    [F5] Viagem", font);
    });
}

fn spawn_travel_screen(parent: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    spawn_menu_window(parent, "VIAGEM", TRAVEL_MENU_WIDTH, font, |body| {
        spawn_menu_button(
            body,
            "Ponto de Retorno",
            MenuButton::TravelToCheckpoint,
            font,
        );
        spawn_menu_button(
            body,
            "Início da Jornada",
            MenuButton::TravelToBeginning,
            font,
        );
        spawn_menu_button(body, "Última Luz", MenuButton::TravelToRefuge, font);
        spawn_menu_button(body, "Voltar", MenuButton::Back, font);
        spawn_footer_hint(body, "[ESC] Voltar", font);
    });
}

fn spawn_audio_screen(parent: &mut ChildSpawnerCommands, mixer: &AudioMixer, font: &Handle<Font>) {
    spawn_menu_window(
        parent,
        "CONFIGURAÇÕES DE ÁUDIO",
        AUDIO_MENU_WIDTH,
        font,
        |body| {
            let master = VolumeControl::Master;
            spawn_volume_row(body, master, mixer.level(master), font);
            spawn_divider(body);
            for category in SoundCategory::ALL {
                let control = VolumeControl::Category(category);
                spawn_volume_row(body, control, mixer.level(control), font);
            }
            spawn_menu_button(body, "Voltar", MenuButton::Back, font);
            spawn_footer_hint(body, "[ESC] Voltar", font);
        },
    );
}

fn spawn_menu_window(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    width: f32,
    font: &Handle<Font>,
    spawn_body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(WINDOW_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .with_children(|frame| {
            frame
                .spawn((
                    Node {
                        width: percent(100.0),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BorderColor::all(CHEST_INNER_BORDER),
                ))
                .with_children(|window| {
                    spawn_menu_header(window, title, font);
                    window
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(px(14.0)),
                            row_gap: px(12.0),
                            ..default()
                        })
                        .with_children(spawn_body);
                });
        });
}

fn spawn_menu_header(parent: &mut ChildSpawnerCommands, title: &str, font: &Handle<Font>) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                padding: UiRect::new(px(10.0), px(8.0), px(6.0), px(6.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(1.0)),
                ..default()
            },
            BackgroundColor(CHEST_HEADER_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .with_children(|header| {
            header.spawn((
                Text::new(title),
                ui_text_font(font, 15.0),
                TextColor(TEXT_ACCENT),
            ));
            header
                .spawn((
                    MenuButton::Close,
                    Node {
                        width: px(22.0),
                        height: px(22.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BackgroundColor(CLOSE_BG),
                    BorderColor::all(BORDER_OUTER),
                ))
                .observe(on_menu_button_click)
                .observe(on_close_button_over)
                .observe(on_close_button_out)
                .with_child((
                    Text::new("X"),
                    ui_text_font(font, 13.0),
                    TextColor(TEXT_PRIMARY),
                    Pickable::IGNORE,
                ));
        });
}

fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: MenuButton,
    font: &Handle<Font>,
) {
    parent
        .spawn((
            action,
            Node {
                width: percent(100.0),
                padding: UiRect::axes(px(12.0), px(9.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BackgroundColor(SLOT_BG),
            BorderColor::all(SLOT_BORDER),
        ))
        .observe(on_menu_button_click)
        .observe(on_menu_button_over)
        .observe(on_menu_button_out)
        .with_child((
            Text::new(label),
            ui_text_font(font, 14.0),
            TextColor(TEXT_PRIMARY),
            Pickable::IGNORE,
        ));
}

fn spawn_footer_hint(parent: &mut ChildSpawnerCommands, hint: &str, font: &Handle<Font>) {
    parent
        .spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            Text::new(hint),
            ui_text_font(font, 11.0),
            TextColor(TEXT_MUTED),
        ));
}

fn spawn_volume_row(
    parent: &mut ChildSpawnerCommands,
    control: VolumeControl,
    level: f32,
    font: &Handle<Font>,
) {
    let percent_value = (level * PERCENT_MAX).round();
    parent
        .spawn(Node {
            width: percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|labels| {
                labels.spawn((
                    Text::new(control.display_name()),
                    ui_text_font(font, 13.0),
                    TextColor(TEXT_PRIMARY),
                ));
                labels.spawn((
                    VolumeLabel(control),
                    Text::new(volume_text(percent_value)),
                    ui_text_font(font, 13.0),
                    TextColor(TEXT_ACCENT),
                ));
            });
            spawn_volume_slider(row, control, percent_value);
        });
}

fn spawn_volume_slider(parent: &mut ChildSpawnerCommands, control: VolumeControl, value: f32) {
    parent
        .spawn((
            VolumeSlider(control),
            Node {
                width: percent(100.0),
                height: px(SLIDER_HEIGHT),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Hovered::default(),
            Slider {
                track_click: TrackClick::Snap,
                ..default()
            },
            SliderValue(value),
            SliderRange::new(0.0, PERCENT_MAX),
            SliderStep(SLIDER_STEP),
            SliderPrecision(0),
        ))
        .observe(on_volume_change)
        .with_children(|slider| {
            slider
                .spawn((
                    Node {
                        width: percent(100.0),
                        height: px(TRACK_HEIGHT),
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BackgroundColor(SLOT_BG),
                    BorderColor::all(SLOT_BORDER),
                ))
                .with_child((
                    VolumeFill,
                    Node {
                        width: percent(value),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(FILL_COLOR),
                ));
            slider
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    right: px(THUMB_WIDTH),
                    top: px(0.0),
                    bottom: px(0.0),
                    ..default()
                })
                .with_child((
                    VolumeThumb,
                    SliderThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(value),
                        width: px(THUMB_WIDTH),
                        height: percent(100.0),
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BackgroundColor(TEXT_ACCENT),
                    BorderColor::all(CHEST_HEADER_BG),
                ));
        });
}

fn spawn_divider(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            width: percent(100.0),
            height: px(1.0),
            ..default()
        },
        BackgroundColor(DIVIDER_COLOR),
    ));
}

fn volume_text(percent_value: f32) -> String {
    format!("{percent_value:.0}%")
}

fn on_volume_change(
    change: On<ValueChange<f32>>,
    sliders: Query<&VolumeSlider>,
    mut commands: Commands,
    mut mixer: ResMut<AudioMixer>,
) {
    let Ok(VolumeSlider(control)) = sliders.get(change.source) else {
        return;
    };
    commands
        .entity(change.source)
        .insert(SliderValue(change.value));
    mixer.set_level(*control, change.value / PERCENT_MAX);
}

type ChangedSliderFilter = Or<(
    Changed<SliderValue>,
    Changed<Hovered>,
    Changed<SliderDragState>,
)>;

type VolumeSliderState<'a> = (
    Entity,
    &'a VolumeSlider,
    &'a SliderValue,
    &'a SliderRange,
    &'a Hovered,
    &'a SliderDragState,
);

type ThumbOnlyFilter = (With<VolumeThumb>, Without<VolumeFill>);

fn sync_volume_sliders(
    sliders: Query<VolumeSliderState, ChangedSliderFilter>,
    children: Query<&Children>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor), ThumbOnlyFilter>,
    mut fills: Query<&mut Node, (With<VolumeFill>, Without<VolumeThumb>)>,
    mut labels: Query<(&VolumeLabel, &mut Text)>,
) {
    for (slider, VolumeSlider(control), value, range, hovered, drag) in &sliders {
        let position = percent(range.thumb_position(value.0) * PERCENT_MAX);
        let active = hovered.0 || drag.dragging;
        for descendant in children.iter_descendants(slider) {
            if let Ok((mut node, mut background)) = thumbs.get_mut(descendant) {
                node.left = position;
                background.0 = if active {
                    THUMB_ACTIVE_COLOR
                } else {
                    TEXT_ACCENT
                };
            }
            if let Ok(mut node) = fills.get_mut(descendant) {
                node.width = position;
            }
        }
        for (label, mut text) in &mut labels {
            if label.0 == *control {
                **text = volume_text(value.0);
            }
        }
    }
}

fn on_menu_button_click(
    click: On<PointerClick>,
    buttons: Query<&MenuButton>,
    mut state: ResMut<PauseMenuState>,
    mut restarts: MessageWriter<RestartRequested>,
) {
    let Ok(button) = buttons.get(click.event_target()) else {
        return;
    };
    let next = match button {
        MenuButton::TravelToBeginning => {
            restarts.write(RestartRequested::FromBeginning);
            None
        }
        MenuButton::TravelToCheckpoint => {
            restarts.write(RestartRequested::AtCheckpoint);
            None
        }
        MenuButton::TravelToRefuge => {
            restarts.write(RestartRequested::AtRefuge);
            None
        }
        MenuButton::OpenTravel => Some(PauseMenuScreen::Travel),
        MenuButton::OpenAudioSettings => Some(PauseMenuScreen::AudioSettings),
        MenuButton::Back => Some(PauseMenuScreen::Main),
        MenuButton::Close => None,
    };
    state.show(next);
}

fn on_menu_button_over(
    over: On<PointerOver>,
    mut buttons: Query<(&mut BackgroundColor, &mut BorderColor), With<MenuButton>>,
) {
    if let Ok((mut background, mut border)) = buttons.get_mut(over.event_target()) {
        background.0 = SLOT_HOVER_BG;
        *border = BorderColor::all(TEXT_ACCENT);
    }
}

fn on_menu_button_out(
    out: On<PointerOut>,
    mut buttons: Query<(&mut BackgroundColor, &mut BorderColor), With<MenuButton>>,
) {
    if let Ok((mut background, mut border)) = buttons.get_mut(out.event_target()) {
        background.0 = SLOT_BG;
        *border = BorderColor::all(SLOT_BORDER);
    }
}

fn on_close_button_over(
    over: On<PointerOver>,
    mut buttons: Query<&mut BackgroundColor, With<MenuButton>>,
) {
    if let Ok(mut background) = buttons.get_mut(over.event_target()) {
        background.0 = CLOSE_HOVER_BG;
    }
}

fn on_close_button_out(
    out: On<PointerOut>,
    mut buttons: Query<&mut BackgroundColor, With<MenuButton>>,
) {
    if let Ok(mut background) = buttons.get_mut(out.event_target()) {
        background.0 = CLOSE_BG;
    }
}
