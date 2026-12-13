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
| Weapons in the hands (shared with the hero build) | `tools/held_weapons.py` |
| Scripted clips (walk arms in guard, tired attack) | `tools/deserter_animation.py` |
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
- Each clip is loaded from its FBX and pushed as a muted NLA track; export with `NLA_TRACKS`. Names in the GLB: `idle`, `walk`, `run`, `attack`, `block`, `impact`, `death`. `slash.fbx` is no longer used by the deserter (the hero uses it as `sword_attack`).
- **Attach the weapons before generating clips.** Generating the scripted clips first left the armature in a state where the sword landed 0.9 m from the hand.
- **Walk arms:** the Mixamo walk tucks the elbows inside the shoulders and lays the shield flat. `guard_arms_while_walking` keys the 8 arm bones (shoulder, arm, forearm, hand on each side) to the idle's middle frame on every walk frame, and turns each shoulder to its **idle orientation in the armature's space** (not the chest's): the walk and run lean and twist the torso, and arms copied only in local space tilted the shield with it. The hero build uses the same function for `sword_walk` and `sword_run`.
- **Tired attack** (`build_tired_attack`, the user's design: raise the weapon with effort, then lunge to reach the prey): keys authored at 24 fps and scaled to the scene's 30 fps, 70 frames (2.333 s) with the cut at frame 30 (1.0 s). Temporary IK empties on the forearms and legs (pole angle picked by trying -180/-90/0/90), hips and spine pitched by world matrix, the right wrist path, the blade pitch (cocked back behind the head at -115 before the cut, 95-120 through the cut and on the ground), a tremble while the sword is held high, a forward step of the left foot. The right hand sits on a point at 97% of the arm's length from the shoulder at the angle of `REACH_KEYS` (degrees below horizontal: -70, -100 straight overhead, then 20 to 45 forward-down); between two reach keys the **angle** is interpolated, so the chop sweeps an arc with the arm stretched. The chop runs from frame 21 to 24 with a mild ease-in (`t ** 1.3`); a 2-frame chop snapped over 100 degrees in one game frame.
- **The shield and the arm poles follow the chest** (`chest_motion`, the Spine2 change from the guard): the left hand target is the guard hand carried by the chest plus a small offset (lifted 10-15 cm and forward during the raise). World-space offsets left the shield behind while the body lunged forward, and the left arm flipped 100 degrees at the cut. In these offsets **-Y is forward** for the deserter.
- **Check for flips:** read the baked GLB and list the biggest rotation change between consecutive keys per bone (a jump near 90-180 degrees in one frame is a flip, not motion). Everything is baked with `nla.bake(visual_keying=True)`, then the constraints and empties are removed.
- Weapons come from `deserter.blend` by material (`Mat_ShortSword`, `Mat_Shield_Front`), with the transform applied, and are parented to `mixamorig:RightHand` / `LeftHand` **in the rest pose** (`pose_position = "REST"`, set `matrix_world`, back to `POSE`); placing them while posed makes them float away.
- The sword finds its grip by the widest slice (the guard) and the nearer end (the pommel). Blade axis = the hand's local axis that points up in the idle. The grip goes to the center of the vertices weighted over 0.5 to `RightHand` (`hand_center`): the Mixamo hand bone runs past the end of the mesh, so a point along the bone left the sword about 4 cm outside the fist.
- The shield faces the local axis that points forward in the **idle**. Mixamo rolls the left hand differently per clip, so in walk and run the shield tilts; fixing it would need a per-clip offset in the client.
- Always look at `screenshots/deserter/<clip>_<front|side|above>.png` before using the GLB; the attack also renders `attack_<frame>_<view>.png` at `PREVIEW_FRACTIONS`.
- `hand_center` takes the vertices weighted over 0.5 to the hand that lie past the wrist, keeps their mean across the hand and puts the grip at the **middle of their length** along the bone. The hero's gauntlet cuff, weighted to the hand behind the wrist, had pulled the grip back to the wrist. The deserter's grip moved 1 mm.
- `held_weapons.append_weapons(materials, scale)` and `attach_shield(.., scale)` take a scale so the hero (0.46 in game) can carry the same weapons at the right size.

## 4. In the game
- `CreatureKind::Deserter`: body circle `DESERTER_BODY_RADIUS` 0.35 m centered on it, blocks the player.
- The test level places one in the main hall (`hall_deserter`, x -5, z -6, facing the hall entrance).
- It fights as a `Fighter`; its behavior, numbers and client clips are in the `valefrio-combat` skill.
- Client: scale 1.0 (the GLB is 1.70 m, the hero ~1.73 m in game). Clip timing measured from the GLB: `walk` covers 1.42 m/s, the `attack` cut is at 1.0 s of 2.333 s (`DESERTER_ATTACK_CUT_SECONDS`, `DESERTER_ATTACK_CLIP_SECONDS`), `impact` lasts 1.0 s.
