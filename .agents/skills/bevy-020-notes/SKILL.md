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
| `Button` + `Interaction` polling | `bevy::ui_widgets::{Button, Activate}` with an observer on `Activate`; hover via `bevy::picking::hover::Hovered` |
| `TextFont { font_size: f32 }` | `FontSize::Px(..)`, `FontSource::Handle(..)` |
| `Camera { target }` | `RenderTarget` component |
| `materials.get_mut(h)` returning `&mut` | `if let Some(mut material) = materials.get_mut(&h)` |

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
- **Clippy's 7-argument limit on systems:** group related params in a `#[derive(SystemParam)]` struct with a helper method instead of `#[allow(clippy::too_many_arguments)]`.
- **`just_pressed` in `FixedUpdate` is unreliable:** the fixed step may run zero or several times per frame. Buffer presses in an `Update` system and consume them in `SimulationSet::GatherCommands` (see `AttackRequest` in `player_input.rs`).
- **Tooling:** the bash heredoc breaks on Rust lifetimes such as `'w`. Write edit scripts to the scratchpad first, then run them.

## Facts the code no longer explains
The code has no comments, so the non-obvious reasons live here:
- **Hero scale:** the hero model is about 3.9 units tall in Blender and must be about 1.8 m in the game, hence the scale constant in `hero.rs`.
- **Torch light:** it is attached to the hero and carries `NotShadowCaster`; if the hero cast its shadow, it would cover the whole room.
- **Follow camera:** it aims at the hero's chest, not the feet.
- **Attack length:** 110 ticks match the `attack` animation (55 frames at 30 fps). No cancel is the cadenced-combat commitment.
- **Sword in `GreatSword.fbx`:** tip at z=-0.1, guard at z~2.25, pommel at z~3.1; the grip sits between 2.3 and 3.0 (used by `tools/build_hero.py` to place it in the hand).

## Project conventions (non-negotiable)
- Clean Code, self-documenting **English** identifiers, K&R braces, one Bevy plugin per concern. **No comments** in the code: names carry the meaning. `AGENTS.md` wins on any conflict.
- **The simulation is authoritative.** Game rules live in `crates/valefrio_sim`, which does not depend on Bevy. The client sends `PlayerCommand`s in `SimulationSet::GatherCommands` and reacts to `SimulationOutput` messages. See the `add-mechanic` skill.
- Zero warnings from `cargo build` and `cargo clippy`; every rule has a test in `crates/valefrio_sim/tests/`.
- Phased delivery: wait for the user's OK between phases. Commit or push only when asked (see `git-and-release`).
