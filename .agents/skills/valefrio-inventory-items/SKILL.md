---
name: valefrio-inventory-items
description: >-
  Architecture, conventions, Blender asset pipeline, Bevy 0.20 UI patterns, and
  extension checklist for Valefrio's equipment loadout, bag inventory (Alforje),
  3D ground items, and container/stash system (Chests and LootBags). Use when
  adding or modifying items, equipment slots, ground drops/pickups, containers,
  inventory UI panels, or static item GLB exports.
---

# Valefrio Inventory, Items & Stash System

Use this guide whenever working on equipment, the player's Alforje (`Inventory`), ground items (`GroundItem`), containers/stashes (`Container`), static item `.glb` exports, or the draggable Bevy 0.20 inventory UI.

All gameplay rules MUST live in `crates/valefrio_sim` (no Bevy dependency). The client in `crates/valefrio_client` only sends `PlayerCommand` and reacts to `SimulationEvent` or reads read-only simulation state.

---

## 1. Simulation Layer (`crates/valefrio_sim`)

### Key Modules & Types
- **`src/equipment.rs`**:
  - `DEFAULT_INVENTORY_CAPACITY = 24`
  - `ItemCategory` (`Weapon` -> `"Armas"`, `Armor` -> `"Armaduras"`) with `ItemCategory::ALL`, `index()`, and `display_name()` (extensible for future item categories).
  - `EquipmentSlot` (`Head`, `Torso`, `Shoulders`, `Hands`, `Legs`, `Feet`, `Weapon`, `OffHand` "Mão Secundária", in the Weapon category) with `EquipmentSlot::ALL`, `category()`, and Portuguese `display_name()`. In the Equipment window the off hand sits right of `Legs`, joined to `Shoulders` by a connector bar.
  - **Two-handed weapons** (asked by the user, December 2026): `ItemKind::is_two_handed()` (only `GreatSword`). `Loadout::hand_in_the_way(item)` names the slot that must be emptied first: `OffHand` when a two-handed weapon comes in with a shield on, `Weapon` when a shield comes in with a two-handed weapon in hand. Every equip path in `simulation.rs` (`equip_from_inventory`, `equip_from_container`, and the swaps in `unequip_to_slot` and `deposit_equipped_to_container_slot`) checks `free_hand_for` before moving anything and, after the `ItemEquipped`, calls `stow_in_alforje`, which unequips that slot into the alforje's first free slot and emits `SlotUnequipped`. The displaced piece always goes to the alforje, even when equipping from a chest. With no room left (the replaced item takes the freed slot), the whole action is refused with `InventoryFull` and nothing moves. `Loadout::equip` itself stays raw (tests and `Loadout::starter` use it). Tests: `tests/two_handed.rs`. A new two-handed weapon only needs its arm in `is_two_handed`.
  - `ItemKind` (`RustyTorso`, `RustyShoulders`, `RustyGloves`, `OldPants`, `RustyBoots`, `GreatSword`, `ShortSword` "Espada Curta Gasta", `CrackedShield` "Escudo Rachado") with `ItemKind::ALL`, mapping each kind to its `EquipmentSlot`, `category()`, and Portuguese `display_name()`. Client lists (ground models, icons) iterate `ItemKind::ALL`; icons come from `item_pattern` (the short sword has its own shorter blade, the shield pattern doubles as the off-hand silhouette).
  - `ItemInstanceId(pub u32)`, `EquipmentItem { id, kind, level }` (with `category()`), `GroundItem { item, position }`.
  - `Loadout` (`Loadout::starter_kit()` lists the 5 `StarterArmor` pieces + `ShortSword` + `CrackedShield`; the `GreatSword` is not part of the kit, but `HALL_CHEST_GREAT_SWORD` ("Montante de Ferro", id 8) lies in the hall chest after it for testing, asked by the user in December 2026; capture mode equips only the kit; `Loadout::starter()` equips them, leaving `Head` empty). **The dungeon opening (`Simulation::new()`, used by the capture and `Início da Jornada`) starts with an empty loadout and bag**: the kit lies in the locked hall chest, facing the corridor (`tests/intro.rs`). The game now opens in the refuge, where the hero already wears `Loadout::starter()`. Tests that need an equipped hero use `common::in_main_hall()`, which equips `Loadout::starter()`.
  - `Inventory` (fixed-slot `Vec<Option<EquipmentItem>>` preserving exact slot positions with `slots`, `item_count`, `items`, `get`, `find`, `find_slot`, `add`, `remove`, `place_at`, `swap_slots`, `sort_by_equipment_type`, `is_full`).
  - `EquipmentError`: `ItemNotInInventory`, `SlotEmpty`, `InventoryFull`, `PlayerBusy`, `NoItemInRange`, `NoContainerInRange`, `ContainerNotOpen`, `ContainerFull`, `ItemNotInContainer`, `InvalidSlot`, `SlotOccupied`.
