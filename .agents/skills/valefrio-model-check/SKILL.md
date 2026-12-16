---
name: valefrio-model-check
description: Checking a rigged, animated GLB of the Valefrio game for broken skinning before it goes in the game - tools/check_rigged_model.py (unweighted vertices, ankles placed too high by the Mixamo auto-rigger, vertices under the ground, edges stretched into gaps, fingers curled into hooks, loop jumps, elbows in the torso) and its previews (full body, hand close-ups, the lowest point against a floor). Use after building or changing any skinned model (villagers, the hero, the deserter, creatures), after a new Mixamo rig or clip, or when someone says a model looks distorted, a hand looks odd, feet sink or cloth tears.
---

# Valefrio model check

A Blender script that reviews the GLB **exactly as the game loads it** and prints one verdict per check, then optional previews to look at. It was born from the December 2026 review of Aldous and Maelis, where the full-body build previews hid two real defects: the apothecary's hands folded into hooks, and the nurse's shoes sank 15 cm into the ground with the dress hem stretched into a box. Both are now caught by numbers.

Building and fixing clips stays in `valefrio-hero-animation`, `valefrio-enemy-from-references`, `valefrio-creatures` and `valefrio-refuge`; this skill only says what is wrong and where.

## 1. Run it
From the repository root (Git Bash form; in PowerShell use `& "C:\Program Files\...\blender.exe"` and `"$PWD\..."`):

```
"/c/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python tools/check_rigged_model.py -- assets/models/refuge/nurse.glb
"/c/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python tools/check_rigged_model.py -- assets/models/hero.glb --clips idle,walk --previews "$PWD/screenshots/check/hero"
```

- `--clips a,b` limits the clips (the hero has 27; all of them take about 12 s without previews).
- `--previews DIR` renders, per clip: front, side and back of the whole body at the first and middle frames; each hand from the front and from outside at the frame of the strongest finger curl; and the lowest point of the clip against a floor plane, front and side.
- Output lines: `CHECK PASS|WARN|FAIL <topic>: ...`, detail lines `CHECK        ...`, `CHECK INFO ...`, and `MODEL SUMMARY <file>: N fail, M warn`. The exit code is 1 when anything fails.
- **Always look at the previews** of whatever warns or fails before calling it a defect or calling it fine; the numbers point, the pictures decide (same rule as the capture mode in AGENTS.md).

## 2. What each check measures
All measurements compare the posed, skinned mesh (`evaluated_get` of every mesh with an Armature modifier) against the **rest pose** of the same GLB, on up to 24 sampled frames per clip.

