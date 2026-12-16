---
name: bevy-020-notes
description: Bevy 0.20.1 API renames and pitfalls (scenes, lights, messages, UI widgets, shaders, materials, startup order), learned on Vat 4 and carried into Valefrio, plus this project's code conventions. Read before writing or fixing Bevy code in crates/valefrio_client, especially when a compile error mentions a type that "should" exist.
---

# Bevy 0.20 notes for Valefrio

Toolchain: Rust 1.100, Bevy 0.20.1 (`default-features = false`; features are listed per crate), linker `rust-lld`. Run the client with `cargo dev` (dynamic linking).

## Renames that bite
| Old habit | Bevy 0.20 |
|---|---|
| `SceneRoot`, `Handle<Scene>`, `SceneInstanceReady` | `WorldAssetRoot`, `Handle<WorldAsset>`, `WorldInstanceReady` (from `bevy::world_serialization`) |
| `GltfAssetLabel::Scene(0)` | still works, and loads a `WorldAsset` |
| `shadows_enabled` | `shadow_maps_enabled` |
| `AmbientLight` resource | `GlobalAmbientLight` |
| `Event` / `EventReader` / `EventWriter` / `add_event` | `Message` / `MessageReader` / `MessageWriter` / `add_message` |
| WGSL `#import bevy_ui::...` | WESL `import bevy_ui_render::ui_vertex_output::UiVertexOutput;` (files `.wesl`) |
| WGSL `#import bevy_pbr::forward_io::VertexOutput` and `@group(2)` / `#{MATERIAL_BIND_GROUP}` in a 3D `Material` | WESL `import bevy_pbr::render::forward_io::VertexOutput;` and `@group(constants::MATERIAL_BIND_GROUP)` (no import needed; the material group is 3); view and time from `bevy_pbr::render::mesh_view_bindings::{view, globals}`, depth from `bevy_pbr::prepass::utils::prepass_depth` (skill `valefrio-vfx-shaders`) |
| `Mesh::compute_aabb()` | private; read `Mesh::final_aabb` (or `try_attribute(Mesh::ATTRIBUTE_POSITION)`) |
| `Button` + `Interaction` polling | `bevy::ui_widgets::{Button, Activate}` with an observer on `Activate`; hover via `bevy::picking::hover::Hovered` |
| `TextFont { font_size: f32 }` | `FontSize::Px(..)`, `FontSource::Handle(..)` |
| `Camera { target }` | `RenderTarget` component |
| `materials.get_mut(h)` returning `&mut` | `if let Some(mut material) = materials.get_mut(&h)` |
| `On<Pointer<Click>>`, `Pointer<Over>`, `Pointer<Out>` | `On<PointerClick>`, `On<PointerOver>`, `On<PointerOut>` (also `PointerDragStart`, `PointerDrag`), with `event_target()` |
| `on_event::<T>` condition | `on_message::<T>` |
| Building a slider by hand from `Interaction` | `bevy::ui_widgets::{Slider, SliderValue, SliderRange, SliderStep, SliderPrecision, SliderThumb, SliderDragState, ValueChange}`, already in the `default` feature |

