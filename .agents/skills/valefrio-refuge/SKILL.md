---
name: valefrio-refuge
description: The Last Light refuge (the village hub) in the Valefrio game - Simulation::at_refuge, village props (Prop, PropKind) with their colliders, the open map without stone walls, the spawn point by the bonfire, exporting the art-direction props to GLB (tools/build_refuge.py), the frosty dirt ground and its variants (tools/build_refuge_textures.py, dungeon_art.rs), bonfire/forge/lantern lights and moonlight (refuge_art.rs), fading props that hide the hero (ModelOccluder), and the VIAGEM travel window of the pause menu. Use when changing the village layout, adding a village prop or NPC spot, changing its lighting or ground, or touching the travel menu.
---

# Valefrio: the Last Light refuge

Decided by the user in December 2026: the refuge is a **playable hub**, the return point between expeditions where the hero talks to the lore's NPCs (Aldous, Borin, Corvus, Maelis). The first version is a **mock** built from the art-direction props, to be polished step by step. Layout reference: `Models/refuge/reference/refuge_layout.png`; ground sheet: `Models/refuge/reference/ground_sheet.png`.

## Where things live

| What | Where |
|---|---|
| Props, colliders, layout, spawn | `crates/valefrio_sim/src/refuge.rs` (`PropKind`, `Prop`, `refuge_props`, `refuge_layout`, `REFUGE_*` constants) |
| Building the world | `Simulation::at_refuge()` (no creatures, chests, triggers, cracks or pillars; hero at `REFUGE_PLAYER_START` facing the fire, `Loadout::starter()`, running unlocked) |
| Collision and sight | `Simulation` chains `props.iter().map(Prop::obstacle)` into movement and `has_line_of_sight` |
| Open map | `DungeonLayout::open(areas, start)`: no generated walls; one `AreaKind::Ground` area of 60 × 48 m; the palisade props are the boundary |
| Tests | `crates/valefrio_sim/tests/refuge.rs` |
| Prop models | `assets/models/refuge/*.glb`, from `tools/build_refuge.py` (sources in `Models/<prop>/`, plus `tools/build_bonfire_seats.py` and `tools/build_patient.py`) |
| Ground textures | `assets/environment/refuge/ground_*.png`, from `tools/build_refuge_textures.py` |
| Models, lights, moonlight, patient | `crates/valefrio_client/src/refuge_art.rs` (`InfirmaryPatient`, `BONFIRE_LIGHTS`, `FORGE_LIGHTS`, `ANVIL_LIGHTS`) |
| Ground variants | `dungeon_art.rs` (`RefugeGround`, `spawn_refuge_ground`) |
| Fade of a whole model | `occlusion_fade.rs` (`ModelOccluder`, `own_occluder_materials`) |
| Travel window | `pause_menu.rs` (`PauseMenuScreen::Travel`), `session.rs` (`RestartRequested::AtRefuge`) |

## Layout (game metres; +z is toward the camera, the fronts of the models face +z at yaw 0)

