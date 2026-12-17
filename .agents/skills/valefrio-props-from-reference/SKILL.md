---
name: valefrio-props-from-reference
description: Modeling a Valefrio prop or building entirely by script in Blender from a ChatGPT reference sheet (front, side, back and top views) - prompts for the sheet, cropping seamless pixel-art textures out of it (tools/build_forge_textures.py), building every piece with bmesh in world coordinates with world-space UVs, flat shading and Closest sampling (tools/build_forge.py), emissive embers, arches, pleated bellows, hanging tools, preview and close-up renders, and running the same script live in the user's Blender through the MCP add-on. Done so far for the blacksmith forge and the apothecary tent of the Last Light refuge. Use when the user asks to model a prop, building or set piece from an image, to improve one by script, or to add another piece of the refuge (apothecary tent, scribe's desk, bonfire, palisade, city gate).
---

# Props modeled by script from a reference sheet

The user generates a reference sheet in ChatGPT and asks for the model by script. Hard-surface pieces made of boxes, cylinders and planks come out well this way in the PS1 low-poly style; organic pieces (bellows, cloth, tools) need close-ups and a second pass, and the user may refine by hand afterwards. The first props were the blacksmith forge and the apothecary tent of the **Refúgio da Última Luz** (December 2026; the user on the forge: "ficou ótimo"). They are versioned since the refuge entered the game (December 2026); `tools/build_refuge.py` exports them to GLB (skill `valefrio-refuge`). The village itself is still an **open decision**: nothing of it goes into the game, there is no GLB export and no scene, until the user decides.

## Files
| What | Where |
|---|---|
| Reference sheet from ChatGPT | `Models/<prop>/reference/<prop>_sheet.png` (convert the pasted `.webp` to PNG) |
| Shared texture code | `tools/prop_textures.py` (`build_textures`: crop, nearest, seamless, optional planks and brighten) |
| Shared model code | `tools/prop_builder.py` (shape helpers, materials, world UVs, `cylinder_uvs`, `make_object`, previews, `run`) |
| Per prop | `tools/build_<prop>_textures.py` (just the crop boxes) and `tools/build_<prop>.py` (the shapes) |
| Props done | `forge` (collection `Forge`), `apothecary` (collection `Apothecary`), `scribe` (collection `Scribe`), `infirmary` (collection `Infirmary`), `bonfire` (collection `Bonfire`), `palisade` (collection `Palisade`), `storehouse` (collection `Storehouse`), `well` (collection `Well`) |
| Output | `Models/<prop>/textures/*.png`, `Models/<prop>/<prop>.blend` |
| Previews | `screenshots/<prop>/` (ignored by git) |

`Models/` and `tools/` are outside the player build (`.releaseignore`). For a new prop, write the two small per-prop scripts on top of the shared modules; anything generic you write goes into the shared modules. A prop script imports `prop_builder` after putting `tools/` on `sys.path` and calls `importlib.reload(prop_builder)`, because the live Blender keeps the module cached between runs. The forge was moved onto the shared modules without changing a pixel (compare a render and the textures before and after such a refactor).

## 1. The reference sheet (prompts)
Always start the prompt with the style line and attach `assets/containers/chest/textures/chest_front.png`, `assets/weapons/GreatSword.png` and a capture of the deserter:
```
Style: hand-painted pixel art concept for a low-poly late-90s PS1 dark fantasy game, chunky visible pixels, muted rusty browns, cold greys and dark umber, dark outlines, matte surfaces, grim and desperate mood. Match the attached chest, sword and character references.
```
Then ask for a model sheet: "Model reference sheet of <prop>: <parts>. Front view, side view and back view (and top view), orthographic, neutral grey background, no perspective, no shadows baked in." The refuge prompts given to the user: bonfire, forge, apothecary tent, scribe's desk, a prop sheet (tent, bedroll, crate, barrel, sack, palisade stake, palisade wall and gate), Montenegro's wall and gate, and three NPCs in A-pose front and back (blacksmith, plague apothecary, old scribe).