## Pitfalls
- **Startup order is not guaranteed** between plugins. Spawn dependent entities in response to `Added<T>`.
- **The initial `OnEnter(state)` runs before `Startup` systems.** Systems that need a Startup resource take `Option<ResMut<_>>`.
- `resource_changed::<T>` panics if `T` is missing: insert the resource when building the plugin.
- A fn condition has no `.and()`; chain `.run_if(a).run_if(b)`.
- `ResMut` access marks the resource as changed even when the value is the same.
- **Fonts:** the default font has no accents, and pt-BR text needs them. Ship a font with full Latin coverage and check glyphs before using symbols.
- **Imported glTF character meshes:** override materials on `WorldInstanceReady` by walking descendants; find animation clips by name in `Gltf::named_animations`.
- The Windows dev client keeps `target/debug/valefrio.exe` locked while it runs: close it before rebuilding.
- **The simulation must report state changes, not only actions.** Example: it originally emitted `PlayerMoved` only while walking, so the client never learned the hero stopped and kept the run animation. Hence `PlayerStopped` and `PlayerAttackFinished`. Every pose or UI state the client shows needs an event that starts it and one that ends it.
- **UI clicks leak into world input.** Picking observers fire `PointerClick` on button *release*, while world actions usually read `just_pressed` on *press*. Before a mouse press becomes a game command, check `HoverMap` for a hovered `Node` (see `UiPointer` in `player_input.rs`).
- **`Pickable::IGNORE` is not inherited by children.** Marking a full-screen overlay (`DeathVeil` at `GlobalZIndex(VEIL_LAYER)`) with `Pickable::IGNORE` does not stop its `Text` child (`DeathText`, even at `alpha = 0`) from intercepting pointer hover and clicks over menus below it (the centered "Recomeçar do Início" button). Add `Pickable::IGNORE` to every non-interactive child too.
- **Clippy's 7-argument limit on systems:** group related params in a `#[derive(SystemParam)]` struct with a helper method instead of `#[allow(clippy::too_many_arguments)]`.
- **`just_pressed` in `FixedUpdate` is unreliable:** the fixed step may run zero or several times per frame. Buffer presses in an `Update` system and consume them in `SimulationSet::GatherCommands` (see `AttackRequest` in `player_input.rs`).
- **`ui_widgets::Slider` is headless and does not update itself.** It emits `ValueChange<f32>`; an observer must insert the new `SliderValue` (or use `slider_self_update`), and a system must move the thumb from `SliderRange::thumb_position`. Put the thumb in an absolute container whose `right` equals the thumb width so it never overhangs.
- **`ValueChange::is_final` is not a reliable "done" signal:** a click on the track (`TrackClick::Snap`) only sends `is_final: false`. To persist a value, save when the screen closes or the app exits, not on `is_final`.
- **Saving on exit:** closing the window writes `AppExit` from `exit_on_all_closed` in `Last` (in `ExitSystems`). A system in `Last` with `.after(ExitSystems).run_if(on_message::<AppExit>)` still runs before the app stops.
- **Animation events:** `AnimationClip::add_event(seconds, event)` triggers an `#[derive(AnimationEvent, Clone)]` on the `AnimationPlayer` entity when the clip passes that time; `add_event_fn(seconds, |commands, player, time, weight| ..)` also gives the clip's blend weight. **Never add them to the clips of a glTF in place** (`get_mut` on `gltf.named_animations`): a model asked for both as `Gltf` and as a scene (`hero.glb` and `hero.glb#Scene0`) can be loaded twice at once, and the second load replaces the clips, events gone, or the events land twice (December 2026: the hero's footsteps and sword went silent, or doubled, depending on whether the window was maximized before the first input). Clone the clip (`clips.get(source).cloned()`), add the events, `clips.add` the copy and put the copy in the graph, once per clip name; and do not build until every clip is in `Assets<AnimationClip>` (`clips.contains`), retrying next frame. `hero.rs` and `creatures.rs` do this. During an `AnimationTransitions` blend, the clip fading out still fires its events, so check `weight` when a duplicate matters (footsteps).
- **Frames of a glTF clip:** Blender imports `hero.glb` at 24 frames per second, so a frame number read there is `frame / 24` seconds in Bevy. The 110-tick great sword attack is 44 frames: `44 / 24 = 110 / 60`; the 92-tick `sword_attack` is about 37.
- **Volume of a playing sound:** `PlaybackSettings` volume is read only at spawn. To change it later, query `&mut AudioSink` and call `set_volume` (trait `bevy::audio::AudioSinkPlayback`). Valefrio does this for every sound through `AudioMixer` (skill `valefrio-audio`).
- **Same key, two systems:** when two plugins react to `Esc`, order them explicitly (`toggle_pause_menu.before(handle_hotkeys)`) and gate the other with a run condition. Otherwise one key press closes a panel and opens the menu in the same frame.
- **Changing one entity's material changes every entity that shares the handle.** Anything faded or tinted per entity (walls behind the hero, `occlusion_fade.rs`) needs its own `materials.add(..)`. Switch `alpha_mode` to `AlphaMode::Blend` only while alpha < 1 and back to `Opaque`, so untouched walls stay in the opaque pass.
- **Reading final positions:** a system that needs this frame's `GlobalTransform` of the camera and the hero runs in `PostUpdate` `.after(TransformSystems::Propagate)`.
- **Skinned glTF from Blender:** export with deform bones only and forced sampling so IK constraints are baked into the clips; the game has no IK. Blender -Y forward becomes glTF +Z (skill `valefrio-creatures`).
- **Loaded glTF meshes are already extracted:** by `WorldInstanceReady`, `Mesh::attribute` panics (the vertex data went to the render world). Use `Mesh::final_aabb` or `Mesh::try_attribute` (`fire.rs::mesh_bounds`).
- **A mesh with zero vertices logs a warning** (`contains no vertices`). Start a dynamic mesh with one degenerate triangle (`streaks::empty_streak_mesh`) and hide the entity while it has nothing to draw.
- **A dynamic mesh needs `NoFrustumCulling`:** the bounds Bevy computed at spawn do not follow the vertices you rewrite later.
- **`Visibility::Hidden` hides the children too.** To replace a glTF piece with something new, hide the piece and spawn the replacement under its parent (`fire.rs`).
- **Reading the depth prepass in a material** needs `DepthPrepass` on the camera (shader guard `@if(DEPTH_PREPASS)`); transparent materials should return `false` from `enable_prepass()` or they end up in the depth they read.
- **`AlphaMode::Add` outputs alpha 0** (`vec4(color, 0.0)`); it is premultiplied blending underneath, so a non-zero alpha darkens what is behind.
- **No asset hot reload:** the client is built with Bevy's `default` features, which do not include `file_watcher`. A changed `.wesl` or asset needs the client closed and reopened.
- **Tooling:** the bash heredoc breaks on Rust lifetimes such as `'w`. Write edit scripts to the scratchpad first, then run them.

