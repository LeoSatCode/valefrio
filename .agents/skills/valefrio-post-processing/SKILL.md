---
name: valefrio-post-processing
description: Valefrio's PS1 screen look and lighting post-processing - the hero camera rendering into a low-resolution HDR image (540 lines, width from the window aspect), TonyMcMapface tone mapping, light bloom, and the full-screen UiMaterial shader (assets/shaders/post_processing.wesl) with pixel snapping, shadow lift, vignette, 4x4 Bayer dithering and 32 color levels. Covers the presenter Camera2d that owns the UI, mapping the mouse cursor to the low-res screen for aim, resizing with the window, tuning constants, and how it was taken from Vat 4's retro.rs. Use when changing the look of the whole screen, adding a screen-space effect, touching the camera's render target, or when mouse aim or UI picking seem offset.
---

# Valefrio post-processing (PS1 look)

Origin: Vat 4 (`C:\Users\leona\Documents\Vat4`, `crates/vat4_client/src/retro.rs` and `assets/shaders/retro_screen.wesl`). Valefrio keeps the same idea (3D into a small image, then a UI material draws it full screen) and adds HDR, bloom, shadow lift and a window-shaped screen. Vat 4 has no vertex jitter or affine texture warping, and neither does Valefrio (they would need a custom material on every mesh; left out on purpose, December 2026).

## Pipeline (`crates/valefrio_client/src/post_processing.rs`)
1. `create_retro_screen` (`PreStartup`): an `Rgba8UnormSrgb` render-target `Image`, nearest sampler, stored in the `RetroScreen` resource with its `size`.
2. `render_follow_camera_to_screen`: an observer on `Add<FollowCamera>`. It sets `Camera::order = -1` (renders before the presenter) and inserts `RenderTarget::Image`, `Msaa::Off`, `Hdr`, `Tonemapping::TonyMcMapface` and `Bloom`. `follow_camera.rs` does not know any of this: the fog and the follow logic stay there.
3. `spawn_presenter` (`Startup`): `Camera2d` + `IsDefaultUiCamera` (`PresenterCamera`) and a full-screen `Node` with `MaterialNode<RetroScreenMaterial>` at `GlobalZIndex(i32::MIN)`, behind every other UI node.
4. `fit_screen_to_window` (`Update`): height fixed at `SCREEN_HEIGHT` (540), width = height x window aspect, so pixels stay square at any window shape. On change it calls `Image::resize` and updates the material uniform.

## Shader (`assets/shaders/post_processing.wesl`)
Order: snap UV to the low-res grid, linear to perceptual (gamma 2.2), shadow lift on luminance (`lift_shadows`: the luma moves toward `sqrt(luma)`, the color is scaled by the same gain, capped at `MAX_LIFT_GAIN`, and fades out below `DARKNESS_KEPT_BELOW`, so hue and saturation stay, pure black stays black and white stays white), vignette, Bayer 4x4 dither, quantize to `COLOR_LEVELS`, back to linear. Uniforms: `resolution_and_palette` (width, height, levels, dither strength) and `grading` (vignette, shadow lift, two spare slots for the next effect).
- 32 levels per channel = PS1 15-bit color. Pure black stays black (the dither offset never reaches half a step), so the fog and the dark stay dark.
- The UI is drawn by the presenter camera at full window resolution: text and icons are not pixelated, on purpose.

## Tuning (constants at the top of `post_processing.rs`)
`SCREEN_HEIGHT`, `COLOR_LEVELS`, `DITHER_STRENGTH`, `VIGNETTE_STRENGTH`, `SHADOW_LIFT`, `SHADOW_DESATURATION`, `SHADOW_COOLING`, `BLOOM_INTENSITY`, `BLOOM_THRESHOLD`, `BLOOM_THRESHOLD_SOFTNESS`. The user chose 540 lines over Vat 4's 360: at 360 the 128 px/m floor and wall textures lost most of their pixel art (the camera sees about 12 m across). Torch brightness is still `TORCH_INTENSITY` in `arena.rs`; HDR + tone mapping change how it reads, so judge both together. World effects (fire, sparks, embers) rely on this HDR + bloom: they write values above 1 so they glow, while the mist stays below 1; see `valefrio-vfx-shaders`.

**Darkness (December 2026, the user's pick after playing):** the game leans to suspense, so the dark has to hide things: `GlobalAmbientLight` brightness 3 (was 40, which lit the whole map faintly), `TORCH_RANGE` 6 m (was 11, almost the whole screen) with the same `TORCH_INTENSITY`, and `FOG_DENSITY` 0.07 in `follow_camera.rs` (was 0.04). The fog counts from the camera, about 7 m from the hero, so much more than 0.07 starts to fog the hero himself. The rule the user agreed on: enemies are heard before they are seen. If a change makes the dark too deep, raise the ambient first (around 8).

**Cold shadows** (`chill_shadows` in the shader, after the shadow lift): below perceptual luma 0.3 the color is pulled toward grey (`SHADOW_DESATURATION`) and tinted by `COLD_SHADOW_TINT` (`SHADOW_COOLING`), fully at 0.04 and below, so the torch stays warm and the edge of its light turns cold. `VIGNETTE_STRENGTH` went from 0.35 to 0.6 in the same pass (corners at about 40%).

**Torch flicker** (`torch_flicker.rs`): the torch light carries `TorchFlame` with its base intensity and offset; each frame the intensity is scaled by a sum of sines (fast flicker plus a slow gust, about 0.75 to 1.25) and the light moves up to about 12 cm, so the shadows tremble. The first try (0.87 to 1.13, 5 cm) was too faint for the user. Watch for: at 540 lines with dithering, bigger moves make the shadow edges shimmer. `flame_stays_close_to_the_torch` guards the bounds.

## Pitfalls
- **Bloom must be `BloomCompositeMode::Additive`.** The default `EnergyConserving` mixes the blur into the image and made the whole dungeon darker than before the filter (first try, December 2026).
- **Lifting each channel on its own** (`sqrt` per channel) washed the torch light out to grey-orange. Lift the luminance and scale the color.
- In the dark, the shadow lift brings out the blue ambient light (`GlobalAmbientLight` in `arena.rs`) on the wall tops as a faint, dithered blue. That is the ambient color, not a shader bug: tune it there.
- **Mouse aim:** with a `RenderTarget::Image`, `Camera::viewport_to_world` works in the image's pixels, not the window's. Convert the cursor first: `RetroScreen::window_point_to_screen(cursor, window.size())` (`aim_input.rs`). Any future code that projects between world and screen must do the same (and the reverse for `world_to_viewport`).
- **The screen node must be `Pickable::IGNORE`.** It covers the whole window, so without it the `HoverMap` always reports the mouse over UI, and `player_input.rs` (`UiPointer::is_over_ui`) drops every left click (attack) and right click (guard). Keys and gamepad still worked, which hid it (December 2026). Any other full-screen node needs the same.
- **UI camera:** without `IsDefaultUiCamera` the UI would pick a window camera by order; the 3D camera no longer targets the window, so the presenter must own the UI. Don't add `UiTargetCamera` pointing at `FollowCamera`.
- **Screenshots** (`Screenshot::primary_window()` in `capture.rs`) capture the presented window, so capture mode already shows the final look.
- `Query<.., With<Camera3d>>` still finds only the hero camera (the presenter is `Camera2d`).
- New screen-space effects (flash, hit tint, blur on death) go into this shader through `grading`'s spare slots, not as a second full-screen pass, so they also get dithered and quantized.