Reading the sheet: GPT views are **not** truly orthographic (the roof underside shows) and disagree in details (the forge's roof was almost flat in front and a steep lean-to from the side; the top view had a piece that exists nowhere else). Pick the clearest view for each decision, use the others for proportion, and tell the user which one you followed.

## 2. Textures cropped from the sheet
- `CROPS` maps a material name to a pixel box on the sheet. Each crop is scaled to 128 px with **nearest** and made seamless by cross-fading with a copy rolled by half (`seamless`, `SEAM_BLEND` 0.25).
- Keep every box **inside the drawing**: background grey at a crop edge ends up in the middle of the tile after the roll. Check with a 2×2 tiled preview, scaled with nearest.
- A texture that wraps once around a cylinder (the barrel's staves and hoops) stays whole (`WRAPPED_WHOLE`): rolling it doubles the hoops.
- When the sheet has no clean patch of a material, derive it: the planks are the post wood cut into 32 px boards, each shifted vertically, with a dark 2 px gap.
- Forge materials: stone, post wood, planks, canvas, iron, leather, barrel. Tent: canvas, crate wood (also used for the posts, the shelf and the table), barrel, green and purple herbs (brightened ×1.45 and ×1.5, they were near black on the dark tent wall), mortar stone.
- **Save the sheet at its full resolution** (the GPT sheets are 1536 × 1024). The first scribe sheet was saved at 1024 × 682, so every crop was a few dozen pixels, blurry and grey once tiled; the wood, the parchment and the book pages only matched the forge and the tent after re-saving the original and cropping again. A wood crop should be at least 30 × 40 px of the sheet, taken between iron straps (a strap edge leaves a grey line in the tile).
- Antigravity receives attached images as a 1024 px JPG, so its sheets are small by nature: take the biggest clean patch you can, never a 30 px one (a tiny crop tiles into big blobs).
- **Cloth with folds**: a crop across folds keeps the fold shading and tiles into diagonal stripes. Prefer the flattest panel of the sheet, and list it in `flattened` (`build_textures`): it subtracts a 14 px blur and adds back the mean, so the spots stay and the shading goes. Brighten afterwards if the cloth looks muddier than the sheet (infirmary canvas ×1.25). Bedding linen can be the same flat cloth, brighter.
- **Thin diagonal parts** (tripod legs, poles): list the crop in `straightened` with the part's angle from vertical (`{"bonfire_wood": -25.0}`); the sheet is rotated about the box centre before cropping, so the box can sit inside the leg. Find the leg's columns by saturation (the grey background has almost none) and keep the box a pixel inside them, or a grey stripe tiles into the wood. Never crop wood next to the fire: the glow turns it orange.
- **Stakes and logs**: crop one straight stake between its rope lashings, a pixel inside its edges (find the columns whose whole height is saturated: the grey background is not). A square crop across two stakes picks up the gap and blue-grey highlights. The palisade bark is a 13 × 34 px stake; its tips are the same crop ×1.4.
- **Kits of several pieces** (the palisade: segment, damaged fence, corner, gate, watchtower, barricade, in a row ~29 m wide): the 3/4 camera backs off to `max(10, 1.6 × scale)` so a wide kit fits; props up to scale 6.25 keep the old 10 m camera.
- `brighten` on a planks source also brightens the planks made from it.
- When Antigravity says it built a prop, it ran Blender in the background: the user's open Blender shows nothing until the script is exec'd there through the MCP (section 4).
- Iron straps and bands are near black (`(0.025, 0.024, 0.024)`), not grey: a mid grey reads like tape. Locks and clasps are a dark brass colour as a separate piece.
- Small, shiny or mixed things (copper, glass, corks, rope, iron, flame) read better as **flat colours** (`color_material`) than as crops: the copper crop of the alembic caught its white stand.

## 3. The model by script
- Build every piece with `bmesh` **in world coordinates** (object at the origin): `add_box`, `add_rotated_box`, `add_cylinder` (low segment count: 6 to 12), `add_frustum` (hood from the furnace to the chimney), `add_prism` (extrude any outline), `add_bar` (a box from one point to another, for braces, tongs, handles).
- UVs by world position per face (`world_uvs`: the dominant normal axis picks the plane), with a tile size in metres per material (`TILE_METERS`, about 0.35 to 1.1 m). Texel density then stays even on every piece without unwrapping. Cylinders that need one wrap get their own mapping (`barrel_uvs`: angle around, height up, caps on another material, the seam face fixed so it does not span the whole texture).
- Materials: Principled, metallic 0, roughness 1, image node with `Closest`, backface culling off (the canvas is a single sheet). Flat shading on every polygon. Glow: a Principled with emission (`forge_embers`, strength 4) and a dark soot face with a faint orange emission for the hearth mouth.
- Random variation from `random.Random(SEED + n)`, never the global random, so a rebuild gives the same model: board jitter, twist and length, canvas sag and torn flap, ember chunks.
- One object per piece and material, all in the `Forge` collection; a rebuild deletes and recreates only that collection.
- Scale: the hero is 1.8 m, so roofs start above 2.1 m. Forge: 4 m wide, lean-to roof 2.1 m in front and 2.7 m at the back, furnace 1.3 × 0.85 × 0.95 m, chimney to 3.35 m through a gap left in the roof boards.

### Shapes that worked (copy them)
- **Arched opening** (`arch_outline`, `hearth_frame`): an outline of straight jambs plus a half circle; the stone frame is two jambs, a sill and an odd number of voussoirs placed on the arch, each rotated by `π/2 − angle` about Y so its local Z points outward, the middle one slightly taller as a keystone. The opening is one n-gon face just in front of the wall.
- **Bellows** (`bellows_outline`, `hinged`, `bellows`): a teardrop outline (narrow neck at the nozzle, a half circle at the wide end); two boards are that outline hinged at the nozzle by ± the opening angle and extruded; the leather is rings between the two boards along the outline, with alternate rings pushed outward along the outline normal (pleats), more toward the wide end. Place it in a local frame (along, across, up) tilted so the wide end rises.
- **Hanging tools**: tongs as two crossed arms (handle to rivet, rivet to jaw, jaw to tip) with a rivet block; hammers resting head-on on the rack with the handle hanging; small hooks on the rack.
- **Lean-to roof**: rafters tilted by the slope, boards as separate jittered boxes on top, a canvas grid laid over part of it with a jagged flap hanging at the front.
- **Cloth** (`add_sheet`, rows of points): a gable tent roof as a height function (`roof_z`: straight from the ridge to the eaves minus a sine sag, the ridge a little lower at the back), hems that swag between supports and tear (`torn`: a random drop, sometimes a deep notch), walls as columns from a torn bottom to the roof line with a sine fold, and **tied-back curtains** as rows whose width narrows to the tie and flares again at the floor.
- **Hanging herb bundles**: a small tied neck plus 14 thin bars from the neck splaying down at random angles and lengths. A solid cone with spikes looked like a dark lampshade.
- **Glassware and alembic**: round flasks (squat `add_sphere` + neck), tall bottles (cylinder, shoulder cone, neck), cork caps; the alembic as a copper pot sphere, a neck, a smaller head sphere and a bent tube, on a three-legged iron stand over a small emissive flame cone.
- **Hanging map & open book**: `unit_quad_uvs` / `book_page_uvs` map a single `wrapped_whole` crop (`0..1`) onto a quad or page block so a compass rose or printed text lines stay intact and legible instead of tiling.
- **Tapered quill & cantilevered awning**: a quill vane made with `add_prism` from a 5-point tapered outline reads like a feather instead of a flat paddle; a two-post back frame with diagonal knee-braces (`Scribe`) supports an awning without front posts blocking the desk.
- **Emblem patches on cloth (`Infirmary`)**: crop a clean seamless patch of the red emblem cloth (`infirmary_red`) and lay thin cross shapes (`add_box` on walls/banner, `add_sheet` hugging `roof_z` on the pitched roof) proud of the canvas by ~1.5 cm so emblems stay sharp without distorting on tattered hems.
- **Stone ring, tripod & chain (`Bonfire`)**: squashed low-poly `add_sphere` boulders (`segments=7, rings=4, squash=0.65..0.85`) read as rugged fieldstones (cylinders look like flat drums); alternating 90° rectangular `add_rotated_box` links form a legible iron chain hanging a cast-iron cauldron from a 3-pole tripod lashed with stacked tilted rope cylinders.
- **Modular defensive kit (`Palisade`)**: lay multi-piece kits (segment, damaged segment, 90° corner, double gate, watchtower, barricade) along a single `X` row so front/back/top views and per-module close-ups never occlude each other; split sharpened stakes into bark shaft + brightened conical tip (`palisade_tip`) and bind rails with `add_rope_x`.
- **Supply storehouse (`Storehouse`)**: continuous asymmetric gable + right lean-to roof (`roof_height(x)` with solid plank sheathing under jittered overlapping roof boards so orthographic side views leak no sky gaps), X-braced crates with near-black iron corner hardware, leaning 12-segment spoked cart wheel with an iron tire ring, and plump lying/standing burlap grain sacks with pinched tied necks (`flattened` cloth crop).
- **Hollow masonry & bucket (`Well`)**: `add_hollow_taper` builds genuine hollow circular rings (the stone curb + overhanging coping rim over a deep water disk, and the tapered wooden bucket wall over a recessed water disk) so top and 3/4 views look open inside instead of capped; broken-plank roof holes are cut by splitting selected boards into upper/lower stubs while keeping intact boards snug (`board_w + 0.004`) so no unwanted pinstripe slits appear.

### Pitfalls met
- The game camera looks down at about 45° (`CAMERA_OFFSET` 5.5 up, 4.5 back): an awning over a whole open stall hides everything under it. Add a `game_view` close-up (camera ~6 m ahead and 6.4 m up) and either keep cloth over the back strip only or fade the roof near the hero (`ModelOccluder::roof_cutaway`, the scribe stall's canopy and front beam); a map or plan that must read as a specific picture should not be drawn procedurally (crisp vector-like lines clash with the painted textures): draw it at several times the texture size with thick strokes (or borrow the frame of public-domain art) and shrink, sepia, age and posterize it as `tools/build_scribe_maps.py` does; the user wants invented content, not real-world maps, and give paper a torn irregular outline instead of a clean rectangle.
- Tent interiors are lit like the outside in Workbench; the dark interior of the sheet comes from the game's torch light, so do not paint it into the textures.
- The bellows first sat in a 0.4 m gap between the furnace and the corner post: it poked out of the frame and hid behind the front post. Leave room for a piece where the camera will see it, and move the big pieces if needed (the furnace moved 0.3 m).
- Thin pieces (tongs at 2.5 cm) vanish in the whole-prop views. Render close-ups of every small piece before saying it works.
- A Workbench preview with specular paints a grey stripe on the flat face that faces an orthographic camera; previews run with `show_specular_highlight = False`.
- Opaque glass (`color_material`) inside a lantern hides the emissive flame in Workbench `TEXTURE` mode; an open iron cage around an emissive core reads as a lit lantern.
- A long front valance on a cantilevered awning can hang down in front of a hanging map in the orthographic front view; keep `VALANCE_DROP` short enough to clear the map.
- Keep tent ridge beams tucked below `roof_z` and hang freestanding banners forward of their mast; otherwise beams slice roof emblems in the top view and masts cut banner crosses in half. Exterior barrels next to canvas walls must sit at least `radius + 0.06 m` outside the wall plane so they never poke indoors.
- Placing modular kit pieces in two rows (`y` front and back) makes front views overlap and can trap a back-row close-up camera inside a front-row structure (e.g. watchtower legs); lay multi-piece kits in a single unobstructed row along `X`.
- Separate jittered roof boards with small gaps between them let the background show through as vertical slits in orthographic side views; place a solid roof sheathing slab just below the outer boards. Also check standing/lying squashed `add_sphere` sacks from the side so their bottom never dips below `z = 0`.

## 4. Running it
Textures, then the model with previews (from the repository root):
```
python tools/build_forge_textures.py Models/forge/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_forge.py -- Models/forge/forge.blend "$PWD\screenshots\forge"
python tools/build_apothecary_textures.py Models/apothecary/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_apothecary.py -- Models/apothecary/apothecary.blend "$PWD\screenshots\apothecary"
python tools/build_scribe_textures.py Models/scribe/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_scribe.py -- Models/scribe/scribe.blend "$PWD\screenshots\scribe"
python tools/build_infirmary_textures.py Models/infirmary/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_infirmary.py -- Models/infirmary/infirmary.blend "$PWD\screenshots\infirmary"
python tools/build_bonfire_textures.py Models/bonfire/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_bonfire.py -- Models/bonfire/bonfire.blend "$PWD\screenshots\bonfire"
python tools/build_palisade_textures.py Models/palisade/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_palisade.py -- Models/palisade/palisade.blend "$PWD\screenshots\palisade"
python tools/build_storehouse_textures.py Models/storehouse/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_storehouse.py -- Models/storehouse/storehouse.blend "$PWD\screenshots\storehouse"
python tools/build_well_textures.py Models/well/textures
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_well.py -- Models/well/well.blend "$PWD\screenshots\well"
```
`run(build, prefix, center, scale, close_ups)` clears the factory scene, builds, renders front, side, back and top (orthographic) and a 3/4 view, then one perspective close-up per entry of the prop's `*_CLOSE_UPS` (camera position, target), saves the `.blend` and makes the texture paths relative.

**Live, in the user's Blender** (they like to watch): with the Blender MCP add-on connected, `exec` the same file and pass `__file__`, then set the 3D view to Material Preview and frame the collection. It only replaces the `Forge` collection; hide (never delete) the default `Cube`. The MCP window screenshot may show a stale frame: trust the data (`bpy.data.collections`) and the background previews, and tell the user.

## 5. Done means
- Previews and close-ups looked at and sent to the user, with what came out weak said plainly.
- The `.blend` saved in `Models/<prop>/`, this skill and `AGENTS.md` updated.
- No game launch and no GLB while the village is undecided.
