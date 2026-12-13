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
| Mixamo upload and downloads | `Models/deserter/mixamo/` (`deserter_upload.fbx`, `deserter_rigged.fbx`, `idle.fbx`, `walk.fbx`, `run.fbx`, `slash.fbx`, `block.fbx`, `impact.fbx`, `death.fbx`, `winded.fbx`, `scream.fbx`, `lunge.fbx`, `bite.fbx`) |
| Upload export | `tools/prepare_mixamo_upload.py` |
| Game GLB build | `tools/build_deserter.py` -> `assets/models/creatures/deserter.glb` |
| Weapons in the hands (shared with the hero build) | `tools/held_weapons.py` |
| Clip edits (walk hands, tired attack from the Mixamo slash, arms moved out of the torso) | `tools/deserter_animation.py` |
| Elbows-inside-the-torso check (also run by the build) | `tools/measure_arm_spread.py` |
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
- Uploading a new character replaces the active one in the account: the hero's `CHARACTER_BASE` must be uploaded again before downloading hero clips. To switch back to the deserter, upload `deserter_rigged.fbx`: Mixamo recognizes the rig and skips the auto-rigger.
- Mixamo returns the same vertices and UVs but smooth normals; the build flattens them again.

## 3. Build (`tools/build_deserter.py`)
`& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_deserter.py -- assets/models/creatures/deserter.glb screenshots/deserter`
- Imports `idle.fbx` with **`ignore_leaf_bones=False`**. Without fingers the hands are leaf bones, and the default import drops them: the hands lose their weights and nothing can be held (25 bones, not 20).
- Flat shading (clears custom split normals), matte materials, no normal maps, atlas from `Models/deserter/textures/`.
- Each clip is loaded from its FBX and pushed as a muted NLA track; export with `NLA_TRACKS`. Names in the GLB: `idle`, `walk`, `run`, `attack`, `block`, `impact`, `death`, `winded`, `scream`, `lunge`, `bite`; `attack` is built from `slash.fbx`.
- **Attach the weapons before generating clips.** Generating the scripted clips first left the armature in a state where the sword landed 0.9 m from the hand.
- **Edit Mixamo clips, do not replace them.** The user prefers the motion-capture base with corrections on top. Replacing the arms with a frozen guard looked stiff, and the fully scripted IK attack (removed) flickered and never looked natural.
- **Walk:** `walk.fbx` was downloaded with **Character Arm-Space 75** (default 50 kept the elbows against the thin torso). `hold_weapons_like_the_guard` keeps the Mixamo arm swing and only turns each **hand** so the weapon keeps the idle's orientation relative to the hips (sword up, shield facing forward); without it the horizontal forearm laid the shield flat.
- **Elbows glued to the body (fixed December 2026, the user saw it after a hit and after his strike):** the deserter's raw Mixamo `impact.fbx`, `slash.fbx` and `death.fbx` start and end with the elbows inside the torso (spread 0.5 to 0.6 of the shoulder half-width; the idle is 1.8). Any blend into or out of such a clip pulls the arms against the body for the 150 ms blend and the whole clip.
  - `move_from_the_guard_arms(armature, action, idle_action, release_frames=None)` keeps the Mixamo motion of the shoulder, arm, forearm and hand bones as a change from the clip's first frame and applies it on top of the idle's arm pose, so the clip starts (and, for a clip that returns to its first pose, ends) in the idle arms. With `release_frames` the correction fades out over those frames (smoothstep) and the rest of the clip is pure Mixamo: `death` uses 24 frames (`DEATH_ARMS_RELEASE_FRAMES`) so the fall starts from the guard and the body still lands as captured, arms not pushed into the floor.
  - Applied to `impact`, to `slash.fbx` **before** `build_tired_slash`, and to `death`. Results (spread left/right): `impact` 1.82/1.74 at both ends, `attack` 1.82/1.74 at both ends and 0.89 at the chop with the sword arm in front of the chest.
  - **Guard against it coming back:** `build_deserter.py` runs `check_arm_spread` (from `tools/measure_arm_spread.py`, see `valefrio-hero-animation` section 4) on `CLIPS_IN_GAME` before exporting and prints `ARMS FAIL` lines. A clip added to the client must be added to `CLIPS_IN_GAME`, and the build must end with `ARMS SUMMARY ... 0 fail`.
  - Still raw and failing, but not played in the game yet: `block` (right elbow 0.68) and `run` (both arms inside the torso the whole cycle). Run them through `move_from_the_guard_arms` before the deserter's shield guard or sprint uses them.
