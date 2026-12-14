---
name: valefrio-creatures
description: Valefrio creatures end to end - rigging a user-made Blender model by script (thing_rig, IK hands and feet), writing procedural animations in Blender (lurk_idle, crawl, sideways crawl), keeping hands and feet on the floor, exporting the GLB with baked IK, the Creature / CreatureKind data and body collider in the simulation, and spawning and animating the model in the Bevy client. Use when adding or changing a creature or enemy model, its rig, an animation clip, its scale, its body collider, or how the client shows it. Creature AI and attacks are open decisions - ask first.
---

# Valefrio creatures: rig, animation, export and game

Humanoid enemies rigged by Mixamo (the Desertor Faminto) follow `valefrio-enemy-from-references`, and how they fight is in `valefrio-combat`; the client and `CreatureKind` parts below are shared.

The first creature is the **Lurker** ("the thing"), a 2.3 m tall model by Leonardo that moves on all fours, lurks and scares the player without attacking. Inspired by the unreachable, mysterious observer trope: it appears rarely, in places the hero cannot reach or with a physical way out (a crack, a hole, an impassable gap, the dark), and vanishes by a rule of the world, never in plain sight. The user chose a mix of atmosphere and omen (danger or loot ahead), and agreed with the recommendation that it **never attacks during exploration**, escalating instead (seen far away, then heard, then closer). Its lore is still open. Do not write free creature AI beyond the scripted events the user approves.

