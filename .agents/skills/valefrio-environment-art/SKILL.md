---
name: valefrio-environment-art
description: Valefrio's environment art - the floor, walls, wall tops, wall base, pillars, wooden floor patch and wall cracks drawn with pixel-art textures. Covers the source images generated with ChatGPT in assets/environment/source, tools/build_environment_textures.py that turns them into game textures (seamless resize, wall and pillar atlases, improvised wall base, chroma key), the prompt style that matches the hero, chest and sword, how dungeon_art.rs maps them onto the generated map with world-space UVs, floor variants per 2 m block, nearest sampling with CPU mipmaps, and how to add a new texture or variant. Use when changing how the dungeon looks, adding or replacing a floor or wall texture, a decal, a prop texture, or the wall base.
---

# Valefrio environment art

The map is generated from `DungeonLayout` (skill `valefrio-dungeon-collision`), so floors and walls are **never modelled in Blender**: the code builds their meshes and maps tileable textures by world position. Any room shape, including future random maps, is covered automatically. Blender is only for props with their own shape (statues, altars, door frames), exported like the chest (skill `valefrio-inventory-items`).

## Files
| What | Where |
|---|---|
| Source images (ChatGPT, kept out of the build) | `assets/environment/source/ground/*.png`, `assets/environment/source/wall/*.png` |
| Texture build script | `tools/build_environment_textures.py` |
| Game textures | `assets/environment/*.png` |
| Drawing | `crates/valefrio_client/src/dungeon_art.rs` (`DungeonArtPlugin`) |

Rebuild after changing any source image, from the repository root:
`python tools/build_environment_textures.py assets/environment`

## Art style (match it in every new prompt)
Hand-painted pixel art for a low-poly late-90s / PS1 dark fantasy game: chunky visible pixels (a 128 px texture upscaled), muted rusty browns, cold greys and dark umber, dark outlines between shapes, painted highlights and ambient occlusion, matte. **No directional light baked in** (the torch lights the scene). Orthographic, straight-on, seamless on every side. Attach `assets/containers/chest/textures/chest_front.png` and `assets/weapons/GreatSword.png` as references. Decals go on a pure green (#00FF00) background.

## Scale
Everything is 128 px per metre, close to the chest's ~116.
| Game texture | Source | Size | Covers |
|---|---|---|---|
| `floor_stone.png` | `ground/rock_ground_1.png` | 256 x 256 | 2 x 2 m, plain |
| `floor_stone_moss.png` | `ground/rock_ground_3.png` | 256 x 256 | 2 x 2 m, moss and old blood |
| `floor_stone_bones.png` | `ground/rock_ground_2.png` | 256 x 256 | 2 x 2 m, skull, bones and grate: rare |
| `floor_wood.png` | `ground/wooden_ground_1.png` | 256 x 256 | 2 x 2 m |
| `wall_atlas.png` | `wall/brick_wall_1.png`, `wall/wall_top_1.png`, `wall/wall_base_1.png` | 256 x 576 | face 2 m wide x 2.5 m tall (top 320 rows, wall base in the last 51), then wall top 2 x 2 m |
| `pillar_atlas.png` | `wall/pillar_1.png` + top crop | 128 x 512 | face 1 x 3 m (capital, repeated shaft, plinth), then top 1 x 1 m |
| `wall_crack.png` | `wall/wall_crack_chromaKey.png` | 83 x 230, RGBA | 1.8 m tall decal |

The seamless resize tiles the image 3 x 3 before resizing and keeps the centre, so the edges stay seamless.

## The wall base has a slot
There is no generated wall base yet. When `source/wall/wall_base_1.png` is missing, the script improvises one from the bottom of the wall texture (darker towards the floor, dirt specks, a dark ledge line) and prints `base improvised`. To replace it, drop a seamless strip (2 m wide x 0.4 m tall, horizontal tiling only) at that path and rerun the script: it prints `base replacement`. No code changes.

## How dungeon_art.rs draws it
- **Floor:** every walkable 1 m cell (`DungeonLayout::is_walkable` at the cell centre) gets a quad. Overlapping areas are never drawn twice. UV = world position / 2 m with `Repeat`, so texture continues across cells. The variant is picked per 2 x 2 m block by a hash of the block coordinates (`floor_variant`, thresholds in `FLOOR_VARIANTS`: 8% bones, 30% moss, the rest plain), so it is stable between runs. All cells of one variant share one mesh: three floor entities in total.
- **Walls:** each wall is a custom box (`BlockArt`, four sides + top, no bottom) sampling regions of the atlas. Because walls sit on the 1 m grid and the texture covers 2 m, each face uses half the atlas width, chosen by the face's left edge along its right vector (`wall_block_art`), so neighbouring blocks continue the pattern without wrapping. Only four meshes exist (one per x/z parity), but **each wall keeps its own material** for the occlusion fade.
- **Pillars:** `pillar_block_art` maps the whole pillar face on each side and the top region on the top. A `Collider::Circle` obstacle still falls back to a cylinder.
- **Wooden patch:** one quad per `SurfaceKind::Wood` patch, 1 cm above the floor, world UVs. Stone patches draw nothing (the floor is already stone).
- **Wall cracks:** a `Rectangle` with the crack texture, `AlphaMode::Mask(0.5)`, 2 cm off the wall face, turned with `facing_rotation`.
- **Sampling:** textures load with `ArtAssets::pixel_texture`: nearest magnification (crisp pixels up close), linear minification and mipmaps, `Repeat`. Bevy does not make mipmaps for PNG, so `build_pending_mipmaps` box-filters the chain on the CPU once each image loads. Without mipmaps, walls seen edge-on in corridors turned into flickering noise.
- **Relief:** the stone floor, wooden patch, refuge ground, walls and box pillars have normal maps (`*_normal.png`). Everything about them is in the skill `valefrio-normal-mapping`.

## Known look
- Wall and pillar tops are above the torch (2.1 m), so they get no light and read as black, as did the old flat walls. The `wall_top` region exists for when the lighting or a top-down light changes.
- Faces seen at a grazing angle (east and west walls) show the stones as slanted "scales": that is perspective, not a UV bug.

## Adding or changing art
1. Generate the image with the style above and save it in `assets/environment/source/<ground|wall>/`.
2. Add it to the script (`FLOORS` for a floor, or a new builder), rerun, and look at the output (resize ×2 with nearest to inspect).
3. Use it in `dungeon_art.rs` (a floor variant is one line in `FLOOR_VARIANTS`).
4. Run capture mode and **look at the PNGs**, including a zoom on the new surface.
5. Update this skill.

## Props modeled by script from a reference sheet
Props and buildings built by script from a ChatGPT reference sheet (the refuge's forge) have their own skill: `valefrio-props-from-reference`.
