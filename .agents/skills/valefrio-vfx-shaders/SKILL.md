---
name: valefrio-vfx-shaders
description: Valefrio's world-space visual effects written as custom Bevy 0.20 materials with WESL shaders - the anvil sparks and bonfire rising embers (streaks.rs, a CPU-rebuilt camera-facing streak mesh), the bonfire and forge fire (fire.rs - camera-facing flame sheets, smoldering embers, flicker synced with the lights) and the Last Light ground mist (refuge_mist.rs - a raymarched volume clipped by the scene depth and cleared around buildings). Covers how to write a new Material and its .wesl (imports, MATERIAL_BIND_GROUP, uniforms, AlphaMode::Add vs Premultiplied, no prepass/shadows), HDR values for the bloom, PS1-style hard edges, procedural noise, reading the depth prepass, dressing glTF pieces by material name, mesh bounds after extraction, cost at 540 lines, and the user's decisions on how each effect must look. Use when adding or changing fire, smoke, mist, fog, sparks, embers, glows, particles or any other shader effect in the world (not the full-screen PS1 pass, which is valefrio-post-processing).
---

# Valefrio world VFX shaders

All of these are **client-only visuals**: no command, no event, no simulation rule, no test in `valefrio_sim`. They react to client messages (`AnvilStruck`), to the simulation's static data (`Simulation::props()`, `is_outdoor`) or just to time. Every one went through a manual test with the user.

