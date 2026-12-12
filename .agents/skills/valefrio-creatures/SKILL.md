---
name: valefrio-creatures
description: Valefrio creatures end to end - rigging a user-made Blender model by script (thing_rig, IK hands and feet), writing procedural animations in Blender (lurk_idle, crawl, sideways crawl), keeping hands and feet on the floor, exporting the GLB with baked IK, the Creature / CreatureKind data and body collider in the simulation, and spawning and animating the model in the Bevy client. Use when adding or changing a creature or enemy model, its rig, an animation clip, its scale, its body collider, or how the client shows it. Creature AI and attacks are open decisions - ask first.
---

# Valefrio creatures: rig, animation, export and game

The first creature is the **Lurker** ("the thing"), a 2.3 m tall model by Leonardo that moves on all fours, lurks and scares the player without attacking (yet). Its behaviour (circling the player, keeping distance, attacking) is **not decided**: do not write creature AI without the user choosing it.

## Files
| What | Where |
|---|---|
| Source model (user's art, never edit by script) | `Models/the_thing/the_thing.blend`, textures in `Models/the_thing/textures/` |
| Rigged and animated working file | `Models/the_thing/the_thing_rigged.blend` |
| Rig builder | `tools/build_creature_rig.py` |
| Animations | `tools/build_creature_animations.py` |
| Export | `tools/export_creature.py` -> `assets/models/creatures/the_thing.glb` |
| Floor contact check | `tools/measure_creature_contact.py` |
| Simulation data | `crates/valefrio_sim/src/creature.rs`, `Simulation::creatures()`, `spawn_creature` |
| Client | `crates/valefrio_client/src/creatures.rs` (`CreaturesPlugin`) |
| Tests | `crates/valefrio_sim/tests/creatures.rs`, lurker cases in `tests/collision.rs` |

The commands to run each script are in `AGENTS.md` (section 5, "Criatura"). Blender is `C:\Program Files\Blender Foundation\Blender 5.2\blender.exe`.

## Pipeline, step by step
1. **Rig** (`build_creature_rig.py`, run on the source `.blend`): applies the Mirror modifier (switch to OBJECT mode first: the source was saved in Edit mode and `modifier_apply` fails there), lowers the mesh so its lowest vertex is at z = 0, renames it `thing_body`, builds `thing_rig` (41 bones) and binds with automatic weights. Check that 0 vertices are left without weights.
   **It rebuilds `the_thing_rigged.blend` from scratch.** Never run it again once someone has painted weights by hand in that file: ask first.
2. **Animations** (`build_creature_animations.py`, run on the rigged file): writes Actions into the same file without touching the rig. The second argument renders frames to a folder; turn them into a video with ffmpeg (`$LOCALAPPDATA/Microsoft/WinGet/Packages/Gyan.FFmpeg_*/ffmpeg-*/bin`, not on PATH) and **look at it** before showing the user.
3. **Floor contact** (`measure_creature_contact.py`, optional clip names after `--`): prints the lowest hand, foot and body point over every frame. Hands and feet must stay between 0 and about +0.01 m: below zero they sink into the floor, above it the creature looks like it floats instead of leaning on its hands (the user noticed 2 cm).
4. **Export** (`export_creature.py`): flat shading, matte materials, each name in `EXPORTED_ACTIONS` pushed to an NLA track, GLB with deform bones only and forced sampling. **Add every new clip to `EXPORTED_ACTIONS`**, or it never reaches the game.
5. Rebuild, run capture mode and look at the creature in the room.

## The rig (`thing_rig`)
- Deform chain: `root`, `hips`, `spine`, `chest`, `neck`, `head`; per side `shoulder`, `upper_arm`, `forearm`, `hand`, four claws (`claw_inner/middle/ring/outer`, each with a `_tip`), `thigh`, `shin`, `foot`, `toe`. Sides use the `.L` / `.R` suffix.
- Controls (not deformed, not exported): `ik_hand`, `pole_elbow`, `ik_foot`, `pole_knee` per side. IK with chain length 2 and pole angle -90 degrees on `forearm` and `shin`.
- **`ik_hand` / `ik_foot` share the hand and foot bone geometry, and the hand and foot copy their rotation (COPY_ROTATION).** Without it the foot rotates with the shin and the creature stands on its heels. Animate hand and foot orientation through the controls, never the deform bones.
- The creature faces **-Y in Blender**, which becomes **+Z in glTF**. The client turns it with `facing_rotation(facing) = Quat::from_rotation_y(atan2(facing.x, facing.z))` (`arena.rs`).

## Writing animations
- 24 frames per second, every clip loops (first and last pose equal). Lengths so far: `lurk_idle` 96 frames, `crawl`, `crawl_left`, `crawl_right` 40 frames.
- `PoseWriter.place(bone, world_point, pitch_degrees)` puts an IK control at a world point with the rest rotation times a pitch about X. Pose everything through this helper and the shared crouch constants (`CROUCH_*`, `REST_ANKLE`) so every clip starts from the same crouch.
- **Locomotion clips are "in place":** the root never travels. The game moves the creature; the clip's stride only sets the matching speed. Model stride x game scale = metres per cycle. `crawl`: 0.6 m x 1.4 = 0.84 m per 40 frames, about 0.5 m/s. Sideways: 0.4 m, about 0.34 m/s. When AI moves the creature, use these speeds or the feet will slide.
- `quadruped_step(writer, frame, direction, phases, stride)` drives the four limbs; `lead_phases(lead)` chooses which limb leads. `CRAWL_DUTY` (0.75) is the share of the cycle a limb stays planted.
- A limb in its swing must lift (`CRAWL_HAND_LIFT`, `CRAWL_FOOT_LIFT`), and a planted hand sits `CRAWL_HAND_DROP` lower so the claws touch the floor. Claw curls point **up** (negative pitch): a downward twitch pushes the claws into the floor and forces the hand up.
- Hand pitch -85 degrees puts the claws forward; +95 looked like it worked but folds the claws back under the body.
- Sideways clips keep the creature facing its target while it walks sideways. Check the gap between limbs so they never cross (feet at least about 0.2 m apart, measured over the cycle).
- Ask the user to approve each clip from a video before exporting. They judge it by eye ("serve assim").

## In the simulation
- `Creature { id, kind, position, facing }`, built with `Creature::new(id, kind, position)` and turned with `facing_toward(point)`. `Simulation::spawn_creature` adds one; `creatures()` lists them.
- **Body collider:** `Creature::obstacle()` is a circle of `CreatureKind::body_radius()` pushed `body_forward_offset()` ahead of the creature, because a quadruped's mass is in front of its feet. Lurker: 0.65 m radius, 0.55 m forward. A new kind adds both values to its `match`.
- The default Lurker stands in the main hall at (-3.2, 1.6), facing the hall's centre, inside the camera's view.
- A new rule about creatures (movement, AI, damage) follows the `add-mechanic` skill: command or tick logic, event, test.

## In the client (`creatures.rs`)
- One model per `Creature`, at its position and `facing_rotation`, scaled by `LURKER_SCALE` (1.4: the 2.3 m model at full size read as the hero's height because it crouches; the user chose 1.4).
- The clip is found by name in `Gltf::named_animations`, put in an `AnimationGraph::from_clip`, and played in a loop on the `AnimationPlayer` found under the spawned scene (`WorldInstanceReady` observer).
- A second clip (crawl while moving) means an `AnimationTransitions` switch driven by simulation events, as `hero.rs` does with `idle` / `run`.

## Checklist for a new creature or clip
1. Model comes from the user. Copy their `.blend` into `Models/<name>/` and work on the copy, never on their original path.
2. Rig by script, check weights. Animate, render, check floor contact, show the user a video.
3. Export, add the clip to `EXPORTED_ACTIONS`, add the `CreatureKind` and its collider values, test in `tests/creatures.rs` and `tests/collision.rs`.
4. Client: model, scale, animation. Capture mode, look at the PNGs.
5. Update `AGENTS.md` and this skill.