## Files
| What | Where |
|---|---|
| Source model (user's art, never edit by script) | `Models/the_thing/the_thing.blend`, textures in `Models/the_thing/textures/` |
| Rigged and animated working file | `Models/the_thing/the_thing_rigged.blend` |
| Rig builder | `tools/build_creature_rig.py` |
| Animations | `tools/build_creature_animations.py` |
| Export | `tools/export_creature.py` -> `assets/models/creatures/the_thing.glb` |
| Floor contact check | `tools/measure_creature_contact.py` |
| Mixamo clips and their transfer | `Models/the_thing/mixamo/*.fbx`, `tools/retarget_creature_animation.py` |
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

## Clips from Mixamo (`retarget_creature_animation.py`)
Hand-written cycles look procedural at speed: the first dash was `crawl` played 7 times faster, and the user rejected it. Fast or organic motion comes from Mixamo instead.
- Download on mixamo.com with the account's `CHARACTER_BASE`, **In Place** ticked, FBX binary, 30 fps, with skin. Chrome may ask where to save: the user confirms it. Keep the FBX in `Models/the_thing/mixamo/` (tracked, never shipped; Mixamo clips must never ship as loose files).
- `thing_rig` and the Mixamo skeleton share the rest pose (the creature was built on the same base man): both face -Y with the left side at +X, which makes the transfer a direct mapping.
- **Rotations** (hips, spine <- Spine1, chest <- Spine2, neck, head, shoulders): each target bone gets the source bone's world rotation change from its rest, applied on top of its own rest. Hips position is the source's, scaled by hip height (0.591).
- **Hands and feet are placed, not rotated:** the creature's torso and arms are longer than a man's, so copying arm rotations or hips-relative positions puts the hands under the chest and folds the arms. Each `ik_hand` / `ik_foot` goes to its shoulder or hip joint plus the source's reach, scaled by the limb-length ratio; its height is the source's height (times 0.591) plus a fixed lift (0.166 m for hands, 0.181 m for feet) because the claws and feet are much longer past the wrist and ankle. The poles follow the source's elbow and knee bend.
- It keys Euler rotations made compatible frame to frame (other clips use Euler too; switching rotation mode would break them), resamples 30 fps to 24, and prints the clip's natural speed from the planted feet. `dash`: 16 frames, 2.676 m/s in the model, 3.75 m/s in the game, close to `LURKER_DASH_SPEED` (3.6), so it plays at 0.96x without sliding.
- After a transfer: run the floor contact check (`dash`: hands +0.003 m, feet 0), render a side view and a 3/4 view, and let the user judge the video.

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
- `Creature { id, kind, position, facing, hidden }`, built with `Creature::new(id, kind, position)`, turned with `facing_toward(point)` and made unseen with `.hidden()`. A hidden creature never blocks the player and the client gives it no model, only sound; `CreatureAppeared` carries `hidden`. `Simulation::spawn_creature` adds one; `creatures()` lists them.
- **Body collider:** `Creature::obstacle()` is a circle of `CreatureKind::body_radius()` pushed `body_forward_offset()` ahead of the creature, because a quadruped's mass is in front of its feet. Lurker: 0.65 m radius, 0.55 m forward. A new kind adds both values to its `match`.
- **No creature exists at the start.** The creature appears only in scripted events (skill `valefrio-dungeon-collision`, "Triggers and scripted events"). Tests that need one call `spawn_creature`.
- **Dash:** `TriggerAction::CreatureDash { creature, route, speed }` spawns the creature at `route[0]` facing `route[1]`, moves it at `speed` through the waypoints (one `CreatureMoved` per tick, carrying the speed) and removes it at the last one (`CreatureVanished`). It ignores walls and the player: a route must be laid out by hand on the floor, starting and ending inside a `WallCrack` so it appears and vanishes with a physical reason. `LURKER_DASH_SPEED` (3.6 m/s) is above `PLAYER_RUN_SPEED` (3.2), so the player can never catch it: the "unreachable" promise is a rule, checked at compile time in `tests/scripted_events.rs`.
- The first scripted event, the **crossing**: a few steps before the player leaves the corridor into the middle room, the Lurker bursts out of the crack on the room's east wall and runs right to left across the corridor's mouth, about 6 m ahead (a glimpse, by the user's choice), into the corridor and vanishes into the crack beside the hall entrance before he gets there.
- The second, the **prowl**: when the hall chest's lid starts to lift (`TriggerCondition::ContainerOpening`), a hidden Lurker leaves the hall crack where the crossing vanished and creeps at `LURKER_PROWL_SPEED` (1.4 m/s) around the player, always more than 3 m away (south, west in front of him past the chest, north), then walks off into the dark: more than half a circle in about 20 s while he loots. Unseen on purpose: the escalation the user agreed (seen, then heard, then closer). Tests in `tests/prowl.rs`.
- A new rule about creatures (movement, AI, damage) follows the `add-mechanic` skill: command or tick logic, event, test.

## In the client (`creatures.rs`)
- One model per `Creature` (at start and on `CreatureAppeared`; despawned on `CreatureVanished`), at its position and `facing_rotation`, scaled by `LURKER_SCALE` (1.4: the 2.3 m model at full size read as the hero's height because it crouches; the user chose 1.4).
- Clips are found by name in `Gltf::named_animations` and put in one `AnimationGraph::from_clips` (`lurk_idle`, `crawl`, `dash`), played on the `AnimationPlayer` found under the spawned scene (`WorldInstanceReady` observer). Standing: `lurk_idle`. Moving slower than `LURKER_DASH_THRESHOLD` (1.5 m/s): `crawl` at `speed / LURKER_CRAWL_CLIP_SPEED` (0.504 m/s). Faster: `dash` at `speed / LURKER_DASH_CLIP_SPEED` (2.676 x 1.4 m/s). The playback rate always matches the clip's stride to the simulation's speed.
- **Creature sounds** (`creature_sounds.rs`, details in `valefrio-audio`): a visible creature's steps are animation events on the frames its hands and feet land (`add_lurker_step_events`, called from `build_lurker_animations`; `crawl` 0, 10, 20, 30; `dash` 1, 8, 13, measured with `tools/measure_creature_timing.py`, frame 1 in Blender being time 0). A hidden creature has no clip, so every `PAD_GAPS` (0.25 m, then 0.6 m) of movement plays a crawl step. Those steps are heard only for `UNSEEN_STEPS_AUDIBLE_SECONDS` (12 s, the user asked for the prowl's 20 s of steps to be 40% shorter) and fade linearly to silence over the last `UNSEEN_STEPS_FADE_SECONDS` (6 s); the creature itself still walks its whole route in the simulation. All are spatial: the listener follows the hero's position without his rotation (right ear = screen right under the fixed camera), and `HEARING_SCALE` (0.25) shrinks distances against rodio's inverse-square fade: full volume within 4 m, about a fifth at 9 m. After changing a clip, measure its contact frames again.
- `CreatureMoved` arrives at 60 Hz; the model eases towards each target (`FOLLOW_SHARPNESS`) instead of snapping, so it stays smooth at any frame rate.

## Line of sight (user's decision, December 2026)
The game leans to suspense: enemies are heard before they are seen. **Simulation:** `update_sight` runs at the end of every tick. The hero sees a creature when it is not `hidden` and either is on a scripted `CreatureDash` (always shown: the user wants scripted scenes to land) or stands within `PLAYER_SIGHT_RANGE` (6 m, the torch's reach) with a clear segment from the hero to its center or to either side of its body (`body_radius`, so a creature half around a corner counts). `has_line_of_sight` checks the segment against the layout's walls and the pillars (`Obstacle::blocks_segment`), not against containers or other bodies. Changes publish `CreatureSighted` / `CreatureLostFromSight`; a creature removed from the simulation (vanished, dead) gets no event. Enemies use the same check to notice the hero (the deserter's `Idle` -> `Approach`); a chase already under way does not stop when the view is lost, since there is no pathfinding to follow around corners. **Client** (`creature_sight.rs`): every creature model spawns with `SightFade::out_of_sight()` and `Visibility::Hidden`; each frame it follows `creature_in_sight` (state, not events, so a model spawned in the same frame as the sighting is never missed) and fades in 0.3 s. On `WorldInstanceReady` it clones the model's materials (`own_fade_materials`), because GLB materials are shared between instances; during the fade they are `AlphaMode::Blend`, then back to their own mode. A dead body keeps its last state. Sounds ignore sight. A creature that needs its own light to be seen in the dark (the crossing Lurker) gets a child `PointLight` with `SightGlow`, which fades with it. Tests in `tests/sight.rs`.

## Checklist for a new creature or clip
1. Model comes from the user. Copy their `.blend` into `Models/<name>/` and work on the copy, never on their original path.
2. Rig by script, check weights. Animate, render, check floor contact, show the user a video.
3. Export, add the clip to `EXPORTED_ACTIONS`, add the `CreatureKind` and its collider values, test in `tests/creatures.rs` and `tests/collision.rs`.
4. Client: model, scale, animation; the model gets `SightFade` and the `own_fade_materials` observer like the others (`spawn_creature_model`). Capture mode, look at the PNGs.
5. Update `AGENTS.md` and this skill.