## Where things live
| Effect | Rust | Shader | Notes |
|---|---|---|---|
| Streak rendering (shared) | `streaks.rs` (`StreaksPlugin`, `StreakMaterial`, `Streak`, `StreakDice`, `empty_streak_mesh`, `write_streaks`) | `streaks.wesl` | One mesh of quads per cloud, rebuilt each frame |
| Anvil sparks | `anvil_sparks.rs` (`AnvilStruck` from `villagers.rs`) | `streaks.wesl` | Burst + 0.12 s `PointLight` flash per hammer strike |
| Bonfire rising embers | `fire.rs` (`RisingEmbers`) | `streaks.wesl` | Continuous emitter, `SessionEntity` |
| Flames | `fire.rs` (`FlameSheet`, `FireMaterial`) | `fire.wesl` | Bonfire (4 sheets), forge hearth mouth (2), gate torches (2 each), and lanterns (2 each: scribe, storehouse, both infirmary lanterns, the apothecary's burner smaller) |
| Smoldering embers | `fire.rs` (`EmberMaterial`, `EMBER_LOOKS`) | `embers.wesl` | Swapped onto glTF pieces by material name |
| Glowing log cracks | `fire.rs` (`GlowingCracks`, `LOG_CRACKS_MATERIAL`), textures from `tools/build_bonfire_cracks.py` | none (`StandardMaterial` emissive texture) | Stepped incandescent cracks on the inner half of each bonfire log, pulsing with the fire |
| Ground mist | `refuge_mist.rs` (`MistMaterial`) | `refuge_mist.wesl` | One raymarched box over the palisade interior |
| Cauldron brew | `cauldron_brew.rs` (`BrewMaterial`, `BrewBubble`) | `cauldron_brew.wesl` | Swirling liquid with shader bubbles plus grow-and-pop 3D bubbles, one `BrewLook` per material: the apothecary's green brew and the bonfire's orange stew |
| Steam | `steam.rs` (`SteamMaterial`, `SteamPuff`, `STEAM_LOOKS`) | `steam.wesl` | Camera-facing puffs from the cauldron, the alembic vent and the bonfire stew |

Exact numbers (counts, speeds, sizes, colors) are constants at the top of each file and in `valefrio-refuge`; this skill is about how and why.

## Writing a new effect material
```rust
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct GlowMaterial {
    #[uniform(0)]
    settings: Vec4,
}

impl Material for GlowMaterial {
    fn fragment_shader() -> ShaderRef { "shaders/glow.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Add }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
}
```
- Register with `MaterialPlugin::<GlowMaterial>::default()` in the effect's plugin. Pack parameters into `Vec4`s with clear field names, or a `#[derive(ShaderType)]` struct for more (`MistSettings`, with fixed-size arrays `[Vec4; N]`).
- WESL side (the default vertex shader is fine for everything so far):
  ```wgsl
  import bevy_pbr::render::forward_io::VertexOutput;
  import bevy_pbr::render::mesh_view_bindings::{view, globals};
  @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> settings: vec4<f32>;
  ```
  `constants::MATERIAL_BIND_GROUP` needs no import. Other useful modules: `bevy_pbr::render::view_transformations::{frag_coord_to_ndc, position_ndc_to_world}` and `bevy_pbr::prepass::utils::prepass_depth`. Time is `globals.time`; the camera is `view.world_position`.
- Extra vertex data: `Mesh::ATTRIBUTE_UV_1` arrives as `in.uv_b` (the streaks pass heat there). The defs (`VERTEX_UVS_B`) are set automatically from the mesh attributes.
- **Blending:** `AlphaMode::Add` for light (fire, sparks, embers): return `vec4(color * energy, 0.0)`. `AlphaMode::Premultiplied` for media that also hides what is behind (mist): return `vec4(gathered_light, 1.0 - transmittance)`. Neither writes depth.
- **No prepass, no shadows** on transparent effects: a prepass would write the effect into the depth texture that the mist reads.
- **Brightness:** the camera is HDR with bloom (`valefrio-post-processing`), so fire and sparks use values well above 1 (glow 2.5–9) to bloom; the mist stays below 1 so it never glows.
- **PS1 look:** the screen is 540 lines and dithered later. Keep features at least ~2 low-res pixels wide (2 cm streaks at the usual camera distance) and prefer hard, stepped edges (`discard` below a threshold, `floor(heat * levels) / levels`) over smooth gradients for fire.
- **Unlit:** none of these shaders read scene lights. Fire and embers carry their own light (and the props keep their `PointLight`s); the mist fakes its light (cold moonlit base + falloff from up to 8 warm points passed in its uniform).

## Techniques in use
- **Procedural noise in the shader:** hash + value noise (2D in `fire.wesl`, 3D elsewhere) and 2–3 octave sums. No noise textures. Animate by moving the sample point with time; domain-warp (add noise to the coordinates) for swirls and bends.
- **Camera-facing sheets (`FlameSheet`):** a 1 × 1 `Rectangle` scaled to width × height, its center half the height above the anchor. `turn_flame_sheets_to_camera` (`PostUpdate` after `TransformSystems::Propagate`) turns it around the vertical toward the `FollowCamera` and undoes the parent's rotation (`parent_rotation.inverse() * facing`). Several sheets with different size, speed and seed avoid a repeating look.
- **CPU-rebuilt streak meshes (`streaks.rs`):** the effect simulates its own particles (gravity, bounce, buoyancy, swirl) and `write_streaks` turns each into a quad from tail to head, widened sideways toward the camera, both windings (no cull setup), heat in `UV_1.x`. The entity has `NoFrustumCulling` (the mesh bounds change every frame), `NotShadowCaster`, and is `Visibility::Hidden` while empty. The empty mesh is one degenerate triangle: a mesh with zero vertices makes Bevy warn.
- **Dressing glTF pieces (`dress_fire_meshes`):** a global observer on `WorldInstanceReady` walks the descendants and matches `GltfMaterialName` (`bonfire_flame_outer`, `bonfire_embers`, `forge_embers`, `forge_molten`, `forge_soot`, `torch_flame`, `torch_embers`, the lantern flames in `LANTERN_FLAMES`, `infirmary_embers` (the cautery brazier), and `apothecary_tincture`, the apothecary's green liquid, dressed as a green `EmberLook` so it swirls and breathes). Sheets anchor on the bottom center of one mesh's bounds, so a GLB with several flames needs one piece per flame (the infirmary's two lanterns were split for this). Dressed pieces get `FireDressed`, so a nested `WorldAssetRoot` is not dressed twice. It swaps `MeshMaterial3d<StandardMaterial>` for the effect material, hides the old flame cones, and spawns sheets under the **parent** of a hidden mesh (a hidden parent would hide them too). The GLBs are not rebuilt.
- **Raymarched volume (`refuge_mist.wesl`):** the fragment of a box intersects the camera ray with the box (`box_span`), clips the far end at the scene surface (depth prepass → `position_ndc_to_world`), and takes N jittered steps accumulating `1 - exp(-density * step)`. Footprints that clear the mist come in as placement (x, z, yaw, used) + size (half extents or radius, box flag) arrays and are tested with a 2D signed distance, using the simulation's colliders and yaw convention.
- **Flicker sync, per source:** `torch_flicker.rs` owns the flicker formula. Each fire source has a `FlickerPhase` (a time offset from its ground position, `FlickerPhase::at`) on its root entity and in its `TorchFlame` lights; `dress_fire_meshes` copies the nearest ancestor's phase onto each sheet and ember, and `follow_flame_flicker` writes `flicker_scale(time, phase)` into the material. A fire pulses with its own light, and different fires are out of step. Effects never duplicate the flicker formula.

## Traps
- `Mesh::attribute` **panics** once the mesh was extracted to the render world, which is the normal state of a loaded glTF mesh by `WorldInstanceReady`. Use `Mesh::final_aabb` (kept for exactly this) or `try_attribute` (`fire.rs::mesh_bounds`). `Mesh::compute_aabb` is private in 0.20.
- **Depth prepass:** the shader can only read depth when the camera has `DepthPrepass`. `refuge_mist.rs` adds it to the `FollowCamera` only outdoors (`match_depth_prepass_to_mist`) and the shader guards the read with `@if(DEPTH_PREPASS)`. The camera has `Msaa::Off`, so `prepass_depth(frag_coord, 0u)` is not multisampled. Reverse Z: depth 0 is the far plane (sky, nothing to clip).
- **Cost:** a full-screen raymarch runs per pixel per step. At 540 lines, 12 steps with ~10 value-noise lookups and up to 16 footprint tests per step is fine; keep per-step noise cheap (single-octave warps, 2-octave layers) before adding steps.
- **Transparent boxes are sorted per entity, not per pixel.** One big mist volume avoids wrong blending between overlapping banks.
- Bevy's own `FogVolume`/`VolumetricFog` was rejected for the mist: hard box edges, motion only by scrolling a 3D texture, no custom shader.
- **Hot reload:** shaders are not reloaded while the game runs; close the client, rebuild, reopen.
- Effects that only exist in the refuge are `SessionEntity` and spawn on `Startup` and on `SessionSet::Respawn` (`run_if(session_started)`), checking the props or `is_outdoor`.

## What the user decided (December 2026)
- **Anvil sparks:** a fan of streaks from the strike point with a short orange flash; synced with the anvil sound.
- **Mist:** one bank per building was rejected. It must be **subtle**, only in the **open ground between buildings and along the lanes** (buildings clear it), drift **left to right**, form **long, narrow streaks that are horizontal on screen** (not diagonal), and have **distinct shapes and speeds** so it never looks like one sheet moving together (three layers: streaks, wider slower banks, thin fast wisps, mixed by slow regions, with gusts and bends).
- **Fire:** the static emissive cones were replaced by shader flames that rise, twist and split, with a red → orange → yellow → pale core ramp in hard bands; the forge hearth got small redder tongues; embers crawl and breathe; sparks rise from the bonfire; flames, embers and lights pulse together. Every point light in the refuge must have a visible animated flame at its source (lanterns included, December 2026), and different fires must not pulse in step.

- **Apothecary tent (December 2026):** the cauldron's green brew must visibly bubble from the game camera (3D bubbles that grow and burst, slightly paler and yellower than the liquid for a subtle contrast); steam rises from the cauldron and in thin wisps from the alembic; the bench candle is lit; every light sits at its own flame, outside the models.

## Testing
Build, clippy and `cargo test` cannot see a shader: WESL compiles when the effect first renders. Always run the game (manual test, `cargo dev`; it opens in the refuge), check the log for shader errors after reaching the effect, and only report that it works after the user has looked at it.

## Cauldron brew (`cauldron_brew.rs`, `assets/shaders/cauldron_brew.wesl`)
- Looks live in `BREW_LOOKS` (`BrewLook`: material, deep/bright colours, glow strength, cells per metre, speed, seed, brightness, bubble count, size, colour and glow). Besides the apothecary's green brew, the bonfire pot's stew (`bonfire_stew`, December 2026) uses it so the soup reads as hot and alive: orange broth colours (the user pulled the first cream tone to yellow, then to orange), a lower glow (0.75), finer and slower pattern, 5 smaller warm bubbles. The shader's bubble shine is now `mix(bright, white, 0.65)` instead of a fixed green-white, so it follows each look.
- The Apothecary's cauldron liquid is the glTF piece with material `apothecary_brew`; `CauldronBrewPlugin` swaps it for `BrewMaterial` on `WorldInstanceReady` (same pattern as `fire.rs`, its own plugin because the effect is different).
- The shader works in world XZ (`pattern.x` cells per metre), slowly swirls the surface, mixes deep and bright green by layered noise with darker scum patches, and draws two layers of bubbles on a cell grid: each active cell's bubble grows (dome, rim and a small shine), then pops into a fading ring (`BUBBLE_POP_START`). Output is HDR so the bloom picks up the foam. From the game camera those flat bubbles were too small to read, so the user asked for bubbles that visibly grow and burst: `BrewBubble` children of the brew mesh (7 emissive green domes, half sunk in the liquid, placed from the mesh bounds by `fire::mesh_bounds`) grow, then widen and flatten in the last 14% of their life (`BUBBLE_POP_START`) and rise again elsewhere after a short rest; random spots, sizes and timings come from `StreakDice`.
- The heat under it is the shared ember look `apothecary_cauldron_embers` in `EMBER_LOOKS`. Steam over it is `steam.rs`.
- Candle flames reuse the lantern flame sheets: add the flame material to `LANTERN_FLAMES` with a small scale (`apothecary_candle_flame`, 0.4). A point light placed inside a model (the old apothecary burner light inside the alembic) washes the surroundings and hides the model: put each light at its flame, outside the geometry.

## Steam (`steam.rs`, `assets/shaders/steam.wesl`)
- `SteamPlugin` dresses steam sources by `GltfMaterialName` on `WorldInstanceReady` (`STEAM_LOOKS`): the cauldron brew (`apothecary_brew`) and a hidden marker on top of the alembic head (`apothecary_steam_vent`, a 6 cm box modelled in `build_apothecary.py` only to mark the spot). A source that is hidden puts its puffs under its **parent** (a hidden parent hides its children); the anchor is the top center of the source mesh bounds.
- Each source keeps a fixed pool of `SteamPuff` children, staggered by a negative start age, recycled when they end: random start inside the surface, rise speed, slow drift, sway, spin; size grows by `sqrt(progress)`; opacity fades in over 15% and out from 45%; color goes from `color_near` (green over the brew, warm over the alembic) to grey. Each puff has its own `SteamMaterial`, updated every frame.
- Tuning (December 2026): the user tried continuous camera-facing smoke threads (tall columns with strands drawn by the shader) and found them worse: keep the puffs. Cauldron: 15 puffs living 5.6–7.6 s, growing to 0.85 m, with a small drift (0.035, since the sideways wander grows with `age^1.3` and a 0.12 drift opened the column into a wide cone over the longer life), so the smoke keeps rising well past the tent's roof line (it used to fade near the roof height and looked cut short when the roof hides as the hero walks in); alembic vent: 7 puffs up to 0.55 m at 0.38 opacity, because the old 4 small faint ones were barely visible. The shader squashes the puff slightly in height (`warped.y * 0.85`), uses a wider, age-growing ragged edge and thins more with age, for a wispier shape.
- The bonfire's firewood (December 2026) is split at its middle: the inner half, toward the pot, is a separate piece (`bonfire_log_cracks`) with UVs along the log (u around, v from the middle to the tip) and a texture pair from `tools/build_bonfire_cracks.py`: the charred wood with thin (3 px) stepped cracks, like a zig-zag drawn on a grid, and an emission mask with the same cracks, hotter and yellower near the tip, plus a glowing band at the tip. The user picked the thin strokes over 5 px ones. It is a plain `StandardMaterial` with an emissive texture (lit by the scene); `fire.rs` gives each log its own copy (`GlowingCracks`) and scales the emissive by the bonfire's `flicker_scale`. Preview the look with an EEVEE night render before exporting; the workbench previews don't show emission.
- The bonfire pot (December 2026) holds an orange stew (`bonfire_stew`, a disc inside the rim in `build_bonfire.py`) with a fainter steam look of its own: 7 pale puffs at 0.18 opacity, up to 0.6 m, small drift.
- Puffs face the camera fully (not only around the vertical like flame sheets): `turn_steam_to_camera` in `PostUpdate` after propagation sets `parent_rotation.inverse() * camera_rotation * spin`, because the camera looks down from above.
- Blending is `AlphaMode::Premultiplied` (it hides what is behind, like the mist), no prepass, no shadows. The shader is a domain-warped value-noise billow with a ragged edge, stepped into `STEAM_LEVELS` bands for the PS1 look, and thins out with age.

## Reserved words and the silent fallback

WESL reserves many plain English words that WGSL itself allows, among them `from` and `pass` (both broke the ground shader in December 2026). A shader that fails to compile does not stop the game: the material just draws nothing useful (the refuge ground went blank) and the only sign is an `ERROR ... failed to process shader` line in the log. The log is coloured with ANSI codes, so a plain `grep ERROR` can miss it: strip them first (`sed 's/\x1b\[[0-9;]*m//g' log | grep -E "ERROR|error:" -A3`) and always check the log of **this** run after changing a `.wesl`. Prefer names like `start`/`finish`, `trip`, `away` over `from`/`to`, `pass`, `offset`.

