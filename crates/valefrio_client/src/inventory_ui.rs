use bevy::picking::Pickable;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use valefrio_sim::{
    Container, ContainerId, ContainerKind, EquipmentError, EquipmentItem, EquipmentSlot,
    ItemInstanceId, PlayerCommand, SimulationEvent,
};

use crate::equipment_icons::EquipmentIcons;
use crate::simulation_bridge::{PendingCommands, SimulationOutput, SimulationWorld};

const WINDOW_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.95);
const HEADER_BG: Color = Color::srgb(0.16, 0.11, 0.08);
const BORDER_OUTER: Color = Color::srgb(0.35, 0.28, 0.19);
const SLOT_BG: Color = Color::srgb(0.06, 0.05, 0.05);
const SLOT_HOVER_BG: Color = Color::srgb(0.18, 0.15, 0.12);
const SLOT_PRESS_BG: Color = Color::srgb(0.26, 0.2, 0.14);
const SLOT_BORDER: Color = Color::srgb(0.24, 0.2, 0.16);
const CONNECTOR_COLOR: Color = Color::srgb(0.04, 0.03, 0.03);
const CLOSE_BG: Color = Color::srgb(0.32, 0.12, 0.1);
const CLOSE_HOVER_BG: Color = Color::srgb(0.48, 0.16, 0.14);
const TEXT_PRIMARY: Color = Color::srgb(0.92, 0.87, 0.77);
const TEXT_MUTED: Color = Color::srgb(0.56, 0.51, 0.45);
const TEXT_ACCENT: Color = Color::srgb(0.86, 0.67, 0.34);
const CHEST_OUTER_BORDER: Color = Color::srgb(0.45, 0.43, 0.46);
const CHEST_INNER_BORDER: Color = Color::srgb(0.28, 0.18, 0.11);
const CHEST_HEADER_BG: Color = Color::srgb(0.18, 0.12, 0.08);
const BAG_OUTER_BORDER: Color = Color::srgb(0.48, 0.34, 0.21);
const BAG_INNER_BORDER: Color = Color::srgb(0.24, 0.16, 0.1);
const BAG_HEADER_BG: Color = Color::srgb(0.19, 0.14, 0.09);

const EQUIP_SLOT_SIZE: f32 = 54.0;
const BAG_SLOT_SIZE: f32 = 48.0;
const BAG_COLUMNS: usize = 4;

pub struct InventoryUiPlugin;

impl Plugin for InventoryUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryUiState>()
            .add_systems(Startup, setup_ui)
            .add_systems(Update, (handle_hotkeys, sync_windows).chain());
    }
}

#[derive(Resource, Default)]
pub struct InventoryUiState {
    pub equipment_open: bool,
    pub bag_open: bool,
    panel_positions: HashMap<PanelKind, Vec2>,
    dragging_panel: Option<PanelKind>,
    status_message: Option<String>,
    dirty: bool,
}