- **`src/container.rs`**:
  - `CHEST_CAPACITY = 16`, `LOOT_BAG_CAPACITY = 8`, `CONTAINER_INTERACT_RANGE = 1.8`.
  - `ContainerId(pub u32)`, `ContainerKind` (`Chest`, `LootBag`, `Stash`), `Container { id, kind, position, locked, inventory }` (`Container::new(..).with_lock()` makes a locked one).
  - `CONTAINER_UNLOCK_TICKS = 60`, `CHEST_LID_OPEN_TICKS = 30`, `ContainerKind::lid_open_ticks()` (only `Chest` has a lid).
- **`src/command.rs`** (`PlayerCommand`):
  - Equipment & Bag: `EquipItem { item_id }`, `UnequipSlot { slot }`, `UnequipToSlot { slot, target_slot }`, `MoveInventorySlot { from, to }`, `SortInventory`.
  - Ground Items: `DropItem { item_id }`, `DropEquipped { slot }`, `PickupNearestItem`.
  - Interaction key: `Interact` (what `F` / gamepad South sends). The simulation picks the target through `Simulation::interaction_target()`, which returns `InteractionTarget::GroundItem(..)` or `InteractionTarget::Container(id)`, whichever is closer. `PickupNearestItem` and `OpenNearestContainer` remain for tests and explicit UI actions.
  - Containers: `OpenNearestContainer`, `CloseContainer`, `MoveContainerSlot { container_id, from, to }`, `DepositToContainer { container_id, item_id }`, `DepositToContainerSlot { container_id, item_id, target_slot }`, `DepositEquippedToContainer { container_id, slot }`, `DepositEquippedToContainerSlot { container_id, slot, target_slot }`, `WithdrawFromContainer { container_id, item_id }`, `WithdrawFromContainerSlot { container_id, item_id, target_slot }`, `EquipFromContainer { container_id, item_id }`.
- **`src/event.rs`** (`SimulationEvent`):
  - `ItemEquipped { slot, item, replaced }`, `SlotUnequipped { slot, item }`.
  - `ItemDropped { item, position }`, `ItemPickedUp { item, position }`.
  - `ContainerOpened { container_id, kind }`, `ContainerClosed { container_id }`.
  - `ContainerUnlocked { container_id }` (lock starts shaking and falling), `ContainerOpening { container_id }` (lid starts lifting).
  - `ItemDeposited { container_id, item }`, `ItemWithdrawn { container_id, item }`, `InventorySlotMoved { from, to }`, `ContainerSlotMoved { container_id, from, to }`, `InventorySorted`.
  - `EquipmentActionRejected { reason }`.