## Facts the code no longer explains
The code has no comments, so the non-obvious reasons live here:
- **Hero scale:** the hero model is about 3.9 units tall in Blender and must be about 1.8 m in the game, hence the scale constant in `hero.rs`.
- **Torch light:** it is attached to the hero and carries `NotShadowCaster`; if the hero cast its shadow, it would cover the whole room.
- **Follow camera:** it aims at the hero's chest, not the feet. Offset (0, 5.5, 4.5): walls on the hero's +z side hide him, hence the occlusion fade.
- **Attack length:** each weapon's `WeaponSwing::duration_ticks` matches its clip: 110 ticks for `attack` (great sword, 55 frames at 30 fps), 92 for `sword_attack` (short sword, 46 frames). No cancel is the cadenced-combat commitment.
- **Sword in `GreatSword.fbx`:** tip at z=-0.1, guard at z~2.25, pommel at z~3.1; the grip sits between 2.3 and 3.0 (used by `tools/build_hero.py` to place it in the hand).

## Project conventions (non-negotiable)
- Clean Code, self-documenting **English** identifiers, K&R braces, one Bevy plugin per concern. **No comments** in the code: names carry the meaning. `AGENTS.md` wins on any conflict.
- **The simulation is authoritative.** Game rules live in `crates/valefrio_sim`, which does not depend on Bevy. The client sends `PlayerCommand`s in `SimulationSet::GatherCommands` and reacts to `SimulationOutput` messages. See the `add-mechanic` skill.
- Zero warnings from `cargo build` and `cargo clippy`; every rule has a test in `crates/valefrio_sim/tests/`.
- Phased delivery: wait for the user's OK between phases. Commit or push only when asked (see `git-and-release`).
