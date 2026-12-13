use bevy::ecs::system::SystemParam;
use bevy::picking::Pickable;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use valefrio_sim::{
    Container, ContainerId, ContainerKind, EquipmentError, EquipmentItem, EquipmentSlot,
    ItemCategory, ItemInstanceId, PlayerCommand, SimulationEvent,
};

use crate::equipment_icons::EquipmentIcons;
use crate::pause_menu::pause_menu_closed;
use crate::session::{SessionSet, session_started};
use crate::simulation_bridge::{PendingCommands, SimulationOutput, SimulationWorld};
use crate::ui_theme::{
    BORDER_OUTER, CHEST_HEADER_BG, CHEST_INNER_BORDER, CHEST_OUTER_BORDER, CLOSE_BG,
    CLOSE_HOVER_BG, HEADER_BG, SLOT_BG, SLOT_BORDER, SLOT_HOVER_BG, SLOT_PRESS_BG, TEXT_ACCENT,
    TEXT_MUTED, TEXT_PRIMARY, UI_FONT_PATH, WINDOW_BG, ui_text_font,
};

const CONNECTOR_COLOR: Color = Color::srgb(0.04, 0.03, 0.03);
const BAG_OUTER_BORDER: Color = Color::srgb(0.48, 0.34, 0.21);
const BAG_INNER_BORDER: Color = Color::srgb(0.24, 0.16, 0.1);
const BAG_HEADER_BG: Color = Color::srgb(0.19, 0.14, 0.09);

const EQUIP_SLOT_SIZE: f32 = 54.0;
const BAG_SLOT_SIZE: f32 = 48.0;
const BAG_COLUMNS: usize = 4;
const DRAG_START_DISTANCE: f32 = 6.0;
const DRAG_GHOST_SIZE: f32 = 44.0;
const DROP_OUTSIDE_BORDER: Color = Color::srgb(0.75, 0.25, 0.18);
const DROP_TARGET_BORDER: Color = Color::srgb(0.86, 0.67, 0.34);

pub struct InventoryUiPlugin;

impl Plugin for InventoryUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryUiState>()
            .add_systems(Startup, setup_ui)
            .add_systems(
                Update,
                close_windows_for_new_session
                    .in_set(SessionSet::Respawn)
                    .run_if(session_started),
            )
            .add_systems(
                Update,
                (
                    handle_hotkeys.run_if(pause_menu_closed),
                    sync_windows,
                    sync_drag_visuals,
                )
                    .chain(),
            );
    }
}

#[derive(Resource, Default)]
pub struct InventoryUiState {
    pub equipment_open: bool,
    pub bag_open: bool,
    bag_view_mode: BagViewMode,
    panel_positions: HashMap<PanelKind, Vec2>,
    dragging_panel: Option<PanelKind>,
    dragging_item: Option<DraggedItem>,
    suppress_slot_click: bool,
    dirty: bool,
}

fn close_windows_for_new_session(mut state: ResMut<InventoryUiState>) {
    state.equipment_open = false;
    state.bag_open = false;
    state.dragging_panel = None;
    state.dragging_item = None;
    state.suppress_slot_click = false;
    state.dirty = true;
}