| Check | How | Verdict |
| --- | --- | --- |
| `weights` | vertices whose weights sum under 0.01 | FAIL if any |
| `ankles` | rest height of each `*Foot` bone above the lowest vertex bound mainly to that foot or toe | WARN over 9% of the model height |
| `ground <clip>` | lowest posed vertex of the clip, skinned meshes and meshes held by a bone (sword, shield, hammer), with its frame and bones | FAIL below −1.2% of the height |
| `stretch <clip>` | edges longer than 3× their rest length **and** grown by over 1% of the height (tiny seam edges alone don't count) | WARN, with the 4 worst edges, mesh, position and bones |
| `fingers <clip>` | angle between the hand bone and the last deforming bone of each finger (thumb skipped), minus that angle at rest | WARN over 60° |
| `loop <clip>` | largest bone rotation difference between the first and last frames, against one frame of motion at the end of the clip | INFO; says it would jump when the gap is over 5° and over twice one frame of motion; matters only for clips the game loops |
| `arms` | `measure_arm_spread.check_arm_spread` on every clip (elbows inside the torso) | FAIL as in the builds |
| `squash <clip>` | edge samples shrinking under 30% | INFO only |

Thresholds are constants at the top of `tools/check_rigged_model.py`.

## 3. Reading the results (calibration, December 2026)
| Model | Result | Meaning |
| --- | --- | --- |
| `plague_apothecary.glb` before the fix | fingers WARN 76° / 73° | hands folded into hooks into the coat |
| `plague_apothecary.glb` now | 0 fail, 0 warn | fingers 13–14° |
| `nurse.glb` with the first Mixamo rig | ankles WARN 12.2%, ground FAIL −0.154 m, stretch 9.36x between the two toe bones | ankle markers too high, shoes under the floor, hem box |
| `nurse.glb` now (stance narrowed) | ankles 6.1%, ground +0.009 m; stretch WARN 4.38x (6.99x before the narrowing) | the leftover stretch is the inner hem between the legs, hidden by the dress (checked in the feet previews) |
| `blacksmith.glb` | stretch WARN 4.2x in `hammer`, armpit while swinging | accepted, not visible at game distance |
| `scribe_corvus.glb` | stretch WARN 18x (seated robe and armpit), fingers WARN 110° | seated clip and a hand holding the pen; accepted |
| `deserter.glb` | ground PASS in `death` (+5 mm, shield included) after `rest_on_the_ground`; before it the helmet was 8.5 cm under the floor; arms FAIL in `run` | `run` is not played by the client (only `walk` and the combat clips are) |
| `hero.glb` | ground FAIL in `grabbed`, `shove` and `sword_death` with the `GreatSword` in the right hand (up to 1.2 m, about 55 cm in the game, under the floor: those clips bring the arms to the sword-and-shield guard); the game now plays `great_sword_grabbed` and `great_sword_shove` (PASS) with the great sword, and in `sword_death` the client hides the held great sword and drops it beside the body (`fallen_sword.rs`) before the hand reaches the floor, so those FAILs are the short-sword clips measured with the great sword they never hold; also `sword_heavy_attack` (toe); stretch WARN on the `Legs` crotch edges; fingers WARN in many clips | the hero is modelled at 1/0.46 scale (3.96 m), so the ground misses are about 3–7 cm in the game; the crotch edges are inside the trousers; the gloves have real fingers and close into fists, which is fine; every looping locomotion clip closes within one frame of motion (the loop jumps flagged are in one-shot clips: `grabbed`, `shove`, `sword_death`, `sword_block_impact`) |
| `the_thing.glb`, `infirmary_patient.glb` | 0 fail, 0 warn | |

Rules of thumb:
- **Fingers:** a high curl is a defect only when the hand is a single paddle (the `character_base` body used by all villagers: Mixamo binds the paddle's front half to the index bones, so a fist becomes a hook). A hand with real fingers closing into a fist, or one holding something (pen, hilt), is fine. Fix paddles with `hand_relax` in `tools/build_villager_idle_glb.py` (`valefrio-refuge`).
- **Ankles over ~9%:** the auto-rigger placed the ankle markers too high, usually because a dress or coat hides the legs. Redo the rig on Mixamo with the knee and ankle markers on the real legs; no script fix brings the foot pivot back.
- **Ground FAIL in a standing clip** means a broken rig or a bad stance; in a falling or lying clip it is a hand, head or toe going through the floor, fixed in the clip (for example by lifting the hips in the death clip) or accepted if it can't be seen.
- **Stretch between `Left*` and `Right*` bones** is cloth or a seam bridging the legs: a skirt hem pinned to the toes (fix the rig or the stance; `stance_x_scale` narrows the feet), or an inner crotch edge (look at the previews; usually hidden).
- **Stretch between a spine bone and an arm bone** is the armpit; normal in big swings and seated poses up to a few times.

## 4. Pitfalls
- **Held meshes and the glTF importer:** a mesh that is a child of a joint in the glTF (weapons, the blacksmith's hammer) is imported parented to the bone, and Blender places a bone child at the bone's **tail**. The importer subtracts the bone length from the object's position to compensate, but on an armature scaled 0.01 (Mixamo FBX exports: hero, blacksmith) it subtracts the length times that scale, so the object lands tens of metres away in Blender (Bevy is right). The script places held meshes itself: armature world × pose bone × the bone length times the armature scale along the bone × the object's basis, which reproduces the glTF parenting on both scaled and unscaled rigs. Renders of such a GLB in Blender show the weapon in the wrong place for the same reason; judge it in the game.
- The glTF importer adds an `Icosphere` mesh for the bone display shape; it has no Armature modifier and is ignored. Don't mistake it for a stray object in the GLB.
- Workbench previews show double-sided single-shell cloth with lighter, see-through-looking patches. The source `.blend` renders the same way; it is not a GLB defect (the materials are `OPAQUE`).
- Measure the GLB, not the `.blend`: the export (IK baking, NLA push, weight transfer) is where several of these defects appear.
- On Windows, a re-downloaded Mixamo file may come in with different letter case (`idle.fbx` vs `Idle.fbx`); git keeps the tracked name and the build finds it either way.
- Don't trust the build's own previews for hands and feet: they are full-body shots from 3 m. Use `--previews` here, which frames the hands and the lowest point up close.
