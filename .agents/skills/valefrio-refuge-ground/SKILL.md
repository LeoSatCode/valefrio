---
name: valefrio-refuge-ground
description: The Last Light refuge ground in Valefrio - the five-layer blend (mud, dirt, snow, gravel, grass) of refuge_ground.rs and assets/shaders/refuge_ground.wesl with its cover map, the anisotropic sharpness, the visual-only height map of terrain.rs (pads under buildings, snowbanks, crest snow, hollow shading, standing height for the hero's feet), the dry grass and twig tufts of refuge_tufts.rs (GPT sheet cut by tools/build_tuft_textures.py, scatter, sway when the hero passes), the cart ruts of cart_ruts.rs (round trips drawn in the ground shader), and the hero's footprints of footprints.rs. Use when touching anything that lies on or in the village ground, placing something that must rest on the terrain, or debugging a blank or blurry ground.
---

# Valefrio: the refuge ground

Everything here is **visual only**: the simulation stays a flat 2D map, so collision, sight and combat never read the relief, the tufts or the ruts. Built in December 2026, step by step with the user (blend and footprints, relief, sharpness, tufts, ruts, tuft sway), each approved in the game. The village itself (props, lights, villagers, travel) is in `valefrio-refuge`; writing WESL materials is in `valefrio-vfx-shaders`.

## Where things live

| What | Where |
|---|---|
| Layer blend, cover map, trails | `crates/valefrio_client/src/refuge_ground.rs` (`RefugeGround`, `GroundBlend`, `GroundSettings`), `assets/shaders/refuge_ground.wesl` |
| Height map | `crates/valefrio_client/src/terrain.rs` (`Terrain`, `HeightGrid`, `pad_under`), tests in the same file |
| Tufts | `crates/valefrio_client/src/refuge_tufts.rs`, atlas `assets/environment/refuge/tufts.png`, sheet `Models/refuge/reference/ground_tufts.png`, `tools/build_tuft_textures.py` |
| Cart ruts | `crates/valefrio_client/src/cart_ruts.rs` (`CartRoutes`), drawn by `rut_profile` in `refuge_ground.wesl` |
| Footprints | `crates/valefrio_client/src/footprints.rs`, `tools/build_footprint_textures.py` |
| Layer textures | `assets/environment/refuge/ground_layers*.png`, from `tools/build_refuge_textures.py` |

## Checking a change

- `cargo test -p valefrio_client` runs the terrain, tuft and rut tests (level pads, palisade never floating, walkable slopes, no tuft on a trail, no wheel through a collider).
- After changing `refuge_ground.wesl`, open the game and read **this run's** log with the colour codes stripped (see `valefrio-vfx-shaders`, "Reserved words and the silent fallback"): a shader that fails to compile leaves the ground blank without stopping the game. `from` and `pass` broke it once.

## Ground blend

Reworked in December 2026 (`refuge_ground.rs`, `assets/shaders/refuge_ground.wesl`). The first version drew a random tile per 2 m block, and the painted frost was cut at every block edge, so the squares showed. Now the whole ground is **one plane with one material** that blends five pure materials. Never go back to tiles with features painted in: ask for one even material per square.

- **Layers:** mud, dirt, snow, gravel, grass, in that order in the texture array, the Python `LAYERS` and the shader constants. The first four come from `Models/refuge/reference/ground_materials.png`, the grass from the first sheet `ground_sheet.png`. `python tools/build_refuge_textures.py assets/environment/refuge` writes `ground_layers.png` (layers stacked vertically, blend height in alpha) and `ground_layers_normal.png`.
- **Where each one goes:** `RefugeGround::cover_at(point)` returns the share of each layer (they add up to 1): snow drifts along the palisade and outside, melted around the fire, the trails and the buildings; mud on the trails from the gate and the fire to each station; dry dirt by the fire and the buildings; gravel in front of the forge and around the well; grass in loose patches. It reads the positions from `Simulation::props()`, so moving a building moves its ground. The shares go to the shader as a cover map of 8 cells per metre, built once per session.
- **Blending (shader):** shares plus texture height give ragged, pixel-sized borders. Partial snow turns into slush (snow mixed with mud) and the mud beside it gets darker and wetter. Each layer is sampled twice, the second time turned 90°, and noise picks between them to hide the 2 m repetition; the turned sample's normal is turned back by hand.
- **Texture relief:** the layer normals are turned to world space in the shader, so the ground needs no tangents; `F6` reaches it through `ReliefShown`. The final normal adds three slopes: the terrain mesh normal (`in.world_normal`), the texture relief and the cart ruts (`rise = slope.xz / slope.y + relief.xz / relief.y + rut_slope`).
- **Unused since then:** the old `ground_dirt`, `ground_frost`, `ground_puddle` and similar PNGs are still in `assets/environment/refuge/`. Puddles are not in the new ground (the ruts came back as `cart_ruts.rs`).

## Ground sharpness

The high camera sees the ground at a slant, and plain mipmapping blurs it there (the user saw the smooth dirt by the bonfire as "foggy"). The layer textures use a linear sampler with 16× anisotropic filtering (`LAYER_ANISOTROPY`; anisotropy needs every filter linear, so the magnification is linear too, which never shows at this camera distance) and a −0.5 mip bias in the shader (`SHARPENING_BIAS`). The layer edges (`EDGE_SOFTNESS` 0.07) and the swap between the straight and turned copies (`smoothstep(0.46, 0.54)`) are kept narrow, because averaging two textures wipes their detail.

## Relief (`terrain.rs`, December 2026)

The refuge ground has real height, **visual only**: the simulation stays flat, so collision, sight and combat did not change.

- `Terrain` (resource, rebuilt between `SessionSet::Restart` and `Respawn`) holds a height grid of 4 points per metre over the `AreaKind::Ground` area: rolling yard (±0.12 m) with small lumps, trails sunk 0.1 m (the **smooth** trail share, `RefugeGround::smooth_trail_share`: the ragged texture trail made 1:1 steps), a 0.34 m snowbank along the palisade (distance from the wall colliders) and mounds up to 1.1 m outside.
- **Pads:** every building gets a flat disc at its own level (`pad_under`: radius and height per `PropKind`), blended out over 1.4 m. The bonfire ring sits 0.16 m low, the buildings 0.1 m high. That is why nothing was moved: buildings, villagers, the storehouse chest and the bench seats all stand on flat ground. Palisade pieces stay at y 0 and the snowbank buries their base.
- **Who asks it:** the hero (`arena.rs`, each frame from the interpolated position), villagers, props (`Terrain::base_of`), the containers, ground items and their fall, the aim plane, the rising embers, the footprints (subdivided 2 × 4 and draped over the ground, 12 mm above it). Anything new placed on the village ground must ask too. The dungeon gets 0 everywhere.
- **The hero's feet:** the hero stands on `Terrain::standing_height`, the highest of five points 0.2 m apart under him, so on a slope the uphill foot never sinks (the downhill one may hover a few centimetres, which reads far better than a buried foot).
- **Reading from above:** height alone barely shows from the high camera, so the grid also bakes, from each point's height minus the average around it (5 m blur): snow on the crests (`crest_snow`, vertex color green, wind-swept rises; the footprints take it too) and darker hollows (`shade`, vertex color red, 0.7–1.08 on the base color). Both off on the building pads.
- **Look:** the mesh normals exaggerate the slope 2.6× (`SHADING_SLOPE_BOOST`) because the high camera flattens gentle rises; the ground shader adds the texture relief on top. The ground casts no shadow (no acne on its own slopes). The mist box starts 0.2 m below 0.
- **Tests** (`cargo test -p valefrio_client`): every building and villager on level ground, the palisade never floating, the yard never steeper than 0.4 where the hero walks and at least 0.35 m of total height. Raising a height or narrowing a pad usually breaks the slope test next to the palisade or a building: fix the pad level rather than the limit.

## Tufts and twigs (`refuge_tufts.rs`, December 2026)

- **Art:** the GPT sheet `Models/refuge/reference/ground_tufts.png` (4 × 3 sprites on magenta: grass, weeds and thistles, twig piles, a branch and a bare bush). `tools/build_tuft_textures.py` keys out the magenta, **removes the spill** (the sheet's pixels are blended with magenta, so blue is held under green and red under 1.28 × green; without it every blade gets a pink rim), crops each sprite, shrinks it 2.4× with nearest and packs `assets/environment/refuge/tufts.png` (512 × 384, cells of 128). It prints each sprite's rect, which goes into `SPRITES`; previews go to `screenshots/tufts/`.
- **Look:** two crossed vertical quads per tuft, alpha mask, double sided, normals pointing up (so they light like the ground instead of going black edge-on), no shadows, nearest sampling.
- **Sway** (`sway_tufts`, December 2026): grass, weeds and bushes carry `TuftSway` (`flexibility` 1, 0.85 and 0.45; twigs stay rigid). Within `PUSH_REACH` (0.6 m) of the hero, a tuft bends away from him, up to `MAX_BEND` (0.65 rad) when he stands on it, using overdamped push and return springs (`PUSH_STIFFNESS` / `PUSH_DAMPING` and `RETURN_STIFFNESS` / `RETURN_DAMPING`) so it yields smoothly and rises back upright without overshooting or wobbling back and forth (`a_released_tuft_returns_upright_without_overshooting`). The tilt pivots at the tuft's base (the mesh origin); tufts at rest are skipped without touching their `Transform`.
- **Placement** (`scatter`, deterministic `StreakDice` seed): a jittered 0.75 m grid. Never on a trail (`smooth_trail_share` > 0.18), within 3.8 m of the bonfire, 0.2 m of any collider, or near villagers and containers. Inside, the chance follows the distance to the palisade, to the buildings, and the grass cover; outside, a flat 32%. The mix of grass, weeds, twigs and bushes depends on the surroundings (more twigs by buildings, more bushes outside). About 1,700 tufts, 165 inside.

## Cart ruts (`cart_ruts.rs`, December 2026)

- `CartRoutes::of` builds two **round trips** from control points tied to the gate, the barricade, the bonfire stump and the storehouse (`STOP_IN_FRONT_OF_THE_STOREHOUSE`): one comes in east of the barricade and leaves west of it, the other the reverse. At the storehouse each makes a U-turn away from the building (`Turn`: a tight one and a wide one), so the ruts never just end there (the user did not want the cart to look like it backed out). The return west of the barricade goes around the stump (`AROUND_THE_STUMP`) and below the barricade's corner (`HEADING_HOME`). Each trip is split in two drawn paths, in and out (4 in all, `MAX_RUT_PATHS`), at most 88 points (`MAX_RUT_POINTS`, the same as the shader array); `route_ends` gives where each path ends (`GroundSettings::rut_ends`).
- Each point is packed as `(x, z, along, spread)`: `along` is the distance from the start of its route and restarts at 0 for the next route (that is how the shader knows where a route ends: a segment whose `along` does not grow is skipped); `spread` is how far the passes may wander there (clearance to the nearest collider minus gauge and wheel room, up to 0.45 m), so they bunch up in the funnel by the barricade.
- **Drawn in the shader, not in the height map:** a rut is about 0.2 m wide, narrower than the 0.25 m terrain grid, and as geometry it would also make a step under the hero's feet. `rut_profile` finds the closest segment, its signed lateral distance, `along` and `spread`, and draws **four passes** (`RUT_PASS_*`: each drifts sideways by a sine of `along` with its own bias, wave and phase, and is weaker than the last), each a pair of grooves at ±`RUT_HALF_GAUGE` with a raised lip (`RUT_LIP` 0.3). Its gradient tilts the normal (`RUT_DEPTH` 0.044 m) and the inside darkens toward damp mud (`RUT_MUD_SHADE` 0.6, `RUT_COLOR_SHARE` 0.72, `RUT_WET_ROUGHNESS` 0.54).
- **Irregular wear and short gaps:** each pass varies along its length (`pass_wear`, 45%–100%), a shared two-octave world-space mask (`patch_keep`, `smoothstep(0.18, 0.52, ...)`) lets the trail soften and occasionally break up in short patches, and `ground_softness` (0.55–1.0) makes ruts bite deeper in mud and snow than on dry dirt, gravel or grass. Keep those factors gentle enough that busy stretches (such as the barricade funnel) stay clearly readable.
- **Each path drawn on its own:** `route_grooves` runs once per path and the results are combined with `max`, so where the routes cross, one set of grooves runs over the other. Picking only the closest route per pixel (the first version) merged both into one track in the corridor and made a hard Y where they split, as if the cart broke in two. The paths take different lanes through the gate corridor (the `through_the_gate` lane offsets), so going in and coming out show as separate tracks, their passes drift out of step (`RUT_ROUTE_PHASE`) and the west one is a little fainter (`RUT_ROUTE_STRENGTH`).
- **No round caps:** the distance to a polyline curves around its ends, which drew a U joining both wheels at the end of the route (the user caught it). A point whose projection falls before the first or after the last segment of a route gets no rut.
- **Gauge:** a hand cart, 1.2 m between wheels, because the gap between the barricade's corner and the funnel's diagonal palisade is only 1.55 m. Keep the Rust and shader `RUT_HALF_GAUGE` equal.
- **Test:** no wheel of any pass (gauge plus `spread`) comes within 0.05 m of a collider except the gate; the bonfire seats count too. Moving a building usually means retuning the control points; map the free space first, as was done for the funnel.
- Tufts keep clear of the widest pass (`RUT_HALF_GAUGE + MAX_PASS_SPREAD + RUTS_KEPT_CLEAR`).

## Footprints (`footprints.rs`, December 2026)

The hero leaves prints on the refuge ground. Visual only, nothing in the simulation.

- **When and where:** `hero_sounds.rs` triggers `Footstep { foot, volume }` on each clip's contact frame (`left_contact_frame`, `right_contact_frame` in `FOOTSTEP_TIMINGS`). The same event plays the sound and leaves the print. The print sits between the ankle and toe bones of that foot and points from ankle to toe, so strafing and backpedalling look right. A new locomotion clip needs both frames, with the correct foot on each. Search bones only under `HeroModel`: the villagers share the Mixamo bone names.
- **Which mark:** `print_on` reads `RefugeGround::cover_at` under the foot. Snow gives a dark print with a pale rim, mud a wet one, dirt a soft one, and gravel and grass a faint one.
- **Lifetime:** a print lasts 32 s in two stages (`print_stage_factor`, tested by `footprints_wear_in_two_stages_before_fading_out`): fresh at 100% for 12 s (`PRINT_FRESH_SECONDS`), easing over 3 s (`PRINT_WEAR_TRANSITION_SECONDS`) into a worn 42% stage (`PRINT_WORN_STRENGTH`) held until 26 s (`PRINT_FADE_START_SECONDS`), then fading to 0 over the final 6 s. At most 180 exist, and the oldest wear out as new ones arrive.
- **Drawing:** one mesh rebuilt every frame, each print a 2 × 4 grid draped over `Terrain` (height and normal per vertex, 12 mm above the ground), with the opacity in the vertex colour. `depth_bias` −100 sorts it before the mist, steam and faded buildings. Left feet mirror the right-foot texture, so their tangent handedness flips too.
- **Textures:** `footprints.png`, `footprints_normal.png` and `footprints_surface.png` (roughness in green), an atlas of frost, soil and mud columns by boot and barefoot rows, 128 px per metre like the ground. Build and look at the preview: `python tools/build_footprint_textures.py assets/environment/refuge screenshots/footprints`