- Palisade: x ±12, z −10 (back) to +10 (front). Walls every 4 m (`PalisadeWall`, 4.16 m wide, so neighbours overlap); the sides use yaw π/2; the gate (`PalisadeGate`) is in the back wall at x 9.6, facing Montenegro; one damaged section in the front wall.
- Bonfire at the origin; spawn at (0, 3.2) facing −z, toward the fire.
- Bonfire seating ring (5 props around the fire, ~2.2–2.5 m radius, tangentially facing the flame while leaving the spawn path and station walkways clear): `LogBench` (−2.05, −1.45, yaw 0.96), `WoodBench` (2.30, −0.45, yaw 1.76), `StoneSeat` (0.70, −2.30, yaw −0.30), and two `StumpSeat`s (−1.90, 1.45, yaw 0.40 and 1.75, 1.65, yaw −0.80). Built by `tools/build_bonfire_seats.py` (`Models/bonfire_seats/bonfire_seats.blend`) using warm forge/bonfire textures (`forge_post`, `forge_planks`, `bonfire_wood`, `bonfire_stone`) and exported via `tools/build_refuge.py`.
- Back row: forge (−6, −5.5, yaw 0.3; old anvil spot filled with a smelting crucible and flux bucket), apothecary tent (−0.5, −7), scribe desk (4.9, −6.5, yaw −0.3). Front right: infirmary (7, 5) turned to the fire (yaw −2.19; back-wall shelf with colored bottles, buckets and folded `infirmary_bedding` towels, bloody cloth pile in back-right corner, and extended 1.95 × 0.90 m cot). Watchtower in the back-left corner, barricade at front left.
- Storehouse (9.7, −2, yaw −π/2): along the right palisade, its open front with the banner, crates, sacks and cart wheel turned west toward the fire, clear of the scribe, the infirmary and the gate-to-fire trail; box collider 3.1 × 1.7 m, lantern light at (−1.96, 1.68, 1.55) in model space (`120 k`, `5 m`). Well (−6, 1.5, yaw 0.3): open ground left of the fire, between the forge and the barricade, bucket and windlass facing the camera; round collider 0.98 m. Both modeled by Antigravity (`tools/build_storehouse*.py`, `tools/build_well*.py`) from 1024 px sheets (the full-size originals were not kept); colors adjusted afterwards (storehouse wall and roof brighter, well rope a darker sisal brown instead of flat beige). `tools/build_refuge.py -- assets/models/refuge storehouse well` exports only the named props. Tests: `the_storehouse_and_the_well_touch_no_other_building` (footprint edges and diagonals against every other prop's obstacles) and `the_trail_from_the_gate_to_the_bonfire_stays_open`.
- A model's yaw and its collider's yaw are the same number: `Quat::from_rotation_y(yaw)` in the client and `Obstacle::yaw` in the simulation rotate the same way.
- Not modeled yet: sleeping tents, Montenegro's wall in the background, remaining NPCs (Aldous, Corvus, Maelis), the exit to the dungeon.

## Adding a prop

1. Model it with `valefrio-props-from-reference` (its `.blend` in `Models/<prop>/`).
2. Add an entry to `PROPS` in `tools/build_refuge.py` (output name, source `.blend`, object name prefix) and run it. Each prop is re-centred on its footprint (x/y), keeping the floor at z 0; it prints the half width, half depth and height to copy into the colliders.
3. Add the `PropKind` with its `collider()` (box half extents or circle), place it in `refuge_props()`, and extend the tests if it matters to the rules.
4. In `refuge_art.rs`: `model_path`, `model_height`, and `lights` if it glows.

```
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_refuge.py -- assets/models/refuge
python tools/build_refuge_textures.py assets/environment/refuge
```

## Ground

Seven 256 px tiles (2 m each, like the dungeon floor): dirt, grass, stones, frost, heavy frost, ruts and puddle. Each 2 m block picks one by a hash of its position (`block_roll`): within 4 m of the fire only dirt, grass or stones (the fire melts the frost); along the trail from the gate to the fire, ruts; inside the palisade a mix with some frost and rare puddles; outside it, mostly frost. The ruts texture has diagonal stripes, so it never appears at random.

## Light

Outdoor areas (`refuge_art::is_outdoor`, detected from `AreaKind::Ground`) switch off the dungeon's low-light suspense setup on `Startup` and `SessionSet::Respawn`:
- **Hero torch:** not spawned outdoors (`arena.rs`).
- **Moonlight and ambient:** `DirectionalLight` with shadows (`650` lux, cool blue from back-left, matching `refuge_layout.png`) and `GlobalAmbientLight` at brightness `160` (restored to `3` in the dungeon).
- **Warm camp lights:** the bonfire uses two synchronized `TorchFlame` lights: a low shadow-casting light (`y 0.60`, `780 k` lumens, `range 5.8 m`, `radius 0.50`, `shadows: true`) and a higher non-shadow fill glow (`y 0.85`, `280 k` lumens, `range 10.5 m`, `shadows: false`). Because the geometric shadow tip of the 0.39–0.46 m seats exceeds `5.8 m`, seat shadows start dark near each seat and smoothly dissipate via light attenuation with no abrupt edge before reaching neighboring stations (bonfire meshes carry `NotShadowCaster` on `WorldInstanceReady` so cauldron, flames and tripod do not block firelight). Other lights: forge (`340 k`, `4.5 m`), anvil (`85 k`, `2.3 m`), apothecary (`160 k`, `5.5 m`), scribe (`200 k`, `6 m`) and infirmary (`180 k`, `6.5 m`). All are `SessionEntity` and leave on the next travel.
- **Fog and post-processing:** `follow_camera.rs` switches to light night mist (`density 0.016`, dark blue-slate) and `post_processing.rs` uses lighter vignette/shadow grading (`OUTDOOR_GRADING`) while keeping the PS1 dithering and 32 color levels.
- **Ambience (`ambience.rs`):** switches on `SessionSet::Respawn` to a quiet open-field night wind (`refuge_wind_loop.ogg`), tight spatial loops (`SpatialScale 0.60–0.65`) on `Bonfire` (12 s loop) and `Forge`, proximity workshop details every 6–12 s within 5.5 m (`Bonfire` crackle, `Forge` bellows/ember, `ApothecaryTent` alternating slow bubbling and glass clinks, `ScribeDesk` alternating writing and paper shuffling, `Infirmary` canvas flap), sparse immediate-on-arrival `Infirmary` cough (every 18–25 s, also publishing `InfirmaryCoughed` for the patient animation), and global crows plus spatial wind gusts, wood creaks and canvas flaps every 15–35 s (all `SessionEntity` in `SoundCategory::Ambience`).

## Traps

- The dungeon art (floor, walls, pillars, cracks) used to be spawned once at `Startup`. Since travel changes the map, it is now `SessionEntity` and is rebuilt in `SessionSet::Respawn`. `add_mipmaps` skips images that already have mips, so reloading the same textures is safe.
- `spawn_pillars` draws every `Simulation::obstacles()` entry as a stone pillar, so village colliders live in `props`, never in `obstacles`.
- A GLB's meshes sit in child entities and share materials between copies of the same model, so `CameraOccluder` (one material on the entity itself) does not work for props. Only enterable props use `ModelOccluder`: `PropKind::Infirmary` uses `ModelOccluder::roof_cutaway` to hide only its roof (`infirmary_roof`, `infirmary_front_gable`, `infirmary_crosses`) down to `Visibility::Hidden` when the hero enters or walks behind it; non-enterable props (bonfire, forge, apothecary, scribe, palisade) do not fade. `Prop::obstacles()` splits the infirmary into individual wall and furniture colliders so the hero can walk inside through the doorway.
- **Skinned attachments on scaled Mixamo FBX armatures:** `Character_Base.fbx` imports with a tiny armature scale (~`0.004`). Parenting custom meshes to a bone with `parent_type = "BONE"` blows up their transform on glTF export. Always attach custom meshes (such as patient bandages) as skinned meshes (`parent = armature`, `matrix_parent_inverse = Identity`, `mesh.transform(armature.matrix_world.inverted())`, `Armature` modifier + `1.0` vertex group for the target bone) and visually verify the re-imported GLB.
- **Shadow fadeout around low campfires:** raising a single shadow-casting `PointLight` shortens seat shadows into visible abrupt rounded caps on the ground. Keep the shadow caster low (`y = 0.60 m`) with a shorter `range` (`5.8 m`) than the geometric shadow tip, paired with a higher non-shadow fill light (`10.5 m`), so shadows naturally fade out via light attenuation.

## Villagers & Animated Refuge Characters

`Villager { kind: VillagerKind, position, yaw }` in `refuge.rs`, listed by `refuge_villagers()` and `Simulation::villagers()`; each blocks the hero with a circle of `VILLAGER_RADIUS` (0.3 m), chained into movement and sight with the props. The client (`villagers.rs`) spawns the GLB as a `SessionEntity` and plays clip 0 (`idle`) in a loop on `WorldInstanceReady`. No dialogue or interaction yet (open decision).

- **Blacksmith (Borin):** stands on the left side in front of the forge, outside its box collider, `BLACKSMITH_IN_FRONT_OF_THE_FORGE` (−1.35, 1.85) in the forge's frame (+z is the forge front; Blender -Y is game +z), rotated toward the bonfire and anvil.
- **Anvil (`PropKind::Anvil`):** separated from `forge.glb` into `anvil.glb` (with a forged `ShortSword` from `Models/deserter/deserter.blend` resting on top, outer 42% of the blade glowing cherry-red incandescent) and placed in front of Borin at `ANVIL_IN_FRONT_OF_THE_FORGE` (−1.01, 2.40) in the forge's frame (0.65 m from Borin, circle collider radius 0.30 m, warm `ANVIL_LIGHTS` overhead).
- **Nurse (Sister Maelis), not in the game yet:** `tools/build_nurse.py` appends `BASE_Low Poly Man` from `Models/character_base/character_base.blend`, reshapes it into a feminine body, builds the habit, wimple, veil, apron, belt, strap, satchel and vials with `bmesh`, projects `Models/nurse/textures/nurse_atlas.png` from the front and back of the sheet, saves `Models/nurse/nurse.blend` and exports `Models/nurse/nurse.fbx` (all meshes joined, texture embedded) for the Mixamo auto-rigger. PS1 budget: cloth is a single shell (the atlas material has backface culling off, so it is double-sided in glTF), segment counts kept low; 1,618 tris total (base body 472, blacksmith 1,876). The sheet figure is not symmetric: the projection centre follows the face and cross axis (`FRONT_CENTER_PX` 282.5, `BACK_CENTER_PX` 761.5), not the silhouette (279 / 758.5). When the wimple has few segments its top row rides up over the chin; its front is lowered (`front_drop` 0.025 and 0.050). First modeled by Antigravity in a separate experiment folder, then refined and brought in.
- **Apothecary Aldous, not in the game yet:** `tools/build_plague_apothecary.py` (same base body and flow as the nurse) builds the leather cap with crow beak and goggles, the scarf ring around the neck, mantle, long coat, sleeves, belt, bandolier, satchel and vials, projects `Models/plague_apothecary/textures/plague_apothecary_atlas.png` (from the 1536 × 1024 sheet: `METERS_PER_PIXEL` 1.79/980.5, centres 431 and 1137, ground 1005.5), and writes `Models/plague_apothecary/plague_apothecary.blend` and `.fbx` (1,964 tris). The GPT sheet drew the face slightly turned, so the atlas script mirrors the viewer-left half of the face over the right around the nose (`FACE_AXIS_PX`), wider below the beak so the head side does not inherit the beak's light colour; regenerated sheets need the axis and rows re-measured. Pitfalls met while refining Antigravity's version, all relevant to any garment built this way:
  - `BVHTree.FromBMesh` needs `bm.normal_update()` first; with zero face normals `push_out` snaps every point onto the body, so coats and mantles hug the legs instead of flaring.
  - `bmesh.ops.recalc_face_normals` picks an arbitrary side on an open single-shell sheet; run it only on closed meshes and orient sheet faces from the outer and inner rows instead.
  - With single-shell cloth, choose the projected side of open sheets (coat, mantle, collar) by position against the body depth, not by normal, and put a small front-textured panel behind a front opening so it does not show the back texture from inside.
- **Blacksmith model & strikes:** `tools/build_blacksmith.py` builds `assets/models/refuge/blacksmith.glb` from `Models/blacksmith/mixamo/idle.fbx` (30 fps, Mixamo "Unarmed Idle", With Skin, 33 bones) and `Models/blacksmith/textures/blacksmith_atlas.png`, attaches a blacksmith hammer to `mixamorig:RightHand`, and adds a procedural 3-strike `hammer` clip (clip 1, 120 frames at 30 fps) built with two-bone IK (`hero_heavy_attacks.reach_with_limb`); both clips pass `check_arm_spread` (`ARMS SUMMARY 2 ok, 0 fail`). `villagers.rs` alternates 8 s and 18 s idle pauses (`HAMMER_IDLE_INTERVALS`) before playing `hammer` once, triggering spatial `anvil_strike_0..2.ogg` at the 3 impact frames (`33.7`, `63.7`, `93.7` / 30 s).
- **Infirmary Patient (`InfirmaryPatient` in `refuge_art.rs`):** built by `tools/build_patient.py` into `assets/models/refuge/infirmary_patient.glb` from `Character_Base.fbx` scaled to exact `1.66 m` height, with skinned chest (`mixamorig:Spine1`) and right-leg (`mixamorig:RightLeg`) bandages (`Models/infirmary/textures/infirmary_bandage.png`, generated as a paler desaturated linen variant of `infirmary_bedding.png` by `tools/build_infirmary_textures.py`, plus `infirmary_red.png` blood seepage). Exports two 30 fps NLA clips (`idle` 90 frames gentle breathing loop, `cough` 60 frames gentle 3-spasm cough with head lift/turn), both passing `check_arm_spread` (`0 fail`). Spawned as a child of `PropKind::Infirmary` at `PATIENT_OFFSET` `(0.86, 0.85, 0.82)` rotated `Quat::from_rotation_x(-FRAC_PI_2)`; plays `cough` once (220 ms / 400 ms blends) whenever `ambience.rs` emits `InfirmaryCoughed`.
- Both villager models face +z at yaw 0 (Mixamo exports face Blender -Y), so a villager's yaw uses the same `Quat::from_rotation_y` as the props.