- **`src/simulation.rs`** (`Simulation`):
  - `PICKUP_RANGE = 1.5`, `DROP_DISTANCE = 0.65`.
  - Test-room defaults in `Simulation::default()`: `ContainerId(1)` (`Chest` at `(2.2, -1.6)`) and `ContainerId(2)` (`LootBag` at `(-2.0, -1.4)`).
  - **Attack lock**: When `player.attack_ticks_left > 0`, all equipment, drop/pickup, `Interact`, and container open/deposit/withdraw commands are rejected with `EquipmentError::PlayerBusy`.
  - **Safe capacity checks**: Swapping into an occupied `Loadout` slot works even if `Inventory` is full. `DepositToContainer` and `WithdrawFromContainer` validate target capacity and item presence before removing from source.
  - **Opening takes time**: opening a locked chest emits `ContainerUnlocked`, waits `CONTAINER_UNLOCK_TICKS`, emits `ContainerOpening`, waits `CHEST_LID_OPEN_TICKS` and only then emits `ContainerOpened` (the UI opens there). An unlocked chest skips the lock step; loot bags open at once. While opening, the player is rooted, busy commands get `PlayerBusy`, a moving player gets `PlayerStopped`, and `interaction_target()` returns `None`. Unlocking is permanent.
  - **Auto-close on movement**: Moving beyond `CONTAINER_INTERACT_RANGE` automatically clears `open_container` and emits `ContainerClosed`.
  - Read-only helpers for client prompts/rendering: `interaction_target()`, `ground_items()`, `nearest_ground_item_in_range()`, `containers()`, `open_container()`, `open_container_id()`, `nearest_container_in_range()`.

### Simulation Tests (`crates/valefrio_sim/tests/`)
- `equipment_loadout.rs`: starter loadout, equip/unequip, swapping when bag is full, slot-specific move/swap/unequip (`MoveInventorySlot`, `UnequipToSlot`), `SortInventory` ordering by `ItemCategory` + slot + level, invalid state rejections, attack-busy lock.
- `ground_items.rs`: drop offset in front of facing, `DropEquipped` even when bag is full, nearest pickup within `PICKUP_RANGE`, invalid state/full bag rejections, attack-busy lock.
- `containers.rs`: open/toggle nearest container, deposit/withdraw flow, slot-specific moves and swaps (`MoveContainerSlot`, `DepositToContainerSlot`, `WithdrawFromContainerSlot`, `DepositEquippedToContainerSlot`), equipping from container, invalid state rejections, auto-close when walking out of range.

---

## 2. Art & Blender 5.2 Pipeline (`tools/`)

- **Hero Rig (`tools/build_hero.py`)**:
  - Combines `assets/characters/Character_Base.fbx`, `assets/equippments/StarterArmor/*.fbx`, `assets/weapons/GreatSword.fbx`, the deserter's short sword and shield (`Models/deserter/deserter.blend`, attached by `tools/held_weapons.py`, scaled by `1 / 0.46`), and Mixamo animations into `assets/models/hero.glb`. The sword-and-shield clips (`sword_idle`, `sword_walk`, `sword_run`, `sword_attack`) come from `assets/characters/animations/sword_and_shield/` (Mixamo "Sword And Shield" clips downloaded on `CHARACTER_BASE`, Character Arm-Space 60 for the armor, walk and run In Place, slash = Downward Slash, block = Block Idle). Clips downloaded on another body (they used to be the deserter's) carry its rest pose and push the elbows and the shield into the hero's body. `load_clip_action` still scales the hips travel by the hips rest-length ratio (1 for the hero's own clips). Previews show only the weapons of each clip's stance.
  - Hero mesh names used by `crates/valefrio_client/src/hero.rs` (`item_for_mesh_name`) to show a piece only while that exact `ItemKind` is equipped: `"Torso"`, `"Shoulder"`, `"Gloves"`, `"Legs"`, `"Boots"`, `"GreatSword"`, `"ShortSword"`, `"BrokenShield"`.