impl InventoryUiState {
    pub fn any_open(&self) -> bool {
        self.equipment_open || self.bag_open
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PanelKind {
    Equipment,
    Bag,
    Container,
}

#[derive(Resource)]
struct UiFont(Handle<Font>);

fn ui_text_font(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}

#[derive(Component)]
struct InventoryWindow(PanelKind);

#[derive(Component)]
struct WindowDragHandle(PanelKind);

#[derive(Component)]
struct StatusFooterText;

#[derive(Component)]
struct HudToggleButton(PanelKind);

#[derive(Component)]
struct ClosePanelButton(PanelKind);

#[derive(Component)]
struct SlotInteraction {
    action: Option<SlotAction>,
    hover_label: String,
}

#[derive(Clone, Copy)]
enum SlotAction {
    Unequip(EquipmentSlot),
    BagItem(ItemInstanceId),
    ContainerItem {
        container_id: ContainerId,
        item_id: ItemInstanceId,
    },
}

fn setup_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) {
    let font: Handle<Font> = asset_server.load("fonts/FiraSans-Regular.ttf");
    commands.insert_resource(UiFont(font.clone()));
    commands.insert_resource(EquipmentIcons::build(&mut images));
    commands
        .spawn((
            Name::new("InventoryHudBar"),
            Node {
                position_type: PositionType::Absolute,
                top: px(16.0),
                left: px(16.0),
                column_gap: px(8.0),
                ..default()
            },
        ))
        .with_children(|bar| {
            spawn_hud_button(bar, "[E] Equipamento", PanelKind::Equipment, &font);
            spawn_hud_button(bar, "[I] Alforje", PanelKind::Bag, &font);
        });
}

fn spawn_hud_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    kind: PanelKind,
    font: &Handle<Font>,
) {
    parent
        .spawn((
            HudToggleButton(kind),
            Node {
                padding: UiRect::axes(px(12.0), px(7.0)),
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BackgroundColor(WINDOW_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .observe(on_hud_toggle_click)
        .observe(on_hud_over)
        .observe(on_hud_out)
        .with_child((
            Text::new(label),
            ui_text_font(font, 14.0),
            TextColor(TEXT_PRIMARY),
        ));
}

fn handle_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    simulation: Res<SimulationWorld>,
    mut state: ResMut<InventoryUiState>,
    mut pending: ResMut<PendingCommands>,
) {
    let mut changed = false;
    if keys.just_pressed(KeyCode::KeyE) {
        state.equipment_open = !state.equipment_open;
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyI) || keys.just_pressed(KeyCode::KeyB) {
        state.bag_open = !state.bag_open;
        changed = true;
    }
    if keys.just_pressed(KeyCode::Tab) {
        let open_both = !state.any_open();
        state.equipment_open = open_both;
        state.bag_open = open_both;
        changed = true;
    }
    let container_open = simulation.0.open_container_id().is_some();
    if (state.any_open() || container_open) && keys.just_pressed(KeyCode::Escape) {
        state.equipment_open = false;
        state.bag_open = false;
        state.dragging_panel = None;
        if container_open {
            pending.0.push(PlayerCommand::CloseContainer);
        }
        changed = true;
    }
    if changed {
        state.status_message = None;
        state.dirty = true;
    }
}

fn sync_windows(
    mut commands: Commands,
    mut state: ResMut<InventoryUiState>,
    simulation: Res<SimulationWorld>,
    icons: Res<EquipmentIcons>,
    font: Res<UiFont>,
    mut outputs: MessageReader<SimulationOutput>,
    open_windows: Query<Entity, With<InventoryWindow>>,
) {
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::ItemEquipped { item, .. } => {
                state.status_message = Some(format!("Equipado: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::SlotUnequipped { item, .. } => {
                state.status_message = Some(format!("Guardado: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::ItemDropped { item, .. } if state.any_open() => {
                state.status_message =
                    Some(format!("Largado no chão: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::ItemPickedUp { item, .. } if state.any_open() => {
                state.status_message = Some(format!("Recolhido: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::ContainerOpened { kind, .. } => {
                state.bag_open = true;
                state.status_message = Some(format!("Aberto: {}", kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::ContainerClosed { .. } => {
                state.dirty = true;
            }
            SimulationEvent::ItemDeposited { item, .. } => {
                state.status_message = Some(format!("Guardado: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::ItemWithdrawn { item, .. } => {
                state.status_message = Some(format!("Retirado: {}", item.kind.display_name()));
                state.dirty = true;
            }
            SimulationEvent::EquipmentActionRejected { reason }
                if state.any_open()
                    || !matches!(
                        reason,
                        EquipmentError::NoItemInRange | EquipmentError::NoContainerInRange
                    ) =>
            {
                state.status_message = Some(error_message(reason).to_string());
                state.dirty = true;
            }
            _ => {}
        }
    }
    if !state.dirty {
        return;
    }
    state.dirty = false;
    state.dragging_panel = None;

    for entity in &open_windows {
        commands.entity(entity).despawn();
    }

    if let Some(container) = simulation.0.open_container() {
        spawn_container_window(
            &mut commands,
            container,
            &icons,
            &font.0,
            state.panel_positions.get(&PanelKind::Container).copied(),
            state.status_message.as_deref(),
        );
    }
    if state.bag_open {
        spawn_bag_window(
            &mut commands,
            &simulation,
            &icons,
            &font.0,
            state.panel_positions.get(&PanelKind::Bag).copied(),
            state.status_message.as_deref(),
        );
    }
    if state.equipment_open {
        let right_offset = if state.bag_open { 268.0 } else { 16.0 };
        spawn_equipment_window(
            &mut commands,
            &simulation,
            &icons,
            &font.0,
            right_offset,
            state.panel_positions.get(&PanelKind::Equipment).copied(),
            state.status_message.as_deref(),
        );
    }
}

fn window_position(
    saved: Option<Vec2>,
    default_left: Option<f32>,
    default_right: Option<f32>,
    default_top: f32,
) -> (Val, Val, Val) {
    match saved {
        Some(pos) => (px(pos.x), Val::Auto, px(pos.y)),
        None => (
            default_left.map_or(Val::Auto, px),
            default_right.map_or(Val::Auto, px),
            px(default_top),
        ),
    }
}

fn spawn_equipment_window(
    commands: &mut Commands,
    simulation: &SimulationWorld,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
    right_offset: f32,
    saved_pos: Option<Vec2>,
    status_message: Option<&str>,
) {
    let loadout = &simulation.0.player().loadout;
    let (left, right, top) = window_position(saved_pos, None, Some(right_offset), 16.0);
    commands
        .spawn((
            Name::new("EquipmentWindow"),
            InventoryWindow(PanelKind::Equipment),
            Node {
                position_type: PositionType::Absolute,
                top,
                left,
                right,
                width: px(244.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(WINDOW_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .with_children(|window| {
            spawn_window_header(window, "EQUIPAMENTO", PanelKind::Equipment, font);
            window
                .spawn(Node {
                    padding: UiRect::all(px(14.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(12.0),
                    ..default()
                })
                .with_children(|body| {
                    spawn_equipment_doll(body, loadout, icons, font);
                    spawn_footer_text(
                        body,
                        status_message.unwrap_or("Passe o cursor ou clique em um espaço."),
                        font,
                    );
                });
        });
}

fn spawn_equipment_doll(
    parent: &mut ChildSpawnerCommands,
    loadout: &valefrio_sim::Loadout,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    parent
        .spawn(Node {
            position_type: PositionType::Relative,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(12.0),
            ..default()
        })
        .with_children(|doll| {
            spawn_doll_connectors(doll);
            spawn_equipment_row(
                doll,
                [None, Some(EquipmentSlot::Head), None],
                loadout,
                icons,
                font,
            );
            spawn_equipment_row(
                doll,
                [
                    Some(EquipmentSlot::Weapon),
                    Some(EquipmentSlot::Torso),
                    Some(EquipmentSlot::Shoulders),
                ],
                loadout,
                icons,
                font,
            );
            spawn_equipment_row(
                doll,
                [None, Some(EquipmentSlot::Legs), None],
                loadout,
                icons,
                font,
            );
            spawn_equipment_row(
                doll,
                [Some(EquipmentSlot::Hands), Some(EquipmentSlot::Feet), None],
                loadout,
                icons,
                font,
            );
        });
}

fn spawn_doll_connectors(parent: &mut ChildSpawnerCommands) {
    let bars = [
        (93.0, 27.0, 6.0, 198.0),
        (27.0, 90.0, 138.0, 6.0),
        (24.0, 93.0, 6.0, 132.0),
        (27.0, 222.0, 66.0, 6.0),
    ];
    for (left, top, width, height) in bars {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(width),
                height: px(height),
                ..default()
            },
            BackgroundColor(CONNECTOR_COLOR),
        ));
    }
}

fn spawn_equipment_row(
    parent: &mut ChildSpawnerCommands,
    row: [Option<EquipmentSlot>; 3],
    loadout: &valefrio_sim::Loadout,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    parent
        .spawn(Node {
            column_gap: px(12.0),
            ..default()
        })
        .with_children(|row_node| {
            for cell in row {
                match cell {
                    Some(slot) => {
                        spawn_equipment_slot(row_node, slot, loadout.equipped(slot), icons, font);
                    }
                    None => {
                        row_node.spawn(Node {
                            width: px(EQUIP_SLOT_SIZE),
                            height: px(EQUIP_SLOT_SIZE),
                            ..default()
                        });
                    }
                }
            }
        });
}

fn spawn_equipment_slot(
    parent: &mut ChildSpawnerCommands,
    slot: EquipmentSlot,
    equipped: Option<EquipmentItem>,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let (image, level, action, hover_label) = match equipped {
        Some(item) => (
            icons.item(item.kind),
            Some(item.level),
            Some(SlotAction::Unequip(slot)),
            format!(
                "{}: {} (Nív. {})",
                slot.display_name(),
                item.kind.display_name(),
                item.level
            ),
        ),
        None => (
            icons.silhouette(slot),
            None,
            None,
            format!("{}: — vazio —", slot.display_name()),
        ),
    };
    spawn_icon_slot(
        parent,
        EQUIP_SLOT_SIZE,
        Some(image),
        level,
        action,
        hover_label,
        font,
    );
}

fn spawn_bag_window(
    commands: &mut Commands,
    simulation: &SimulationWorld,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
    saved_pos: Option<Vec2>,
    status_message: Option<&str>,
) {
    let inventory = &simulation.0.player().inventory;
    let items = inventory.items();
    let title = format!("ALFORJE ({}/{})", items.len(), inventory.capacity());
    let container_open = simulation.0.open_container_id().is_some();
    let default_hint = if container_open {
        "Shift + esq.: guardar | Esq.: equipar | Dir.: largar."
    } else {
        "Esq.: equipar | Dir.: largar no chão."
    };
    let (left, right, top) = window_position(saved_pos, None, Some(16.0), 16.0);
    commands
        .spawn((
            Name::new("BagWindow"),
            InventoryWindow(PanelKind::Bag),
            Node {
                position_type: PositionType::Absolute,
                top,
                left,
                right,
                width: px(236.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(WINDOW_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .with_children(|window| {
            spawn_window_header(window, &title, PanelKind::Bag, font);
            window
                .spawn(Node {
                    padding: UiRect::all(px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10.0),
                    ..default()
                })
                .with_children(|body| {
                    spawn_inventory_grid(body, items, inventory.capacity(), |row_node, item| {
                        spawn_bag_slot(row_node, item, icons, font)
                    });
                    spawn_footer_text(body, status_message.unwrap_or(default_hint), font);
                });
        });
}

fn spawn_container_window(
    commands: &mut Commands,
    container: &Container,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
    saved_pos: Option<Vec2>,
    status_message: Option<&str>,
) {
    let items = container.inventory.items();
    let title = format!(
        "{} ({}/{})",
        container.kind.display_name().to_uppercase(),
        items.len(),
        container.inventory.capacity()
    );
    let (outer_border, inner_border, header_bg) = match container.kind {
        ContainerKind::Chest | ContainerKind::Stash => {
            (CHEST_OUTER_BORDER, CHEST_INNER_BORDER, CHEST_HEADER_BG)
        }
        ContainerKind::LootBag => (BAG_OUTER_BORDER, BAG_INNER_BORDER, BAG_HEADER_BG),
    };
    let container_id = container.id;
    let icon = icons.container(container.kind);
    let (left, right, top) = window_position(saved_pos, Some(16.0), None, 58.0);

    commands
        .spawn((
            Name::new("ContainerWindow"),
            InventoryWindow(PanelKind::Container),
            Node {
                position_type: PositionType::Absolute,
                top,
                left,
                right,
                width: px(244.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(3.0)),
                ..default()
            },
            BackgroundColor(WINDOW_BG),
            BorderColor::all(outer_border),
        ))
        .with_children(|frame| {
            frame
                .spawn((
                    Node {
                        width: percent(100.0),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(2.0)),
                        ..default()
                    },
                    BorderColor::all(inner_border),
                ))
                .with_children(|window| {
                    spawn_themed_window_header(
                        window,
                        &title,
                        PanelKind::Container,
                        Some(icon),
                        header_bg,
                        outer_border,
                        font,
                    );
                    window
                        .spawn(Node {
                            padding: UiRect::all(px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(10.0),
                            ..default()
                        })
                        .with_children(|body| {
                            spawn_inventory_grid(
                                body,
                                items,
                                container.inventory.capacity(),
                                |row_node, item| {
                                    spawn_container_slot(row_node, container_id, item, icons, font);
                                },
                            );
                            spawn_footer_text(
                                body,
                                status_message
                                    .unwrap_or("Shift + clique esq.: mover para o alforje."),
                                font,
                            );
                        });
                });
        });
}

fn spawn_inventory_grid(
    parent: &mut ChildSpawnerCommands,
    items: &[EquipmentItem],
    capacity: usize,
    mut spawn_cell: impl FnMut(&mut ChildSpawnerCommands, Option<EquipmentItem>),
) {
    let rows = capacity.div_ceil(BAG_COLUMNS);
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4.0),
            ..default()
        })
        .with_children(|grid| {
            for row in 0..rows {
                grid.spawn(Node {
                    column_gap: px(4.0),
                    ..default()
                })
                .with_children(|row_node| {
                    for col in 0..BAG_COLUMNS {
                        let index = row * BAG_COLUMNS + col;
                        if index < capacity {
                            spawn_cell(row_node, items.get(index).copied());
                        }
                    }
                });
            }
        });
}

fn spawn_container_slot(
    parent: &mut ChildSpawnerCommands,
    container_id: ContainerId,
    item: Option<EquipmentItem>,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let (image, level, action, hover_label) = match item {
        Some(item) => (
            Some(icons.item(item.kind)),
            Some(item.level),
            Some(SlotAction::ContainerItem {
                container_id,
                item_id: item.id,
            }),
            format!(
                "{} (Nív. {}) — {} [Shift+esq.: pegar]",
                item.kind.display_name(),
                item.level,
                item.slot().display_name()
            ),
        ),
        None => (None, None, None, "Espaço vazio.".to_string()),
    };
    spawn_icon_slot(
        parent,
        BAG_SLOT_SIZE,
        image,
        level,
        action,
        hover_label,
        font,
    );
}

fn spawn_bag_slot(
    parent: &mut ChildSpawnerCommands,
    item: Option<EquipmentItem>,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let (image, level, action, hover_label) = match item {
        Some(item) => (
            Some(icons.item(item.kind)),
            Some(item.level),
            Some(SlotAction::BagItem(item.id)),
            format!(
                "{} (Nív. {}) — {} [Dir.: largar]",
                item.kind.display_name(),
                item.level,
                item.slot().display_name()
            ),
        ),
        None => (None, None, None, "Espaço vazio no alforje.".to_string()),
    };
    spawn_icon_slot(
        parent,
        BAG_SLOT_SIZE,
        image,
        level,
        action,
        hover_label,
        font,
    );
}

fn spawn_icon_slot(
    parent: &mut ChildSpawnerCommands,
    size: f32,
    image: Option<Handle<Image>>,
    level: Option<u8>,
    action: Option<SlotAction>,
    hover_label: String,
    font: &Handle<Font>,
) {
    let mut slot = parent.spawn((
        SlotInteraction {
            action,
            hover_label,
        },
        Node {
            width: px(size),
            height: px(size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.0)),
            ..default()
        },
        BackgroundColor(SLOT_BG),
        BorderColor::all(SLOT_BORDER),
    ));
    slot.observe(on_slot_click)
        .observe(on_slot_over)
        .observe(on_slot_out)
        .observe(on_slot_press);
    if let Some(handle) = image {
        let icon_px = size - 10.0;
        slot.with_children(|cell| {
            cell.spawn((
                ImageNode::new(handle),
                Node {
                    width: px(icon_px),
                    height: px(icon_px),
                    ..default()
                },
            ));
            if let Some(level) = level {
                cell.spawn((
                    Text::new(format!("N{level}")),
                    ui_text_font(font, 10.0),
                    TextColor(TEXT_ACCENT),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(3.0),
                        bottom: px(1.0),
                        ..default()
                    },
                ));
            }
        });
    }
}

fn spawn_window_header(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    kind: PanelKind,
    font: &Handle<Font>,
) {
    spawn_themed_window_header(parent, title, kind, None, HEADER_BG, BORDER_OUTER, font);
}

fn spawn_themed_window_header(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    kind: PanelKind,
    icon: Option<Handle<Image>>,
    header_bg: Color,
    border_color: Color,
    font: &Handle<Font>,
) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                padding: UiRect::right(px(8.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(1.0)),
                ..default()
            },
            BackgroundColor(header_bg),
            BorderColor::all(border_color),
        ))
        .with_children(|header| {
            header
                .spawn((
                    WindowDragHandle(kind),
                    Node {
                        flex_grow: 1.0,
                        padding: UiRect::axes(px(10.0), px(6.0)),
                        column_gap: px(6.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .observe(on_header_drag_start)
                .observe(on_header_drag)
                .observe(on_header_drag_end)
                .with_children(|left| {
                    if let Some(handle) = icon {
                        left.spawn((
                            ImageNode::new(handle),
                            Pickable::IGNORE,
                            Node {
                                width: px(20.0),
                                height: px(20.0),
                                ..default()
                            },
                        ));
                    }
                    left.spawn((
                        Text::new(title),
                        Pickable::IGNORE,
                        ui_text_font(font, 15.0),
                        TextColor(TEXT_ACCENT),
                    ));
                });
            header
                .spawn((
                    ClosePanelButton(kind),
                    Node {
                        width: px(22.0),
                        height: px(22.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BackgroundColor(CLOSE_BG),
                    BorderColor::all(border_color),
                ))
                .observe(on_close_click)
                .observe(on_close_over)
                .observe(on_close_out)
                .with_child((
                    Text::new("X"),
                    ui_text_font(font, 13.0),
                    TextColor(TEXT_PRIMARY),
                ));
        });
}

fn spawn_footer_text(parent: &mut ChildSpawnerCommands, text: &str, font: &Handle<Font>) {
    parent.spawn((
        StatusFooterText,
        Text::new(text),
        ui_text_font(font, 12.0),
        TextColor(TEXT_MUTED),
    ));
}

fn on_hud_toggle_click(
    click: On<PointerClick>,
    buttons: Query<&HudToggleButton>,
    mut state: ResMut<InventoryUiState>,
) {
    let Ok(HudToggleButton(kind)) = buttons.get(click.event_target()) else {
        return;
    };
    match kind {
        PanelKind::Equipment => state.equipment_open = !state.equipment_open,
        PanelKind::Bag => state.bag_open = !state.bag_open,
        PanelKind::Container => return,
    }
    state.status_message = None;
    state.dirty = true;
}

fn on_hud_over(
    over: On<PointerOver>,
    mut backgrounds: Query<&mut BackgroundColor, With<HudToggleButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(over.event_target()) {
        bg.0 = SLOT_HOVER_BG;
    }
}

fn on_hud_out(
    out: On<PointerOut>,
    mut backgrounds: Query<&mut BackgroundColor, With<HudToggleButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(out.event_target()) {
        bg.0 = WINDOW_BG;
    }
}

fn on_close_click(
    click: On<PointerClick>,
    buttons: Query<&ClosePanelButton>,
    mut state: ResMut<InventoryUiState>,
    mut pending: ResMut<PendingCommands>,
) {
    let Ok(ClosePanelButton(kind)) = buttons.get(click.event_target()) else {
        return;
    };
    match kind {
        PanelKind::Equipment => state.equipment_open = false,
        PanelKind::Bag => state.bag_open = false,
        PanelKind::Container => pending.0.push(PlayerCommand::CloseContainer),
    }
    state.dirty = true;
}

fn on_close_over(
    over: On<PointerOver>,
    mut backgrounds: Query<&mut BackgroundColor, With<ClosePanelButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(over.event_target()) {
        bg.0 = CLOSE_HOVER_BG;
    }
}

fn on_close_out(
    out: On<PointerOut>,
    mut backgrounds: Query<&mut BackgroundColor, With<ClosePanelButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(out.event_target()) {
        bg.0 = CLOSE_BG;
    }
}

fn on_header_drag_start(
    start: On<PointerDragStart>,
    keys: Res<ButtonInput<KeyCode>>,
    handles: Query<&WindowDragHandle>,
    windows: Query<(&InventoryWindow, &Node, &ComputedNode)>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<InventoryUiState>,
) {
    if start.button != PointerButton::Primary
        || !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    {
        return;
    }
    let Ok(WindowDragHandle(kind)) = handles.get(start.event_target()) else {
        return;
    };
    let kind = *kind;
    if !state.panel_positions.contains_key(&kind) {
        let win_width = primary_window
            .single()
            .map(|window| window.width())
            .unwrap_or(1280.0);
        if let Some((_, node, computed)) = windows.iter().find(|(win, _, _)| win.0 == kind) {
            let panel_size = computed_logical_size(computed, kind);
            let x = match (node.left, node.right) {
                (Val::Px(left), _) => left,
                (_, Val::Px(right)) => (win_width - right - panel_size.x).max(0.0),
                _ => 16.0,
            };
            let y = match node.top {
                Val::Px(top) => top,
                _ => 16.0,
            };
            state.panel_positions.insert(kind, Vec2::new(x, y));
        }
    }
    state.dragging_panel = Some(kind);
}

fn on_header_drag(
    drag: On<PointerDrag>,
    handles: Query<&WindowDragHandle>,
    mut windows: Query<(&InventoryWindow, &mut Node, &ComputedNode)>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<InventoryUiState>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    let Ok(WindowDragHandle(kind)) = handles.get(drag.event_target()) else {
        return;
    };
    let kind = *kind;
    if state.dragging_panel != Some(kind) {
        return;
    }
    let Some(current) = state.panel_positions.get(&kind).copied() else {
        return;
    };
    let win_size = primary_window
        .single()
        .map(|window| Vec2::new(window.width(), window.height()))
        .unwrap_or(Vec2::new(1280.0, 720.0));
    let Some((_, mut node, computed)) = windows.iter_mut().find(|(win, _, _)| win.0 == kind) else {
        return;
    };
    let panel_size = computed_logical_size(computed, kind);
    let max_pos = (win_size - panel_size).max(Vec2::ZERO);
    let next = (current + drag.delta).clamp(Vec2::ZERO, max_pos);
    state.panel_positions.insert(kind, next);
    node.left = px(next.x);
    node.top = px(next.y);
    node.right = Val::Auto;
}

fn on_header_drag_end(
    end: On<PointerDragEnd>,
    handles: Query<&WindowDragHandle>,
    mut state: ResMut<InventoryUiState>,
) {
    let Ok(WindowDragHandle(kind)) = handles.get(end.event_target()) else {
        return;
    };
    if state.dragging_panel == Some(*kind) {
        state.dragging_panel = None;
    }
}

fn computed_logical_size(computed: &ComputedNode, kind: PanelKind) -> Vec2 {
    let size = computed.size() * computed.inverse_scale_factor;
    if size.x > 0.0 && size.y > 0.0 {
        return size;
    }
    let fallback_width = match kind {
        PanelKind::Equipment | PanelKind::Container => 244.0,
        PanelKind::Bag => 236.0,
    };
    Vec2::new(fallback_width, 260.0)
}

fn on_slot_click(
    click: On<PointerClick>,
    keys: Res<ButtonInput<KeyCode>>,
    simulation: Res<SimulationWorld>,
    slots: Query<&SlotInteraction>,
    mut pending: ResMut<PendingCommands>,
) {
    let Ok(slot) = slots.get(click.event_target()) else {
        return;
    };
    let Some(action) = slot.action else {
        return;
    };
    let shift_held = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    match action {
        SlotAction::Unequip(slot) => {
            if click.button == PointerButton::Primary {
                pending.0.push(PlayerCommand::UnequipSlot { slot });
            }
        }
        SlotAction::BagItem(item_id) => match click.button {
            PointerButton::Primary => {
                if shift_held && let Some(container_id) = simulation.0.open_container_id() {
                    pending.0.push(PlayerCommand::DepositToContainer {
                        container_id,
                        item_id,
                    });
                } else {
                    pending.0.push(PlayerCommand::EquipItem { item_id });
                }
            }
            PointerButton::Secondary => pending.0.push(PlayerCommand::DropItem { item_id }),
            _ => {}
        },
        SlotAction::ContainerItem {
            container_id,
            item_id,
        } => {
            if click.button == PointerButton::Primary && shift_held {
                pending.0.push(PlayerCommand::WithdrawFromContainer {
                    container_id,
                    item_id,
                });
            }
        }
    }
}

fn on_slot_over(
    over: On<PointerOver>,
    mut slots: Query<(&SlotInteraction, &mut BackgroundColor)>,
    mut footers: Query<&mut Text, With<StatusFooterText>>,
) {
    let Ok((slot, mut bg)) = slots.get_mut(over.event_target()) else {
        return;
    };
    bg.0 = SLOT_HOVER_BG;
    for mut footer in &mut footers {
        footer.0 = slot.hover_label.clone();
    }
}

fn on_slot_out(
    out: On<PointerOut>,
    mut backgrounds: Query<&mut BackgroundColor, With<SlotInteraction>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(out.event_target()) {
        bg.0 = SLOT_BG;
    }
}

fn on_slot_press(
    press: On<PointerPress>,
    mut backgrounds: Query<&mut BackgroundColor, With<SlotInteraction>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(press.event_target()) {
        bg.0 = SLOT_PRESS_BG;
    }
}

const fn error_message(error: EquipmentError) -> &'static str {
    match error {
        EquipmentError::ItemNotInInventory => "Item não encontrado no alforje.",
        EquipmentError::SlotEmpty => "Espaço já está vazio.",
        EquipmentError::InventoryFull => "O alforje está cheio.",
        EquipmentError::PlayerBusy => "Não é possível trocar durante o golpe.",
        EquipmentError::NoItemInRange => "Nenhum item por perto para pegar.",
        EquipmentError::NoContainerInRange => "Nenhum baú ou sacola por perto.",
        EquipmentError::ContainerNotOpen => "O compartimento foi fechado.",
        EquipmentError::ContainerFull => "Este compartimento está cheio.",
        EquipmentError::ItemNotInContainer => "Item não encontrado no compartimento.",
    }
}