- **Winded** (`winded.fbx`, Mixamo "Mutant Breathing Idle", downloaded on `deserter_rigged` at Character Arm-Space 75, Without Skin): the arms pass the check as downloaded (spread 1.4/1.2), but the hanging hand held the sword point up past the helmet. `let_the_sword_hang` turns only the right hand, about the wrist, every frame, so the blade axis (the hand's local axis that points up in the idle) points along `HANGING_BLADE` (down and a little forward); the tip ends near the knee. The rest is the Mixamo motion.
- **Desperate clips** (`scream.fbx` Zombie Scream, `lunge.fbx` Vampiric Bite, `bite.fbx` Zombie Neck Bite, all on `deserter_rigged` at Arm-Space 75, Without Skin): as downloaded the zombie arms start and end with the elbows in the torso (check FAIL on all three). `move_from_the_guard_arms(..., actions["winded"])` (listed in `DESPERATE_CLIPS`) moves the arms onto the winded pose's arms, keeping the clip's own motion: all pass (`ARMS SUMMARY 9 ok, 0 fail`). The Vampiric Bite leaps about 1.1 m forward with its hips; `keep_hips_in_place` keeps the hips over the first frame's spot (height kept), because the simulation moves him. The weapons stay in the hands in the GLB; the client hides them when they fall.
- **Shoved** (`shoved.fbx`, Mixamo "Shove Reaction - Standing Reaction To Shove", 91 frames, Arm-Space 75, Without Skin): the recoil is frames 10 to 58 (head back until 22, recovered by 58), so `SHOVED_FRAMES` (10, 64) are cut by `cut_action`, the arms go onto the winded arms (it is in `DESPERATE_CLIPS`) and the hips stay in place, since the simulation slides him 1.5 m back. The recoil itself is mild; the slide sells the push.
- Since the grabbed-hero clip (December 2026) the active Mixamo character is `CHARACTER_BASE` again: upload `deserter_rigged.fbx` before downloading another deserter clip.
- **Tired attack** (`build_tired_slash`, the user's design: raise the weapon with effort, then lunge to reach the prey) starts from `slash.fbx` (Mixamo "Sword And Shield Downward Slash", 46 frames at 30 fps; raise 1-13, chop 13-20, recovery 20-46, with a 0.6 m forward lunge):
  - `SLASH_TIMELINE` remaps it to 70 frames (2.333 s) with the cut at 1.0 s: slow raise to 0.8 s, a short hold, an accelerating chop, a recovery 1.5x slower.
  - Layers on top, all as world rotations about a pivot: the right upper arm raised up to 55 degrees during the raise (`RAISE_WEIGHT`) with the wrist turned back 70% of that so the blade points up and back, a tremble while held high, the left arm raised 20 degrees around the cut (shield up), and the spine leaning back slightly while raising and hunched forward after the cut (`HUNCH_DEGREES`).
  - `shorten_lunge` keeps 40% of the hips' horizontal travel (`LUNGE_SCALE`): the full 0.6 m lunge, started 1.5 m away, pushed the deserter's body into the hero. The back foot slides back a little; from the top camera it does not show.
  - **Reset every bone to identity before each `frame_set`.** Bones without keys in a channel are not reset by the action, and the per-frame edit accumulated: the hand spun 39 degrees per frame.
- **Check for flips:** read the baked GLB and list the biggest rotation change between consecutive keys per bone (a jump near 90-180 degrees in one frame is a flip, not motion; the chop itself reaches about 50 degrees per frame).
- Weapons come from `deserter.blend` by material (`Mat_ShortSword`, `Mat_Shield_Front`), with the transform applied, and are parented to `mixamorig:RightHand` / `LeftHand` **in the rest pose** (`pose_position = "REST"`, set `matrix_world`, back to `POSE`); placing them while posed makes them float away.
- The sword finds its grip by the widest slice (the guard) and the nearer end (the pommel). Blade axis = the hand's local axis that points up in the idle. The grip goes to the center of the vertices weighted over 0.5 to `RightHand` (`hand_center`): the Mixamo hand bone runs past the end of the mesh, so a point along the bone left the sword about 4 cm outside the fist.
- The shield faces the local axis that points forward in the **idle**. Mixamo rolls the left hand differently per clip, so in walk and run the shield tilts; fixing it would need a per-clip offset in the client.
- Always look at `screenshots/deserter/<clip>_<front|side|above>.png` before using the GLB; the attack also renders `attack_<frame>_<view>.png` at `PREVIEW_FRACTIONS`.
- `hand_center` takes the vertices weighted over 0.5 to the hand that lie past the wrist, keeps their mean across the hand and puts the grip at the **middle of their length** along the bone. The hero's gauntlet cuff, weighted to the hand behind the wrist, had pulled the grip back to the wrist. The deserter's grip moved 1 mm. `hand_center(.., grip_along)` / `attach_sword(.., grip_along)` choose where along that length the grip goes (0.5 by default). The hero's hand is a single mitten with no finger bones, so the middle still looked like a sword held at the wrist in game; the hero uses 0.7 (`HERO_SWORD_GRIP_ALONG`).
- `held_weapons.append_weapons(materials, scale)` and `attach_shield(.., scale)` take a scale so the hero (0.46 in game) can carry the same weapons at the right size.

## 4. In the game
- `CreatureKind::Deserter`: body circle `DESERTER_BODY_RADIUS` 0.35 m centered on it, blocks the player.
- The test level places one in the main hall (`hall_deserter`, x -5, z -6, facing the hall entrance).
- It fights as a `Fighter`; its behavior, numbers and client clips are in the `valefrio-combat` skill.
- Client: scale 1.0 (the GLB is 1.70 m, the hero ~1.73 m in game). Clip timing measured from the GLB: `walk` covers 1.42 m/s, the `attack` cut is at 1.0 s of 2.333 s (`DESERTER_ATTACK_CUT_SECONDS`, `DESERTER_ATTACK_CLIP_SECONDS`), `impact` lasts 1.0 s.