- **Static Ground Items (`tools/build_items.py`)**:
  - Exports static, unrigged, flat-shaded, matte `.glb` files (no armature, no animations) lying flat on the ground (`-90°` around X, `ITEM_SCALE = 0.46`, centered X/Y, `min_z = 0.005`) into `assets/models/items/`:
    - `great_sword.glb`, `old_pants.glb`, `rusty_boots.glb`, `rusty_gloves.glb`, `rusty_shoulders.glb`, `rusty_torso.glb` (hero-sized FBX, `HERO_ITEM_SCALE` 0.46);
    - `short_sword.glb`, `cracked_shield.glb` (from `deserter.blend`, already in meters, `DESERTER_ITEM_SCALE` 1.0).
  - Textures must sit **next to their FBX** inside `assets/` (e.g. `assets/weapons/GreatSword.png`). Blender's FBX importer looks there when the absolute path baked into the FBX does not exist, so the build works on any machine. `resolve_missing_textures()` (extract from `hero.glb`) is only a last-resort fallback.
  - Run from repo root and always inspect the rendered previews:
    ```powershell
    & "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_items.py -- assets/models/items screenshots/items
    ```

---

## 3. Client Layer (`crates/valefrio_client`)

Each subsystem has its own Bevy plugin in `src/`:
- **`hero.rs` (`HeroPlugin`)**: Tracks equipped mesh entities on `WorldInstanceReady` and updates `Visibility` on `ItemEquipped` / `SlotUnequipped`.
- **`ground_items.rs` (`GroundItemsPlugin`)**:
  - Preloads `models/items/<kind>.glb#Scene0` via `WorldAssetRoot`.
  - Spawns/despawns `GroundItemVisual(ItemInstanceId)` entities on `ItemDropped` / `ItemPickedUp`. `ItemDropped { item, position, from }` names where the item left from (`from`: the player's position, or the dead deserter's when he died before dropping his weapons), and a dropped item gets `ItemFall` (`src/item_fall.rs`, `ItemFallPlugin`): a purely visual fall from hand height (0.95 m, 0.3 m in front of `from`) along a gravity arc to the simulation's spot, tumbling end over end until it lies flat, one small bounce, then the exact resting transform. `item_extent` holds each item model's half size (measured from `assets/models/items/*.glb`) and lifts the model so no corner goes through the floor; **a new `ItemKind` needs its extent there**. The first touch of the floor publishes `ItemLanded { kind, position }`, which `equipment_sounds.rs` turns into the drop sound. Items present at start (`spawn_initial_items`) do not fall. The item can be picked up mid-fall (the visual just despawns). When an `ItemDropped` names an item already lying there as the deserter's scenery weapon (`DroppedWeapon { owner, item }` from `dropped_weapons.rs`), it retags that entity instead of spawning a new model, so the dead deserter's sword and shield do not jump or turn (skill `valefrio-combat`).
  - Renders the bottom-center HUD interact prompt (`[F] Pegar ...`, `Alforje cheio`, `[F] Abrir ...`, `[F] Fechar ...`) from `Simulation::interaction_target()`. **Never recompute the target in the client:** the prompt would drift from what `F` actually does.
