---
name: valefrio-enemy-from-references
description: Turning a humanoid enemy the user modeled in Blender into a game enemy - projecting front and back reference images (GPT) into one texture atlas, preparing the FBX for the Mixamo auto-rigger, downloading the rig and clips from Mixamo, building the GLB with flat shading and weapons held in the hands (tools/build_deserter.py), and placing it in the game as a CreatureKind. Use when adding or changing a humanoid enemy like the Desertor Faminto, its texture, rig, clips, weapons or how it stands in the level. Enemy attacks, damage and AI beyond facing the player are open decisions - ask first.
---

# Humanoid enemy from reference images

First case: the **Desertor Faminto** (`CreatureKind::Deserter`). The user models the low-poly body, helmet, tabard and weapons; the agent textures, rigs, exports and places it. Quadruped creatures with a hand-made rig follow `valefrio-creatures` instead.

## Files
| What | Where |
|---|---|
| Source blend (copy of the user's file, images relinked to `//textures/`) | `Models/deserter/deserter.blend` |
| Reference images and atlas | `Models/deserter/textures/` (`hungry-desertor-front.png`, `-back.png`, `-atlas.png`, `rusty-sword.png`, `bronken-shield*.png`) |
| Mixamo upload and downloads | `Models/deserter/mixamo/` (`deserter_upload.fbx`, `deserter_rigged.fbx`, `idle.fbx`, `walk.fbx`, `run.fbx`, `slash.fbx`, `block.fbx`, `impact.fbx`, `death.fbx`) |
| Upload export | `tools/prepare_mixamo_upload.py` |
| Game GLB build | `tools/build_deserter.py` -> `assets/models/creatures/deserter.glb` |
| Simulation | `creature.rs` (`Deserter`, `DESERTER_*`, `turned_toward`), `simulation.rs` (`hall_deserter`, `watch_player`) |
| Tests | `crates/valefrio_sim/tests/deserter.rs` |
| Client | `creatures.rs` (`DESERTER_MODEL`, `DeserterAnimations`) |

## 1. Texture by projection
The user asks GPT for a front and a back full-body image of the enemy, standing in the same pose as the model. Then:
- Line the front image up with the front orthographic view and measure meters per pixel and the image origin (deserter: 0.0012586 m/px). UV of a point: `u = ((x - X0)/s + 0.5)/width`, `v = ((z - Z0)/s + 0.5)/height`.
- Atlas = front on the left half, back mirrored on the right half (`0.5 + (1 - u)/2`). Each face takes the back when its normal points backward (`n.y > 0.15`), or, when it is sideways, when its center is behind the mean depth.
- Pad the atlas: the image background (median of the top and bottom rows) is masked out and the colors grow outward ~40 pixels, or seams show white slivers.
- Every piece gets the UV map `projection` and the single material `deserter_atlas` (roughness 1).
This was done live in Blender through the MCP, not by a script; repeat it the same way and **show renders before saving**. If new images do not fit the model (arms narrower, etc.), say so instead of forcing them: the user reverted a pixel-style attempt.

## 2. Mixamo
- `tools/prepare_mixamo_upload.py` relinks the images, saves the blend and exports the visible meshes of `Collection 1` as FBX with the texture embedded:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/deserter/deserter.blend --python tools/prepare_mixamo_upload.py -- Models/deserter/mixamo/deserter_upload.fbx`
- Upload in mixamo.com (the user logs in; never type the password). Auto-rigger with **No Fingers** (Standard failed with "Unknown error"). Mixamo selects ignore `form_input`: click, ArrowDown, Enter.
- Download the clips as **FBX Binary, 30 fps**; walk and run **In Place**; only `idle.fbx` **With Skin**, the rest **Without Skin**. Chrome saves to `Documents\Modeling\Characters`; move them to `Models/deserter/mixamo/`.
- Uploading a new character replaces the active one in the account: the hero's `CHARACTER_BASE` must be uploaded again before downloading hero clips.
- Mixamo returns the same vertices and UVs but smooth normals; the build flattens them again.

## 3. Build (`tools/build_deserter.py`)
`& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_deserter.py -- assets/models/creatures/deserter.glb screenshots/deserter`
- Imports `idle.fbx` with **`ignore_leaf_bones=False`**. Without fingers the hands are leaf bones, and the default import drops them: the hands lose their weights and nothing can be held (25 bones, not 20).
- Flat shading (clears custom split normals), matte materials, no normal maps, atlas from `Models/deserter/textures/`.
- Each clip is loaded from its FBX and pushed as a muted NLA track; export with `NLA_TRACKS`. Names in the GLB: `idle`, `walk`, `run`, `attack`, `block`, `impact`, `death`.
- Weapons come from `deserter.blend` by material (`Mat_ShortSword`, `Mat_Shield_Front`), with the transform applied, and are parented to `mixamorig:RightHand` / `LeftHand` **in the rest pose** (`pose_position = "REST"`, set `matrix_world`, back to `POSE`); placing them while posed makes them float away.
- The sword finds its grip by the widest slice (the guard) and the nearer end (the pommel). Blade axis = the hand's local axis that points up in the idle. The grip goes to the center of the vertices weighted over 0.5 to `RightHand` (`hand_center`): the Mixamo hand bone runs past the end of the mesh, so a point along the bone left the sword about 4 cm outside the fist.
- The shield faces the local axis that points forward in the **idle**. Mixamo rolls the left hand differently per clip, so in walk and run the shield tilts; fixing it would need a per-clip offset in the client.
- Always look at `screenshots/deserter/<clip>_<front|side|above>.png` before using the GLB.

## 4. In the game
- `CreatureKind::Deserter`: body circle `DESERTER_BODY_RADIUS` 0.35 m centered on it, blocks the player.
- The test level places one in the main hall (`hall_deserter`, x -5, z -6, facing the hall entrance).
- `watch_player`: within `DESERTER_WATCH_RANGE` (6 m) it turns toward the player at `DESERTER_TURN_SPEED` (2.5 rad/s) and reports `CreatureMoved` with `speed: 0.0`. It never moves, attacks or deals damage: those are open decisions.
- Client: scale 1.0 (the GLB is 1.70 m, the hero ~1.73 m in game), `idle` in loop; `CreatureMoved` with speed 0 keeps the idle pose. The capture script shoots `deserter.png` (facing the hero) and `deserter_turn.png` (turned in profile).