impl InventoryUiState {
    pub fn any_open(&self) -> bool {
        self.equipment_open || self.bag_open
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum BagViewMode {
    #[default]
    Mixed,
    Categorized,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PanelKind {
    Equipment,
    Bag,
    Container,
}

#[derive(Resource)]
struct UiFont(Handle<Font>);

#[derive(Component)]
struct InventoryWindow(PanelKind);

#[derive(Component)]
struct WindowBaseBorder(Color);

#[derive(Component)]
struct WindowDragHandle(PanelKind);

#[derive(Component)]
struct DragGhost;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SlotTarget {
    Bag(usize),
    Container {
        container_id: ContainerId,
        index: usize,
    },
    Equipment(EquipmentSlot),
}

impl SlotTarget {
    const fn panel(self) -> PanelKind {
        match self {
            Self::Bag(_) => PanelKind::Bag,
            Self::Container { .. } => PanelKind::Container,
            Self::Equipment(_) => PanelKind::Equipment,
        }
    }
}

#[derive(Clone, Copy)]
struct DraggedItem {
    source: SlotAction,
    item: EquipmentItem,
    cursor: Vec2,
    activated: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DropZone {
    Slot(SlotTarget),
    Panel(PanelKind),
    OtherUi,
    OutsideUi,
}

#[derive(SystemParam)]
struct UiDropTarget<'w, 's> {
    hover_map: Res<'w, HoverMap>,
    parents: Query<'w, 's, &'static ChildOf>,
    slots: Query<'w, 's, &'static SlotTarget>,
    windows: Query<'w, 's, &'static InventoryWindow>,
    ui_nodes: Query<'w, 's, (), With<Node>>,
}

impl UiDropTarget<'_, '_> {
    fn current(&self) -> DropZone {
        let Some(hits) = self.hover_map.get(&PointerId::Mouse) else {
            return DropZone::OutsideUi;
        };
        let mut found_panel = None;
        let mut over_other_ui = false;
        for &entity in hits.keys() {
            if !self.ui_nodes.contains(entity) {
                continue;
            }
            if let Some(target) = self.ancestor_slot(entity) {
                return DropZone::Slot(target);
            }
            if found_panel.is_none() {
                found_panel = self.ancestor_panel(entity);
            }
            over_other_ui = true;
        }
        if let Some(panel) = found_panel {
            DropZone::Panel(panel)
        } else if over_other_ui {
            DropZone::OtherUi
        } else {
            DropZone::OutsideUi
        }
    }

    fn ancestor_slot(&self, mut entity: Entity) -> Option<SlotTarget> {
        loop {
            if let Ok(target) = self.slots.get(entity) {
                return Some(*target);
            }
            let Ok(parent) = self.parents.get(entity) else {
                return None;
            };
            entity = parent.parent();
        }
    }

    fn ancestor_panel(&self, mut entity: Entity) -> Option<PanelKind> {
        loop {
            if let Ok(window) = self.windows.get(entity) {
                return Some(window.0);
            }
            let Ok(parent) = self.parents.get(entity) else {
                return None;
            };
            entity = parent.parent();
        }
    }
}

#[derive(SystemParam)]
struct DragVisualAssets<'w> {
    icons: Res<'w, EquipmentIcons>,
    font: Res<'w, UiFont>,
}

type GhostBorderQuery<'w, 's> =
    Query<'w, 's, (Entity, &'static mut Node, &'static mut BorderColor), With<DragGhost>>;
type WindowBorderQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static InventoryWindow,
        &'static WindowBaseBorder,
        &'static mut BorderColor,
    ),
    (Without<DragGhost>, Without<SlotTarget>),
>;
type SlotBorderQuery<'w, 's> = Query<
    'w,
    's,
    (&'static SlotTarget, &'static mut BorderColor),
    (Without<DragGhost>, Without<InventoryWindow>),
>;

#[derive(SystemParam)]
struct DragOverlayQueries<'w, 's> {
    ghosts: GhostBorderQuery<'w, 's>,
    windows: WindowBorderQuery<'w, 's>,
    slot_borders: SlotBorderQuery<'w, 's>,
}

#[derive(Component)]
struct HudToggleButton(PanelKind);

#[derive(Component)]
struct BagViewToggleButton(BagViewMode);

#[derive(Component)]
struct SortBagButton;

#[derive(Component)]
struct ClosePanelButton(PanelKind);

#[derive(Component)]
struct SlotInteraction {
    action: Option<SlotAction>,
    item: Option<EquipmentItem>,
}

#[derive(Clone, Copy)]
enum SlotAction {
    Unequip(EquipmentSlot),
    BagItem {
        slot_index: usize,
        item_id: ItemInstanceId,
    },
    ContainerItem {
        container_id: ContainerId,
        slot_index: usize,
        item_id: ItemInstanceId,
    },
}

fn setup_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) {
    let font: Handle<Font> = asset_server.load(UI_FONT_PATH);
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

pub fn handle_hotkeys(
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
        state.dragging_item = None;
        if container_open {
            pending.0.push(PlayerCommand::CloseContainer);
        }
        changed = true;
    }
    if changed {
        state.dirty = true;
    }
}

type StaleUiFilter = Or<(With<InventoryWindow>, With<DragGhost>)>;

fn sync_windows(
    mut commands: Commands,
    mut state: ResMut<InventoryUiState>,
    simulation: Res<SimulationWorld>,
    icons: Res<EquipmentIcons>,
    font: Res<UiFont>,
    mut outputs: MessageReader<SimulationOutput>,
    stale_ui: Query<Entity, StaleUiFilter>,
) {
    let ui_open = state.any_open() || simulation.0.open_container_id().is_some();
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::ItemEquipped { .. }
            | SimulationEvent::SlotUnequipped { .. }
            | SimulationEvent::ContainerClosed { .. }
            | SimulationEvent::ItemDeposited { .. }
            | SimulationEvent::ItemWithdrawn { .. }
            | SimulationEvent::InventorySlotMoved { .. }
            | SimulationEvent::ContainerSlotMoved { .. }
            | SimulationEvent::InventorySorted => {
                state.dirty = true;
            }
            SimulationEvent::ItemDropped { .. } | SimulationEvent::ItemPickedUp { .. }
                if ui_open =>
            {
                state.dirty = true;
            }
            SimulationEvent::ContainerOpened { .. } => {
                state.bag_open = true;
                state.dirty = true;
            }
            SimulationEvent::EquipmentActionRejected { reason }
                if ui_open
                    || !matches!(
                        reason,
                        EquipmentError::NoItemInRange | EquipmentError::NoContainerInRange
                    ) =>
            {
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
    state.dragging_item = None;

    for entity in &stale_ui {
        commands.entity(entity).despawn();
    }

    if let Some(container) = simulation.0.open_container() {
        spawn_container_window(&mut commands, container, &state, &icons, &font.0);
    }
    if state.bag_open {
        spawn_bag_window(&mut commands, &simulation, &state, &icons, &font.0);
    }
    if state.equipment_open {
        let right_offset = if state.bag_open { 268.0 } else { 16.0 };
        spawn_equipment_window(
            &mut commands,
            &simulation,
            &state,
            &icons,
            &font.0,
            right_offset,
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
    state: &InventoryUiState,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
    right_offset: f32,
) {
    let loadout = &simulation.0.player().loadout;
    let saved_pos = state.panel_positions.get(&PanelKind::Equipment).copied();
    let (left, right, top) = window_position(saved_pos, None, Some(right_offset), 16.0);
    commands
        .spawn((
            Name::new("EquipmentWindow"),
            InventoryWindow(PanelKind::Equipment),
            WindowBaseBorder(BORDER_OUTER),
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
            spawn_window_header(
                window,
                "EQUIPAMENTO",
                PanelKind::Equipment,
                icons.equipment_panel(),
                font,
            );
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
                    spawn_mouse_hints(body, icons, font, "Guardar", true);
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
                [
                    None,
                    Some(EquipmentSlot::Legs),
                    Some(EquipmentSlot::OffHand),
                ],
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
        (156.0, 93.0, 6.0, 66.0),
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
    let (image, action) = match equipped {
        Some(item) => (icons.item(item.kind), Some(SlotAction::Unequip(slot))),
        None => (icons.silhouette(slot), None),
    };
    spawn_icon_slot(
        parent,
        SlotSpawn {
            size: EQUIP_SLOT_SIZE,
            image: Some(image),
            item: equipped,
            action,
            target: Some(SlotTarget::Equipment(slot)),
            font,
        },
    );
}

fn spawn_bag_window(
    commands: &mut Commands,
    simulation: &SimulationWorld,
    state: &InventoryUiState,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let inventory = &simulation.0.player().inventory;
    let slots = inventory.slots();
    let title = format!(
        "ALFORJE ({}/{})",
        inventory.item_count(),
        inventory.capacity()
    );
    let container_open = simulation.0.open_container_id().is_some();
    let right_label = if state.equipment_open || !container_open {
        "Equipar"
    } else {
        "Guardar"
    };
    let saved_pos = state.panel_positions.get(&PanelKind::Bag).copied();
    let (left, right, top) = window_position(saved_pos, None, Some(16.0), 16.0);
    commands
        .spawn((
            Name::new("BagWindow"),
            InventoryWindow(PanelKind::Bag),
            WindowBaseBorder(BORDER_OUTER),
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
            spawn_window_header(window, &title, PanelKind::Bag, icons.bag_panel(), font);
            window
                .spawn(Node {
                    padding: UiRect::all(px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10.0),
                    ..default()
                })
                .with_children(|body| {
                    spawn_bag_view_toggle(body, state.bag_view_mode, icons, font);
                    match state.bag_view_mode {
                        BagViewMode::Mixed => {
                            spawn_slot_grid(body, slots, |row_node, index, item| {
                                spawn_bag_slot(
                                    row_node,
                                    index,
                                    item,
                                    Some(SlotTarget::Bag(index)),
                                    icons,
                                    font,
                                );
                            });
                        }
                        BagViewMode::Categorized => {
                            spawn_categorized_bag(body, slots, icons, font);
                        }
                    }
                    spawn_mouse_hints(body, icons, font, right_label, true);
                });
        });
}

fn spawn_bag_view_toggle(
    parent: &mut ChildSpawnerCommands,
    active_mode: BagViewMode,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    parent
        .spawn(Node {
            width: percent(100.0),
            align_items: AlignItems::Center,
            column_gap: px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (mode, label) in [
                (BagViewMode::Mixed, "Misto"),
                (BagViewMode::Categorized, "Categorias"),
            ] {
                let active = mode == active_mode;
                let (bg, border, text_color) = if active {
                    (SLOT_PRESS_BG, DROP_TARGET_BORDER, TEXT_ACCENT)
                } else {
                    (SLOT_BG, SLOT_BORDER, TEXT_MUTED)
                };
                row.spawn((
                    BagViewToggleButton(mode),
                    Node {
                        flex_grow: 1.0,
                        height: px(24.0),
                        padding: UiRect::horizontal(px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1.0)),
                        ..default()
                    },
                    BackgroundColor(bg),
                    BorderColor::all(border),
                ))
                .observe(on_bag_view_toggle_click)
                .with_child((
                    Text::new(label),
                    Pickable::IGNORE,
                    ui_text_font(font, 11.0),
                    TextColor(text_color),
                ));
            }
            row.spawn((
                Node {
                    width: px(1.0),
                    height: px(16.0),
                    margin: UiRect::horizontal(px(2.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(BORDER_OUTER),
            ));
            spawn_sort_bag_button(row, icons);
        });
}

fn spawn_categorized_bag(
    parent: &mut ChildSpawnerCommands,
    slots: &[Option<EquipmentItem>],
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8.0),
            ..default()
        })
        .with_children(|container| {
            for category in ItemCategory::ALL {
                let entries: Vec<(usize, EquipmentItem)> = slots
                    .iter()
                    .enumerate()
                    .filter_map(|(index, slot)| {
                        slot.filter(|item| item.category() == category)
                            .map(|item| (index, item))
                    })
                    .collect();
                let header_color = if entries.is_empty() {
                    TEXT_MUTED
                } else {
                    TEXT_ACCENT
                };
                container
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|section| {
                        section.spawn((
                            Text::new(format!(
                                "{} ({})",
                                category.display_name().to_uppercase(),
                                entries.len()
                            )),
                            ui_text_font(font, 11.0),
                            TextColor(header_color),
                        ));
                        if !entries.is_empty() {
                            spawn_entry_grid(section, &entries, |row_node, index, item| {
                                spawn_bag_slot(row_node, index, Some(item), None, icons, font);
                            });
                        }
                    });
            }
        });
}

fn spawn_mouse_hints(
    parent: &mut ChildSpawnerCommands,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
    right_label: &str,
    show_drop: bool,
) {
    let (justify_content, column_gap) = if show_drop {
        (JustifyContent::SpaceBetween, px(3.0))
    } else {
        (JustifyContent::Center, px(8.0))
    };
    parent
        .spawn(Node {
            width: percent(100.0),
            flex_wrap: FlexWrap::NoWrap,
            justify_content,
            align_items: AlignItems::Center,
            column_gap,
            ..default()
        })
        .with_children(|row| {
            spawn_mouse_hint(row, icons.mouse_left(), false, "Arrastar", font);
            spawn_hint_divider(row);
            spawn_mouse_hint(row, icons.mouse_right(), false, right_label, font);
            if show_drop {
                spawn_hint_divider(row);
                spawn_mouse_hint(row, icons.mouse_right(), true, "Drop", font);
            }
        });
}

fn spawn_hint_divider(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            width: px(1.0),
            height: px(12.0),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(BORDER_OUTER),
    ));
}

fn spawn_mouse_hint(
    parent: &mut ChildSpawnerCommands,
    icon: Handle<Image>,
    with_shift_keycap: bool,
    label: &str,
    font: &Handle<Font>,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(2.0),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|item| {
            if with_shift_keycap {
                item.spawn((
                    Node {
                        padding: UiRect::axes(px(4.0), px(1.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect {
                            left: px(1.0),
                            right: px(1.0),
                            top: px(1.0),
                            bottom: px(2.0),
                        },
                        ..default()
                    },
                    BackgroundColor(HEADER_BG),
                    BorderColor::all(BORDER_OUTER),
                ))
                .with_child((
                    Text::new("SHIFT"),
                    ui_text_font(font, 8.0),
                    TextColor(TEXT_PRIMARY),
                ));
                item.spawn((
                    Text::new("+"),
                    ui_text_font(font, 9.0),
                    TextColor(TEXT_MUTED),
                ));
            }
            item.spawn((
                ImageNode::new(icon),
                Node {
                    width: px(14.0),
                    height: px(14.0),
                    ..default()
                },
            ));
            item.spawn((
                Text::new(label),
                ui_text_font(font, 10.0),
                TextColor(TEXT_MUTED),
            ));
        });
}

fn spawn_sort_bag_button(parent: &mut ChildSpawnerCommands, icons: &EquipmentIcons) {
    parent
        .spawn((
            SortBagButton,
            Node {
                width: px(24.0),
                height: px(24.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BackgroundColor(HEADER_BG),
            BorderColor::all(BORDER_OUTER),
        ))
        .observe(on_sort_bag_click)
        .observe(on_sort_bag_over)
        .observe(on_sort_bag_out)
        .observe(on_sort_bag_press)
        .with_child((
            ImageNode::new(icons.sort_arrows()),
            Pickable::IGNORE,
            Node {
                width: px(16.0),
                height: px(16.0),
                ..default()
            },
        ));
}

fn spawn_container_window(
    commands: &mut Commands,
    container: &Container,
    state: &InventoryUiState,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let slots = container.inventory.slots();
    let title = format!(
        "{} ({}/{})",
        container.kind.display_name().to_uppercase(),
        container.inventory.item_count(),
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
    let saved_pos = state.panel_positions.get(&PanelKind::Container).copied();
    let (left, right, top) = window_position(saved_pos, Some(16.0), None, 58.0);
    let right_label = if state.equipment_open {
        "Equipar"
    } else {
        "Pegar"
    };

    commands
        .spawn((
            Name::new("ContainerWindow"),
            InventoryWindow(PanelKind::Container),
            WindowBaseBorder(outer_border),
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
            BorderColor::all(outer_border),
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
                            spawn_slot_grid(body, slots, |row_node, index, item| {
                                spawn_container_slot(
                                    row_node,
                                    container_id,
                                    index,
                                    item,
                                    icons,
                                    font,
                                );
                            });
                            spawn_mouse_hints(body, icons, font, right_label, false);
                        });
                });
        });
}

fn spawn_slot_grid(
    parent: &mut ChildSpawnerCommands,
    slots: &[Option<EquipmentItem>],
    mut spawn_cell: impl FnMut(&mut ChildSpawnerCommands, usize, Option<EquipmentItem>),
) {
    let rows = slots.len().div_ceil(BAG_COLUMNS);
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
                        if let Some(&item) = slots.get(index) {
                            spawn_cell(row_node, index, item);
                        }
                    }
                });
            }
        });
}

