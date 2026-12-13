---
name: valefrio-hero-animation
description: Valefrio hero animation pipeline - Mixamo clips for the hero (CHARACTER_BASE, Arm-Space, In Place, Without Skin), tools/build_hero.py (body, StarterArmor, weapons on the hands, clips pushed as NLA tracks into hero.glb), clip corrections by script (tools/shield_recoil.py, the helpers of tools/deserter_animation.py), derived upper-body clips, previews and how to measure elbows and facing, and the client side in hero.rs (HeroPose, HeroStance, HeroClip, the animation graph with body masks, layered walk with the shield up, recoil restart). Use when adding or fixing a hero clip, when an arm or a weapon goes through the body, when the hero slides, faces the wrong way or a pose blends badly.
---

# Valefrio hero animation

Gameplay rules (guard, block, damage) live in `valefrio-combat`; sounds tied to frames in `valefrio-audio`. This skill is the art path from Mixamo to what plays on screen.

## 1. Sources and clips
- Body `assets/characters/Character_Base.fbx`, armor `assets/equippments/StarterArmor/*.fbx`, great sword `assets/weapons/GreatSword.fbx`, short sword and shield from `Models/deserter/deserter.blend` (via `tools/held_weapons.py`, scaled by `1 / HERO_MODEL_SCALE`). All share the 28-bone Mixamo skeleton.
- `tools/build_hero.py` lists the clips:
  - `CLIPS` (great sword and unarmed) in `assets/characters/animations/`;
  - `SWORD_AND_SHIELD_CLIPS` in `assets/characters/animations/sword_and_shield/` (`sword_idle`, `sword_walk`, `sword_run`, `sword_attack`, `sword_block`, `sword_block_impact`);
  - derived clips made by script inside the build (`sword_block_upper`, `sword_block_impact_upper`);
  - `grabbed`, the hero held and bitten by the desperate deserter: frames `GRABBED_FRAMES` 218-266 of `assets/characters/animations/Being Strangled.fbx` (Mixamo "Being Strangled", 529 frames: idle until 217, hands to the throat at 221, struggling on his feet until about 385, then on his knees and down). `cut_action` copies the range into a new action from frame 1, `keep_hips_in_place` stops the hips drifting back, and `move_from_the_guard_arms(..., sword_idle)` replaces the hands-at-the-throat arms (elbows deep in the chest, shield over the face, where the deserter's head goes) with the clip's arm motion on top of the sword idle arms: he pushes forward with both arms, then flails. `SWORD_AND_SHIELD_PREVIEWS` renders it with sword and shield.
  - `shove`, the hero shoving the deserter off at the end of the bite. Mixamo has no two-handed shove clip ("Push" is pushing heavy objects, the sword and shield pack has no shield bash), so it is built from poses by `build_pose_sequence(armature, name, [(frame, pose), ...])` in `deserter_animation.py`, which blends whole poses (`pose_of(armature, action, frame)`) with smoothstep: the last frame of `grabbed` at 1, the Mixamo "Male Action Pose - Pushing With Both Hands" (`Pushing With Both Hands.fbx`, one frame, Arm-Space 60) at `SHOVE_THRUST_FRAME` 6, held to 11, and the middle of `sword_idle` at 26; then `keep_hips_in_place`. The same recipe makes any short reaction out of a single Mixamo pose. Check it from the side: the front preview makes the forward arms look spread.
- Build, from the repo root, then **look at the previews** in `screenshots/hero` (front, side and above per clip; `PREVIEW_FRACTIONS` picks extra frames for a clip):
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_hero.py -- assets/models/hero.glb "$PWD\screenshots\hero"`
  The preview folder must be an absolute path (Blender resolves relative paths against its own folder).

## 2. Downloading from Mixamo
- The user logs in; never type the password. Chrome saves to `Documents\Modeling\Characters`; move the file into the clip folder and delete the duplicate.
- The account has one active character. Hero clips need `CHARACTER_BASE` active; the deserter needs `deserter_rigged.fbx` uploaded again (see `valefrio-enemy-from-references`). Check which one is shown before downloading.
- **Every body downloads its own copy.** A clip is baked for the active character (arm space, limb lengths, rest pose): the deserter's sword clips on the hero put his elbows inside his body.
- Settings: FBX Binary, 30 fps, **Without Skin** (the build only reads the action), locomotion **In Place**. Character Arm-Space 60 for the sword-and-shield set (the default 50 keeps the elbows against the torso). Arm-Space is typed into its textbox; Mixamo selects ignore `form_input` (click, ArrowDown, Enter).
- Chrome may block repeated downloads from the site; the user has to allow it.

## 3. Fixing a clip by script
The user prefers the motion capture with corrections on top over a clip built from scratch. Fix in the build, never by hand in the GLB.
- Helpers in `tools/deserter_animation.py`: `cut_action` (copy a frame range of a long clip into its own action), `keep_hips_in_place`, `move_from_the_guard_arms`, `world_matrix`, `set_world_matrix`, `rotate_about` (world-axis rotation of a bone around its head), `key_bone`, `middle_frame`, `curve` (piecewise weight over seconds), `smoothstep`.
- Per-frame pattern: reset every `matrix_basis` to identity, `scene.frame_set(frame)`, override the bones you own, `view_layer.update()`, add the layer, `key_bone`. Key every frame of the range; do not rely on interpolation between sparse keys.
- `tools/shield_recoil.py`:
  - `steady_shield_arm`: the Mixamo "Sword And Shield Impact" folded the left elbow into the chest and did not start or end in the block pose. The four left-arm bones take the `sword_block` pose, then a push (upper arm 18 degrees back around the chest's vertical axis, forearm folds 10, the hand turns 80% back so the shield keeps facing the blow) weighted by `RECOIL_WEIGHT`.
  - `upper_body_over_walking_hips`: Mixamo's block stance turns the hips about 27 degrees to the side and the spine back; over the walk's hips the shield pointed sideways. The copy puts the walk's hips under the clip, keeps the spine's world rotation and turns the spine until the shield hand is straight ahead of the hips (`shield_ahead_turn`; model forward is -Y in the imported GLB). Make the same kind of derived clip for any upper-body pose layered over walking legs.
- Order in the build: load every action, fix and derive clips, **then** attach the held weapons, then render previews and push the NLA tracks.

## 4. Checking before the client
- Previews first. When a limb looks wrong, measure instead of guessing.
- **Elbows inside the torso** (the most common Mixamo fault on our thin bodies: low Arm-Space, a clip baked for another body, or a clip that starts and ends with the arms tucked). `tools/measure_arm_spread.py` measures it on any Mixamo-rigged GLB, and `check_arm_spread(armature, actions)` runs the same check inside `build_hero.py` and `build_deserter.py` before export:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/measure_arm_spread.py -- assets/models/creatures/deserter.glb [clip ...]`
  - It builds a torso frame from the shoulder line (across), `Spine` to `Neck` (up) and their cross product (forward), and places each elbow (`ForeArm` head) as **spread** = distance across from the shoulders' middle over half the shoulder width, and **depth** = distance forward or back over the same half width. Do not measure in `Spine2` bone space: its axes are rotated and mix side and depth.
  - An elbow is **inside the torso** when spread < 0.9 and |depth| < 0.6. `FAIL` when that happens on a clip's first or last frame (that is where blends happen), or when spread < 0.5 inside the torso on any frame. An elbow far in front of the chest (two-handed great sword, a chop) is fine and passes.
  - Healthy values: hero `sword_idle` 2.0, deserter `idle` 1.8, hero great sword `idle` 1.05. The hero's `sword_block_impact` sword elbow sits at 0.98, right on the shoulder line, which is why the limit is 0.9 and not 1.0.
  - Fix a failing clip with a correction on top of the motion capture, never by replacing it: `steady_shield_arm` (hero shield recoil) or `move_from_the_guard_arms` (deserter, see `valefrio-enemy-from-references`), then build again until `ARMS SUMMARY ... 0 fail`.
- For other limb questions, import the GLB in Blender, set each action, and print bone positions in that same torso frame.
- Facing: compare the shield hand with the hips in world space (forward -Y). The layered walk gives a side offset of 0.02 against 0.57 before the fix.
- To see a layered pose without the game, compose it in Blender: walk `matrix_basis` for bones outside the `mixamorig:Spine` subtree, the upper clip for the rest, and render front and above (ortho 4.4, camera at z 2.1).
- Then run the capture (`VALEFRIO_CAPTURE_DIR`) and look at `guard_walk.png`, `guard_walk_2.png`, `shield_block.png`. A 72-byte black PNG means the game window was hidden while capturing; run it again with the window visible.
- If a clip changed length or footfalls, run `tools/measure_hero_timing.py` and update the frames in `hero_sounds.rs`.

## 5. Client (`crates/valefrio_client/src/hero.rs`)
- `HeroStance` comes from the equipped weapon and shield; `HeroPose` from the simulation's state (idle, walk, run, attack, guard, block impact, grabbed, shove, hit, death); `HeroClip::for_pose` maps the pair to a clip name. `loops()` is false for attack, block impact, grabbed, shove, hit and death.
- **Recoils** (`Recoil { pose, seconds_left }` on `HeroModel`, started by `start_recoil`): `BlockImpact` on `PlayerBlocked`, `Hit` on `PlayerDamaged` with health left (not in the tick of a grab, bite or death). Standing, the recoil clip plays whole; walking, the legs keep walking and the recoil plays on the upper body (`recoiling_upper_body`, or `hit_upper_body`, the `sword_hit` copy masked to the upper body). Attack, grab, shove and death win over a recoil. The hit is only visual: the simulation does not stop the hero.
- **Death** comes from `PlayerDied` and holds until `PlayerRespawned`: `arena.rs` ignores every other pose while `wanted` is `Death`, since a `PlayerStopped` can arrive in the same tick. `sword_death` is not looping, so the last frame (on the ground) stays. Its hips travel back with the fall, on purpose.
- `Grabbed` comes from `PlayerGrabbed` and ends at `PlayerReleased` (or death). It plays `grabbed` once at `grabbed_speed` (clip length over `DESERTER_GRAB_TICKS`), whatever the stance, and wins over guard and recoil like the attack. `PlayerGrabbed` carries the hero's new facing (toward the deserter), which `arena.rs` applies. `Shove` comes from `PlayerShoved` and ends at `PlayerShoveFinished`; it plays `shove` at `shove_speed` (clip length over `PLAYER_SHOVE_TICKS`).
- Mesh visibility per equipped item: `item_for_mesh_name`.
- The animation graph has the full clips plus `BodyLayers`: `walking_legs` (`sword_walk`, upper body masked out) and two upper-body nodes (`sword_block_upper`, `sword_block_impact_upper`, lower body masked out). `assign_body_mask_groups` puts `mixamorig:Spine` and its children in group 0 and the rest in group 1, once the rig is spawned.
- `plan_pose`: attack first; then, when guarding or recoiling and moving, the layered walk (legs at `PLAYER_GUARD_WALK_SPEED / PLAYER_WALK_SPEED`); otherwise the full recoil, guard or movement clip.
- Bevy 0.20 facts used here: a mask bit set means the node does **not** animate that group; blending is a weight-normalized average per bone, so a bone with one contributor takes it in full; `AnimationTransitions::play` only fades the previous main animation, so the upper layer's weight is faded by hand (`fade_upper_body_layers`, 0.18 s); `player.start` restarts an animation, `play` does not.
- A new block restarts the recoil through `restart_recoil` (the full clip when standing, only the upper layer while walking).
