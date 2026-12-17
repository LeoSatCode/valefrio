---
name: valefrio-normal-mapping
description: Valefrio's relief (normal mapping) on the floor, walls, pillars, refuge ground and modeled props (forge, anvil, chest, refuge buildings). Covers tools/build_normal_maps.py (height taken from the texture's luminance, per-texture strength and blurs, previews), the OpenGL-style encoding, tangents written by hand in dungeon_art.rs, linear loading with CPU mipmaps, tools/relief_materials.py that wires the maps into Blender materials at export time (triangulation, export_tangents), the F6 toggle in surface_relief.rs, and what the user approved or refused. Use when adding relief to a texture or prop, tuning its strength, re-exporting a prop with relief, or debugging stones that look sunken, flat or noisy.
---

# Valefrio normal mapping (relief)

Approved by the user in December 2026: first the dungeon stone (floor, walls, pillars), then the refuge ground and the wooden patch, then the forge, anvil and chest ("ficaram bons"). Then every refuge building: bonfire, apothecary tent, scribe desk, infirmary, palisade pieces, watchtower, barricade, storehouse, well and the seats around the fire. Characters stay **without** relief: low poly with flat shading, relief would look wrong and break the PS1 look.

## Files
- `tools/build_normal_maps.py`: makes `<stem>_normal.png` beside each texture. `RELIEF` lists environment textures relative to the folder argument (`assets/environment`); `PROP_TEXTURES` lists prop textures per `Models/<folder>/textures/` with a kind (`PROP_STONE`, `PROP_WOOD`, `PROP_BARREL`, `PROP_CLOTH`); `PROP_RELIEF` adds the chest panels. Rerun after changing any texture:
  `python tools/build_normal_maps.py assets/environment screenshots/normal_maps`
  It prints the mean and 95th percentile tilt per map and writes previews (left flat, right lit from the top left; props under `props/`). **Look at the previews.**
- `tools/relief_materials.py`: `add_relief_to(objects)`, used by `build_refuge.py` and `build_containers.py` before export.
- `crates/valefrio_client/src/dungeon_art.rs`: floor, ground, wooden patch, walls and box pillars with relief.
- `crates/valefrio_client/src/surface_relief.rs`: `SurfaceRelief(handle)`, `adopt_model_relief` and the `F6` toggle.

## How the map is made
- Height = luminance, minus a wide blur (`broad_sigma`, removes painted light gradients so only stones and grout remain), then a small blur (`detail_sigma`, keeps the relief chunky: at 540 lines fine relief turns into crawling noise). Slopes are central differences scaled by `strength`.
- Atlases (`FACE_ROWS`: wall 320 rows, pillar 384) process the face and the top apart; the face wraps only across. Textures that are panels, not tiles (the chest, `"wrap": False`), never wrap.
- Settings in pixels, so they depend on resolution: 256 px dungeon textures use detail 1.3-1.5 and broad 12-16; 128 px prop textures detail 1.0-1.2 and broad 10; the 1536 px chest panels detail 6, broad 60.
- Prop kinds use `target_tilt` instead of `strength` (stone 9°, wood and barrel 8°, cloth 5°): `calibrated_normal_map` scales the strength in three passes until the mean tilt matches, capped at `MAX_CALIBRATED_STRENGTH` (14). The GPT crops vary a lot in contrast, so a fixed strength left some flat; a cap of 30 amplified the upscaled pixel blocks into staircase edges (bonfire wood, scribe wood, palisade bark), so low-detail textures end gentler (about 4.5°) on purpose.
- Target mean tilt roughly 6-12°. Values used: stone floor 14 (the torch is almost straight above the floor, where relief shows least), walls and pillars 11, wood 10, refuge dirt 12, ruts 14, stones 11, grass 10, frost 8, heavy frost 7 (its white specks become grain), puddle 7 (water), forge stone 6.5, planks and posts 8, barrel 7, canvas and leather 5, chest 32 at its resolution.
- Skip: plain dyed cloth (`infirmary_red`, `storehouse_red`: no relief to find, only noise), iron and metal (no relief, its life is the shine), glass, paper (pages, maps, parchment), herbs and other tiny details.
- Luminance lies on stains (dark moss or blood become holes); lower that texture's strength instead of hand fixing.