- **`equipment_sounds.rs` (`EquipmentSoundsPlugin`)**: on `ItemEquipped` and on `ItemPickedUp` (picking an item up from the ground, asked by the user in December 2026) plays one non-spatial sound picked by `item.kind` (blade for the swords, leather and wood for the shield, cloth and a rusty buckle for the armour, cloth for `OldPants`; Kenney RPG Audio cut by `tools/cut_sounds.py` into `assets/audio/equipment/*_equip_*.ogg`, `EQUIP_VOLUME` 0.7). Unequipping makes no sound. A new `ItemKind` needs its arm there (details in `valefrio-audio`).
- **`containers.rs` (`ContainersPlugin`)**: Spawns `assets/models/containers/chest.glb` for `Chest` (nodes `chest_lid` with its pivot on the hinge and `chest_lock`, found by name on `WorldInstanceReady`) and procedural placeholders for `Stash` and `LootBag`. `ContainerUnlocked` shakes the lock and drops it to the floor, where it stays (outdoors in the refuge, an already-unlocked `Chest` hides `chest_lock` with `Visibility::Hidden` instead of leaving a fallen padlock on the ground); `ContainerOpening` lifts the lid; `ContainerClosed` lowers it. Each step plays a sound from `assets/audio/containers/` (`chest_lock_rattle`, `chest_lock_drop` when the lock lands, `chest_lid_open`, `chest_lid_close`), taken from Kenney's CC0 RPG Audio pack and credited in `CREDITS.md`. Sounds are spawned through `AudioMixer::mixed_sound` as `SoundCategory::Effects` with `CHEST_SOUND_VOLUME` as base volume, so the `Volume Geral` and `Efeitos Sonoros` sliders control them (skill `valefrio-audio`). The loot bag has no animation yet, but `play_loot_bag_sounds` plays `loot_bag_open` on `ContainerOpened { kind: LootBag }` and `loot_bag_close` on `ContainerClosed` of a loot bag (looking the kind up in `Simulation::container`, since that event has no kind). The chest art is exported by `tools/build_containers.py` from `assets/containers/chest/chest.fbx`.
- **`player_input.rs` (`PlayerInputPlugin`)**:
  - Buffers `KeyCode::KeyF` / `GamepadButton::South` in `Update` (`InteractRequest`) and emits `PlayerCommand::Interact` in `FixedUpdate` (`SimulationSet::GatherCommands`). Choosing between item and container is a game rule, so it lives in the simulation.
  - Left-click attack works with panels or a container open (asked by the user, December 2026, to fight with the Alforje open) and is ignored only while the mouse hovers a UI `Node` (`UiPointer::is_over_ui`, reading `bevy::picking::hover::HoverMap`). Without the hover check, clicking the `[E] Equipamento` HUD button also swung the sword, because the attack fires on press and the panel opens on click release.
