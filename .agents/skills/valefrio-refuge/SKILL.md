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
| Prop models | `assets/models/refuge/*.glb`, from `tools/build_refuge.py` |
| Ground textures | `assets/environment/refuge/ground_*.png`, from `tools/build_refuge_textures.py` |
| Models, lights, moonlight | `crates/valefrio_client/src/refuge_art.rs` |
| Ground variants | `dungeon_art.rs` (`RefugeGround`, `spawn_refuge_ground`) |
| Fade of a whole model | `occlusion_fade.rs` (`ModelOccluder`, `own_occluder_materials`) |
| Travel window | `pause_menu.rs` (`PauseMenuScreen::Travel`), `session.rs` (`RestartRequested::AtRefuge`) |

## Layout (game metres; +z is toward the camera, the fronts of the models face +z at yaw 0)

- Palisade: x ±12, z −10 (back) to +10 (front). Walls every 4 m (`PalisadeWall`, 4.16 m wide, so neighbours overlap); the sides use yaw π/2; the gate (`PalisadeGate`) is in the back wall at x 9.6, facing Montenegro; one damaged section in the front wall.
- Bonfire at the origin; spawn at (0, 3.2) facing −z, toward the fire.
- Back row: forge (−6, −5.5, yaw 0.3), apothecary tent (−0.5, −7), scribe desk (6, −6.5, yaw −0.3). Front right: infirmary (7, 5) turned to the fire (yaw −2.19). Watchtower in the back-left corner, barricade at front left.
- A model's yaw and its collider's yaw are the same number: `Quat::from_rotation_y(yaw)` in the client and `Obstacle::yaw` in the simulation rotate the same way.
- Not modeled yet: benches around the fire, sleeping tents, Montenegro's wall in the background, NPCs, the exit to the dungeon.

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
- **Warm camp lights:** the bonfire (`TorchFlame`, `1.8 M` lumens, `16 m`, `radius 0.35`, casting shadows; its own meshes carry `NotShadowCaster` on `WorldInstanceReady` so the cauldron, flames and tripod do not block the firelight), forge (`550 k`, `7 m`), apothecary (`160 k`, `5.5 m`), scribe (`200 k`, `6 m`) and infirmary (`180 k`, `6.5 m`). All are `SessionEntity` and leave on the next travel.
- **Fog and post-processing:** `follow_camera.rs` switches to light night mist (`density 0.016`, dark blue-slate) and `post_processing.rs` uses lighter vignette/shadow grading (`OUTDOOR_GRADING`) while keeping the PS1 dithering and 32 color levels.
- **Ambience (`ambience.rs`):** switches on `SessionSet::Respawn` to a quiet open-field night wind (`refuge_wind_loop.ogg`), tight spatial loops on `Bonfire` (fire + close-range cauldron), `Forge` and `ApothecaryTent`, proximity workshop details every 6–14 s within 5.5 m (bellows/ember pop at `Forge`, glass clink at `ApothecaryTent`, parchment at `ScribeDesk`, canvas flap at `Infirmary`), and sparse distant crows (toward Montenegro `-z`), wind gusts, wood creaks and canvas flaps every 15–35 s (all `SessionEntity` in `SoundCategory::Ambience`).

## Traps

- The dungeon art (floor, walls, pillars, cracks) used to be spawned once at `Startup`. Since travel changes the map, it is now `SessionEntity` and is rebuilt in `SessionSet::Respawn`. `add_mipmaps` skips images that already have mips, so reloading the same textures is safe.
- `spawn_pillars` draws every `Simulation::obstacles()` entry as a stone pillar, so village colliders live in `props`, never in `obstacles`.
- A GLB's meshes sit in child entities and share materials between copies of the same model, so `CameraOccluder` (one material on the entity itself) does not work for props. Only enterable props use `ModelOccluder`: `PropKind::Infirmary` uses `ModelOccluder::roof_cutaway` to hide only its roof (`infirmary_roof`, `infirmary_front_gable`, `infirmary_crosses`) down to `Visibility::Hidden` when the hero enters or walks behind it; non-enterable props (bonfire, forge, apothecary, scribe, palisade) do not fade. `Prop::obstacles()` splits the infirmary into individual wall and furniture colliders so the hero can walk inside through the doorway.

## Villagers (NPCs)

`Villager { kind: VillagerKind, position, yaw }` in `refuge.rs`, listed by `refuge_villagers()` and `Simulation::villagers()`; each blocks the hero with a circle of `VILLAGER_RADIUS` (0.3 m), chained into movement and sight with the props. The client (`villagers.rs`) spawns the GLB as a `SessionEntity` and plays clip 0 (`idle`) in a loop on `WorldInstanceReady`. No dialogue or interaction yet (open decision).

- **Blacksmith (Borin):** stands in front of the forge, outside its box collider, `BLACKSMITH_IN_FRONT_OF_THE_FORGE` (0.6, 1.85) in the forge's frame (+z is the forge front; Blender -Y is game +z), rotated by the forge's yaw and facing the same way as the forge front, toward the bonfire. The user first got him behind the anvil, inside the structure, and asked for him in front of it, where the hero can walk up to him.
- Model: `tools/build_blacksmith.py` builds `assets/models/refuge/blacksmith.glb` from `Models/blacksmith/mixamo/idle.fbx` (Mixamo "Unarmed Idle", With Skin, 33 bones with index fingers) and `Models/blacksmith/textures/blacksmith_atlas.png`; the modeling and texture steps are in `valefrio-enemy-from-references` section 5. The build runs the arm-spread check (`ARMS SUMMARY 1 ok`).
- Both models face +z at yaw 0 (Mixamo exports face Blender -Y), so a villager's yaw uses the same `Quat::from_rotation_y` as the props.