fn spawn_entry_grid(
    parent: &mut ChildSpawnerCommands,
    entries: &[(usize, EquipmentItem)],
    mut spawn_cell: impl FnMut(&mut ChildSpawnerCommands, usize, EquipmentItem),
) {
    let rows = entries.len().div_ceil(BAG_COLUMNS);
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
                        let pos = row * BAG_COLUMNS + col;
                        if let Some(&(index, item)) = entries.get(pos) {
                            spawn_cell(row_node, index, item);
                        }
                    }
                });
            }
        });
}

fn spawn_container_slot(
    parent: &mut ChildSpawnerCommands,
    container_id: ContainerId,
    slot_index: usize,
    item: Option<EquipmentItem>,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let (image, action) = match item {
        Some(item) => (
            Some(icons.item(item.kind)),
            Some(SlotAction::ContainerItem {
                container_id,
                slot_index,
                item_id: item.id,
            }),
        ),
        None => (None, None),
    };
    spawn_icon_slot(
        parent,
        SlotSpawn {
            size: BAG_SLOT_SIZE,
            image,
            item,
            action,
            target: Some(SlotTarget::Container {
                container_id,
                index: slot_index,
            }),
            font,
        },
    );
}

fn spawn_bag_slot(
    parent: &mut ChildSpawnerCommands,
    slot_index: usize,
    item: Option<EquipmentItem>,
    target: Option<SlotTarget>,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let (image, action) = match item {
        Some(item) => (
            Some(icons.item(item.kind)),
            Some(SlotAction::BagItem {
                slot_index,
                item_id: item.id,
            }),
        ),
        None => (None, None),
    };
    spawn_icon_slot(
        parent,
        SlotSpawn {
            size: BAG_SLOT_SIZE,
            image,
            item,
            action,
            target,
            font,
        },
    );
}