- **`equipment_icons.rs` (`EquipmentIcons`)**: Builds 24×24 pixel-art `Image` assets (`ImageSampler::nearest()`) for slot silhouettes, `ItemKind` icons, `ContainerKind` icons (`Chest`, `LootBag`, `Stash`), panel header icons (`equipment_panel`, `bag_panel`), mouse button hints, and sort arrows.
- **`inventory_ui.rs` (`InventoryUiPlugin`)**:
  - **Hotkeys**: `E` (Equipment), `I`/`B` (Alforje), `Tab` (toggle both), `Escape` (close all + `CloseContainer`). `handle_hotkeys` is `pub` and runs only while the pause menu is closed (`pause_menu_closed`); with no panel or container open, `Escape` belongs to the pause menu instead (skill `valefrio-audio`).
  - **Theme**: colors, `UI_FONT_PATH` and `ui_text_font` come from `src/ui_theme.rs`, shared with the pause menu. Add a color there when another window needs it; keep window-specific colors (`BAG_*`, drag borders, `CONNECTOR_COLOR`) local to `inventory_ui.rs`.
  - **Mouse actions**:
    - Equipment slot + Right Click -> `UnequipSlot` (`Shift + Right Click` -> `DropEquipped`)
    - Alforje slot + Right Click -> `EquipItem` when Equipment is open or no container is open; `DepositToContainer` when Equipment is closed and a container is open (`Shift + Right Click` -> `DropItem`)
    - Alforje slot + `Shift + Left Click` (when a container is open) -> `DepositToContainer`
    - Container slot + Right Click -> `EquipFromContainer` when Equipment is open; `WithdrawFromContainer` when Equipment is closed (dropping directly from containers is disallowed)
    - Container slot + `Shift + Left Click` -> `WithdrawFromContainer`
    - Item drag-and-drop (`Left Drag` between specific slots, panels, or outside UI): moves/swaps within `Bag` or `Container` (`MoveInventorySlot`, `MoveContainerSlot`), transfers/equips into specific slots or panels (`DepositToContainerSlot`, `WithdrawFromContainerSlot`, `UnequipToSlot`, `DepositEquippedToContainerSlot`, `EquipItem`, `EquipFromContainer`), or drops on ground when released outside UI from Equipment/Alforje (`DropItem`, `DropEquipped`). Uses `DragGhost` (`GlobalZIndex(100)`, `Pickable::IGNORE`), `SlotTarget` + `UiDropTarget` over `HoverMap`, and `WindowBaseBorder` / `SlotTarget` highlights.
    - `BagViewToggleButton` (`Misto` / `Categorias`) in `BagWindow` toggles between the fixed-slot grid and sections grouped by `ItemCategory::ALL` (`Armas`, `Armaduras`).
    - `SortBagButton`: `24×24` square icon button with gold `sort_arrows()` on the top toolbar row beside `Misto` / `Categorias` (separated by a `1×16` vertical divider) -> `SortInventory`.
    - **Window headers & footer**: all three windows display a 24×24 header icon (`equipment_panel`, `bag_panel`, or `container(kind)`). Status/hover description lines were removed; instead, each window renders a single-row footer (`spawn_mouse_hints`) with vertical dividers, mouse-button icons, and a styled `SHIFT` keycap (`[left] Arrastar | [right] <Equipar/Guardar/Pegar> | [SHIFT] + [right] Drop`, omitting `Drop` on `ContainerWindow`).
  - **Thematic container contour**: `ContainerWindow` uses double-nested borders (`outer_border` `2px` + `inner_border` `1px`, with subtle muted-iron `CHEST_OUTER_BORDER`) and `ContainerKind` header icons/colors (`Chest`/`Stash` vs `LootBag`), auto-opening Alforje when `ContainerOpened` fires.
  - **Draggable windows (`Shift + Left Drag`)**:
    - `WindowDragHandle(PanelKind)` sits on the left flexible container inside `spawn_themed_window_header`, strictly separated from `ClosePanelButton(PanelKind)` (`X`).
    - Icon and title text children carry `Pickable::IGNORE` so pointer drag events always target `WindowDragHandle`.
    - `on_header_drag_start` / `on_header_drag` / `on_header_drag_end` persist logical screen positions in `InventoryUiState::panel_positions` across UI rebuilds and clamp against `PrimaryWindow` dimensions using `computed.size() * computed.inverse_scale_factor`.

---

## 4. Checklist: Adding a New Item Kind or Container Kind

1. **Simulation (`crates/valefrio_sim`)**:
   - Add the `ItemKind` (or `ContainerKind`) variant with its `slot()` / `default_capacity()` and Brazilian Portuguese `display_name()`. If introducing a new top-level item group (e.g. consumables or accessories), add an `ItemCategory` variant and include it in `ItemCategory::ALL`.
   - Add or extend tests in `crates/valefrio_sim/tests/`.
2. **3D Art (`tools/` & `assets/`)**:
   - For a new item: add its FBX to `ITEMS` in `tools/build_items.py`, run Blender 5.2, and visually inspect `screenshots/items/<name>_above.png` and `<name>_angle.png`. If wearable on the hero, wire it into `tools/build_hero.py` and `slot_for_mesh_name` in `hero.rs`.
3. **Client (`crates/valefrio_client`)**:
   - Map the new `ItemKind` in `ground_items.rs` (`item_model_path` and `load_item_models`), `item_fall.rs` (`item_extent`), `equipment_sounds.rs` (equip and drop sounds) and `equipment_icons.rs` (`item_color` and `EquipmentIcons::build`).
   - For a new `ContainerKind`: add styling/icon in `equipment_icons.rs`, `inventory_ui.rs`, and `containers.rs`.
4. **Verify**:
   ```powershell
   cargo fmt --all
   cargo clippy --workspace --features valefrio_client/dev -- -D warnings
   cargo test --workspace
   ```
   And verify visually in-game using `VALEFRIO_CAPTURE_DIR` screenshots.