## Encoding and tangents (do not change one without the other)
- Map: OpenGL style, red = +u (right), green = image up (-v), blue = out. Bevy's default (`flip_normal_map_y` false).
- Bevy builds the normal as `Nt.x * T + Nt.y * B + Nt.z * N`, with `B = tangent.w * cross(N, T)`. `QuadBatch::push` sets `T` = direction of +u (corner 0 to corner 1) and `w` so that `B` points image up (corner 3 to corner 0). If stones ever look sunken instead of raised, the sign is flipped.
- Maps load through `ArtAssets::relief_texture`: `is_srgb = false`, the same nearest/linear sampler and CPU mipmaps as the colour (`add_mipmaps` box-filters; the shader renormalizes).
- Cylinder pillars (`Collider::Circle`) have no tangents and stay without relief.

## Props (GLB)
- `add_relief_to` finds each material's base colour image; if `<stem>_normal.png` exists beside it, it adds an image node (Non-Color, same interpolation and extension, same UV input) into a Normal Map node on the Principled BSDF. An FBX import may bring an empty Normal Map node (the chest does); it is reused.
- Meshes using a relief material are **triangulated** before export: the glTF exporter silently skips tangents on n-gons (cylinder caps, the chest lid). Then export with `export_tangents=has_relief`.
- It only touches the scene being exported, never the `.blend` files the user edits by hand.
- Shared materials spread relief: the anvil uses the forge materials, the seats use the bonfire and forge ones.
- `clear_scene` in `build_refuge.py` purges orphan data between props, so each GLB keeps its plain material names; before, a prop exported after another with the same material came out with `palisade_bark.004` and the like. The client looks some material names up (`fire.rs`, `refuge_art.rs`, `steam.rs`, `cauldron_brew.rs`): compare names before and after any re-export.
- Re-export after new maps:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_refuge.py -- assets/models/refuge` (or name the props after `assets/models/refuge`)
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_containers.py -- assets/models/containers "$PWD\screenshots\containers"`
- Check the GLB: every primitive whose material has `normalTexture` must have a `TANGENT` attribute, and node names must not change (the client finds `chest_lid`, `chest_lock`, roof parts and fire materials by name).
- **Trap — backward open sheets with `TANGENT`:** `export_tangents=has_relief` writes `TANGENT` on every mesh in the GLB, including double-sided open sheets without a `normalTexture`. If `bmesh.ops.recalc_face_normals` flipped an open sheet backward (as happened to `scribe_map_world`, `scribe_map_floor_plan` and `scribe_backdrop`), Bevy 0.20 stops lighting its front face with nearby point lights once `TANGENT` is present, leaving it in cold ambient shadow. Keep open sheets oriented toward the viewer (`face_front` in `tools/build_scribe.py`).

## In the game
- `SurfaceRelief(handle)` marks what can toggle. `dungeon_art.rs` inserts it; `adopt_model_relief` inserts it on any new mesh whose `StandardMaterial` has a normal map (GLB props).
- `F6` toggles all of them and shows "Relevo: aceso/apagado" for 2 s. glTF materials are shared, so one toggle covers every instance.
- Relief shows most where light arrives at a grazing angle: near the bonfire, forge and lanterns, and on walls facing the camera. Side walls seen edge-on read flat; that is perspective, do not push strength for it.
- Idea left with the user: a torch held to the side would reveal far more relief, but it changes the whole lighting.

## Testing
The user tests by hand: open the game with `cargo dev`, tell them where to look (`F5` → `Ponto de Retorno` for the dungeon) and to compare with `F6`. Never run capture mode.

## The refuge ground is separate (December 2026)

The refuge ground is no longer drawn by `dungeon_art.rs`, and its maps are no longer in `RELIEF`. `tools/build_refuge_textures.py` writes `ground_layers_normal.png` (five layers stacked, calibrated by tilt) and `refuge_ground.wesl` turns the normals to world space itself, without tangents. Details in `valefrio-refuge-ground`. Since the village got its height map, the shader adds three slopes into one normal: the terrain mesh normal (baked 2.6× steeper so it reads from the high camera), the texture relief and the cart ruts; `F6` still switches only the texture relief. The per-tile strengths listed above for dirt, ruts, stones, grass, frost and puddle are history.