struct SlotSpawn<'a> {
    size: f32,
    image: Option<Handle<Image>>,
    item: Option<EquipmentItem>,
    action: Option<SlotAction>,
    target: Option<SlotTarget>,
    font: &'a Handle<Font>,
}

fn spawn_icon_slot(parent: &mut ChildSpawnerCommands, spec: SlotSpawn<'_>) {
    let mut slot = parent.spawn((
        SlotInteraction {
            action: spec.action,
            item: spec.item,
        },
        Node {
            width: px(spec.size),
            height: px(spec.size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.0)),
            ..default()
        },
        BackgroundColor(SLOT_BG),
        BorderColor::all(SLOT_BORDER),
    ));
    if let Some(target) = spec.target {
        slot.insert(target);
    }
    slot.observe(on_slot_click)
        .observe(on_slot_over)
        .observe(on_slot_out)
        .observe(on_slot_press)
        .observe(on_slot_drag_start)
        .observe(on_slot_drag)
        .observe(on_slot_drag_end);
    if let Some(handle) = spec.image {
        let icon_px = spec.size - 10.0;
        slot.with_children(|cell| {
            cell.spawn((
                ImageNode::new(handle),
                Pickable::IGNORE,
                Node {
                    width: px(icon_px),
                    height: px(icon_px),
                    ..default()
                },
            ));
            if let Some(item) = spec.item {
                cell.spawn((
                    Text::new(format!("N{}", item.level)),
                    Pickable::IGNORE,
                    ui_text_font(spec.font, 10.0),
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
    icon: Handle<Image>,
    font: &Handle<Font>,
) {
    spawn_themed_window_header(
        parent,
        title,
        kind,
        Some(icon),
        HEADER_BG,
        BORDER_OUTER,
        font,
    );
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
    mut state: ResMut<InventoryUiState>,
    slots: Query<&SlotInteraction>,
    mut pending: ResMut<PendingCommands>,
) {
    if std::mem::take(&mut state.suppress_slot_click)
        || state.dragging_item.is_some_and(|dragged| dragged.activated)
    {
        return;
    }
    let Ok(slot) = slots.get(click.event_target()) else {
        return;
    };
    let Some(action) = slot.action else {
        return;
    };
    let shift_held = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    match action {
        SlotAction::Unequip(slot) => {
            if click.button == PointerButton::Secondary {
                if shift_held {
                    pending.0.push(PlayerCommand::DropEquipped { slot });
                } else {
                    pending.0.push(PlayerCommand::UnequipSlot { slot });
                }
            }
        }
        SlotAction::BagItem { item_id, .. } => match click.button {
            PointerButton::Primary => {
                if shift_held && let Some(container_id) = simulation.0.open_container_id() {
                    pending.0.push(PlayerCommand::DepositToContainer {
                        container_id,
                        item_id,
                    });
                }
            }
            PointerButton::Secondary => {
                if shift_held {
                    pending.0.push(PlayerCommand::DropItem { item_id });
                } else if !state.equipment_open
                    && let Some(container_id) = simulation.0.open_container_id()
                {
                    pending.0.push(PlayerCommand::DepositToContainer {
                        container_id,
                        item_id,
                    });
                } else {
                    pending.0.push(PlayerCommand::EquipItem { item_id });
                }
            }
            _ => {}
        },
        SlotAction::ContainerItem {
            container_id,
            item_id,
            ..
        } => match click.button {
            PointerButton::Primary if shift_held => {
                pending.0.push(PlayerCommand::WithdrawFromContainer {
                    container_id,
                    item_id,
                });
            }
            PointerButton::Secondary if !shift_held => {
                if state.equipment_open {
                    pending.0.push(PlayerCommand::EquipFromContainer {
                        container_id,
                        item_id,
                    });
                } else {
                    pending.0.push(PlayerCommand::WithdrawFromContainer {
                        container_id,
                        item_id,
                    });
                }
            }
            _ => {}
        },
    }
}

fn on_slot_drag_start(
    start: On<PointerDragStart>,
    slots: Query<&SlotInteraction>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<InventoryUiState>,
) {
    if start.button != PointerButton::Primary || state.dragging_panel.is_some() {
        return;
    }
    let Ok(slot) = slots.get(start.event_target()) else {
        return;
    };
    let (Some(source), Some(item)) = (slot.action, slot.item) else {
        return;
    };
    let cursor = primary_window
        .single()
        .ok()
        .and_then(Window::cursor_position)
        .unwrap_or(Vec2::ZERO);
    state.dragging_item = Some(DraggedItem {
        source,
        item,
        cursor,
        activated: false,
    });
}

fn on_slot_drag(
    drag: On<PointerDrag>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<InventoryUiState>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    let Some(ref mut dragged) = state.dragging_item else {
        return;
    };
    if let Some(cursor) = primary_window
        .single()
        .ok()
        .and_then(Window::cursor_position)
    {
        dragged.cursor = cursor;
    } else {
        dragged.cursor += drag.delta;
    }
    if drag.distance.length() >= DRAG_START_DISTANCE {
        dragged.activated = true;
    }
}

fn on_slot_drag_end(
    end: On<PointerDragEnd>,
    mut state: ResMut<InventoryUiState>,
    drop_target: UiDropTarget,
    simulation: Res<SimulationWorld>,
    mut pending: ResMut<PendingCommands>,
) {
    if end.button != PointerButton::Primary {
        return;
    }
    let Some(dragged) = state.dragging_item.take() else {
        return;
    };
    if !dragged.activated {
        return;
    }
    state.suppress_slot_click = true;
    let zone = drop_target.current();
    match (dragged.source, zone) {
        (SlotAction::BagItem { slot_index, .. }, DropZone::Slot(SlotTarget::Bag(to)))
            if to != slot_index =>
        {
            pending.0.push(PlayerCommand::MoveInventorySlot {
                from: slot_index,
                to,
            });
        }
        (
            SlotAction::BagItem { item_id, .. },
            DropZone::Slot(SlotTarget::Container {
                container_id,
                index,
            }),
        ) => {
            pending.0.push(PlayerCommand::DepositToContainerSlot {
                container_id,
                item_id,
                target_slot: index,
            });
        }
        (SlotAction::BagItem { item_id, .. }, DropZone::Panel(PanelKind::Container)) => {
            if let Some(container_id) = simulation.0.open_container_id() {
                pending.0.push(PlayerCommand::DepositToContainer {
                    container_id,
                    item_id,
                });
            }
        }
        (
            SlotAction::BagItem { item_id, .. },
            DropZone::Slot(SlotTarget::Equipment(_)) | DropZone::Panel(PanelKind::Equipment),
        ) => {
            pending.0.push(PlayerCommand::EquipItem { item_id });
        }
        (SlotAction::BagItem { item_id, .. }, DropZone::OutsideUi) => {
            pending.0.push(PlayerCommand::DropItem { item_id });
        }
        (
            SlotAction::ContainerItem {
                container_id,
                slot_index,
                ..
            },
            DropZone::Slot(SlotTarget::Container {
                container_id: target_container,
                index,
            }),
        ) if target_container == container_id && index != slot_index => {
            pending.0.push(PlayerCommand::MoveContainerSlot {
                container_id,
                from: slot_index,
                to: index,
            });
        }
        (
            SlotAction::ContainerItem {
                container_id,
                item_id,
                ..
            },
            DropZone::Slot(SlotTarget::Bag(index)),
        ) => {
            pending.0.push(PlayerCommand::WithdrawFromContainerSlot {
                container_id,
                item_id,
                target_slot: index,
            });
        }
        (
            SlotAction::ContainerItem {
                container_id,
                item_id,
                ..
            },
            DropZone::Panel(PanelKind::Bag),
        ) => {
            pending.0.push(PlayerCommand::WithdrawFromContainer {
                container_id,
                item_id,
            });
        }
        (
            SlotAction::ContainerItem {
                container_id,
                item_id,
                ..
            },
            DropZone::Slot(SlotTarget::Equipment(_)) | DropZone::Panel(PanelKind::Equipment),
        ) => {
            pending.0.push(PlayerCommand::EquipFromContainer {
                container_id,
                item_id,
            });
        }
        (SlotAction::Unequip(slot), DropZone::Slot(SlotTarget::Bag(index))) => {
            pending.0.push(PlayerCommand::UnequipToSlot {
                slot,
                target_slot: index,
            });
        }
        (SlotAction::Unequip(slot), DropZone::Panel(PanelKind::Bag)) => {
            pending.0.push(PlayerCommand::UnequipSlot { slot });
        }
        (
            SlotAction::Unequip(slot),
            DropZone::Slot(SlotTarget::Container {
                container_id,
                index,
            }),
        ) => {
            pending
                .0
                .push(PlayerCommand::DepositEquippedToContainerSlot {
                    container_id,
                    slot,
                    target_slot: index,
                });
        }
        (SlotAction::Unequip(slot), DropZone::Panel(PanelKind::Container)) => {
            if let Some(container_id) = simulation.0.open_container_id() {
                pending
                    .0
                    .push(PlayerCommand::DepositEquippedToContainer { container_id, slot });
            }
        }
        (SlotAction::Unequip(slot), DropZone::OutsideUi) => {
            pending.0.push(PlayerCommand::DropEquipped { slot });
        }
        _ => {}
    }
}

fn sync_drag_visuals(
    mut commands: Commands,
    mut state: ResMut<InventoryUiState>,
    mouse: Res<ButtonInput<MouseButton>>,
    drop_target: UiDropTarget,
    assets: DragVisualAssets,
    mut overlay: DragOverlayQueries,
) {
    state.suppress_slot_click = false;
    if state.dragging_item.is_some() && !mouse.pressed(MouseButton::Left) {
        state.dragging_item = None;
    }

    let Some(dragged) = state.dragging_item.filter(|dragged| dragged.activated) else {
        for (entity, _, _) in &overlay.ghosts {
            commands.entity(entity).despawn();
        }
        for (_, base, mut border) in &mut overlay.windows {
            *border = BorderColor::all(base.0);
        }
        for (_, mut border) in &mut overlay.slot_borders {
            *border = BorderColor::all(SLOT_BORDER);
        }
        return;
    };

    let zone = drop_target.current();
    let can_drop_outside = !matches!(dragged.source, SlotAction::ContainerItem { .. });
    let ghost_border = match zone {
        DropZone::OutsideUi if can_drop_outside => DROP_OUTSIDE_BORDER,
        _ => DROP_TARGET_BORDER,
    };
    if let Ok((_, mut node, mut border)) = overlay.ghosts.single_mut() {
        node.left = px(dragged.cursor.x - DRAG_GHOST_SIZE * 0.5);
        node.top = px(dragged.cursor.y - DRAG_GHOST_SIZE * 0.5);
        *border = BorderColor::all(ghost_border);
    } else {
        spawn_drag_ghost(
            &mut commands,
            dragged.item,
            dragged.cursor,
            ghost_border,
            &assets.icons,
            &assets.font.0,
        );
    }

    let target_panel = match zone {
        DropZone::Slot(target) => Some(target.panel()),
        DropZone::Panel(panel) => Some(panel),
        DropZone::OtherUi | DropZone::OutsideUi => None,
    };
    for (window, base, mut border) in &mut overlay.windows {
        let highlighted =
            target_panel == Some(window.0) && is_valid_panel_drop(dragged.source, window.0);
        *border = BorderColor::all(if highlighted {
            DROP_TARGET_BORDER
        } else {
            base.0
        });
    }
    for (&target, mut border) in &mut overlay.slot_borders {
        let highlighted = zone == DropZone::Slot(target)
            && is_valid_slot_drop(dragged.source, dragged.item, target);
        *border = BorderColor::all(if highlighted {
            DROP_TARGET_BORDER
        } else {
            SLOT_BORDER
        });
    }
}

fn spawn_drag_ghost(
    commands: &mut Commands,
    item: EquipmentItem,
    cursor: Vec2,
    border_color: Color,
    icons: &EquipmentIcons,
    font: &Handle<Font>,
) {
    let icon_px = DRAG_GHOST_SIZE - 8.0;
    commands
        .spawn((
            Name::new("DragGhost"),
            DragGhost,
            GlobalZIndex(100),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(cursor.x - DRAG_GHOST_SIZE * 0.5),
                top: px(cursor.y - DRAG_GHOST_SIZE * 0.5),
                width: px(DRAG_GHOST_SIZE),
                height: px(DRAG_GHOST_SIZE),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(2.0)),
                ..default()
            },
            BackgroundColor(SLOT_PRESS_BG),
            BorderColor::all(border_color),
        ))
        .with_children(|ghost| {
            ghost.spawn((
                ImageNode::new(icons.item(item.kind)),
                Pickable::IGNORE,
                Node {
                    width: px(icon_px),
                    height: px(icon_px),
                    ..default()
                },
            ));
            ghost.spawn((
                Text::new(format!("N{}", item.level)),
                Pickable::IGNORE,
                ui_text_font(font, 10.0),
                TextColor(TEXT_ACCENT),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(3.0),
                    bottom: px(1.0),
                    ..default()
                },
            ));
        });
}

fn is_valid_panel_drop(source: SlotAction, target: PanelKind) -> bool {
    match source {
        SlotAction::Unequip(_) => matches!(target, PanelKind::Bag | PanelKind::Container),
        SlotAction::BagItem { .. } => {
            matches!(
                target,
                PanelKind::Bag | PanelKind::Equipment | PanelKind::Container
            )
        }
        SlotAction::ContainerItem { .. } => {
            matches!(
                target,
                PanelKind::Container | PanelKind::Bag | PanelKind::Equipment
            )
        }
    }
}

fn is_valid_slot_drop(source: SlotAction, item: EquipmentItem, target: SlotTarget) -> bool {
    match (source, target) {
        (SlotAction::BagItem { slot_index, .. }, SlotTarget::Bag(to)) => to != slot_index,
        (
            SlotAction::ContainerItem {
                container_id,
                slot_index,
                ..
            },
            SlotTarget::Container {
                container_id: target_cid,
                index,
            },
        ) => container_id != target_cid || index != slot_index,
        (SlotAction::Unequip(_), SlotTarget::Equipment(_)) => false,
        (_, SlotTarget::Equipment(eq_slot)) => item.slot() == eq_slot,
        (SlotAction::BagItem { .. }, SlotTarget::Container { .. })
        | (SlotAction::ContainerItem { .. }, SlotTarget::Bag(_))
        | (SlotAction::Unequip(_), SlotTarget::Bag(_) | SlotTarget::Container { .. }) => true,
    }
}

fn on_bag_view_toggle_click(
    click: On<PointerClick>,
    buttons: Query<&BagViewToggleButton>,
    mut state: ResMut<InventoryUiState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Ok(BagViewToggleButton(mode)) = buttons.get(click.event_target()) else {
        return;
    };
    if state.bag_view_mode != *mode {
        state.bag_view_mode = *mode;
        state.dirty = true;
    }
}

fn on_slot_over(
    over: On<PointerOver>,
    mut backgrounds: Query<&mut BackgroundColor, With<SlotInteraction>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(over.event_target()) {
        bg.0 = SLOT_HOVER_BG;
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

fn on_sort_bag_click(
    click: On<PointerClick>,
    buttons: Query<(), With<SortBagButton>>,
    mut pending: ResMut<PendingCommands>,
) {
    if click.button == PointerButton::Primary && buttons.contains(click.event_target()) {
        pending.0.push(PlayerCommand::SortInventory);
    }
}

fn on_sort_bag_over(
    over: On<PointerOver>,
    mut backgrounds: Query<&mut BackgroundColor, With<SortBagButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(over.event_target()) {
        bg.0 = SLOT_HOVER_BG;
    }
}

fn on_sort_bag_out(
    out: On<PointerOut>,
    mut backgrounds: Query<&mut BackgroundColor, With<SortBagButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(out.event_target()) {
        bg.0 = HEADER_BG;
    }
}

fn on_sort_bag_press(
    press: On<PointerPress>,
    mut backgrounds: Query<&mut BackgroundColor, With<SortBagButton>>,
) {
    if let Ok(mut bg) = backgrounds.get_mut(press.event_target()) {
        bg.0 = SLOT_PRESS_BG;
    }
}
