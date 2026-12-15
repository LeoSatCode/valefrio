---
name: add-mechanic
description: Add or change a Valefrio gameplay mechanic end to end (movement, attacks, dodges, damage, enemies, AI, status effects such as diseases, death) through the simulation crate, its commands and events, an integration test, and the Bevy client that shows it. Use for anything that changes what happens in the game rather than only how it looks.
---

# Adding a mechanic to Valefrio

Every mechanic follows the same road, so the game stays ready for co-op: **command in, simulation decides, event out, client shows.**

## Before writing code
1. Check the design doc (link in `AGENTS.md`) and the four pillars. A mechanic that weakens one of them does not go in, however fun it is alone:
   - cadenced combat (no skill spam);
   - punishing but fair (punish with resources, never with waiting);
   - progression (behaviour-changing modifiers, not raw +X%);
   - asymmetry (each class plays differently).
2. If the mechanic depends on an **open decision** listed in `AGENTS.md` (stamina vs cooldowns, death penalty, diseases, traps, telegraphs, map), stop and ask the user. Never pick one silently. Stamina for **running** is decided (December 2026): `Stamina` in `crates/valefrio_sim/src/stamina.rs`, 4 s of running, recovery 1 s after the last running tick, refilled in 5 s, and an exhausted player runs again only at 40% (tests in `tests/stamina.rs`, the bar in the client's `stamina_bar.rs`). Whether attacks also spend it is still the open combat-resource decision; if the user chooses stamina, reuse this one. **Vision** is decided too (December 2026): line of sight in the simulation (`PLAYER_SIGHT_RANGE`, `has_line_of_sight`, `tests/sight.rs`; skill `valefrio-creatures`, "Line of sight"). A new enemy must notice the hero through the same check.
3. Ruled out for good: item durability or breakage, losing levels on death.

## The road
1. **Command** (`crates/valefrio_sim/src/command.rs`): what the player *wants*, never the result. `Attack`, not `DealDamage`; `Interact`, not "pick up item 7". **Choosing a target is a rule:** if the client has to compare distances, ranges or capacities to decide which command to send, that decision belongs in the simulation instead. Expose it read-only (like `Simulation::interaction_target()`) when the HUD needs to show it, so the prompt and the action can never disagree.
2. **Simulation** (`crates/valefrio_sim/src/`): the rule itself, inside `Simulation::tick`, in its own module when it grows. All timings are counted in ticks or derived from `TICK_SECONDS`, never from wall time. No Bevy types here.
3. **Event** (`crates/valefrio_sim/src/event.rs`): what *happened*, with everything the client needs to show it (positions, amounts, who, and with what: `PlayerAttacked` carries the `weapon` so the client picks that weapon's sound). Add the field to the event rather than having the client look it up later, when the state may already have changed. Serde-derived, like every command and event.
4. **Test** (`crates/valefrio_sim/tests/<mechanic>.rs`): drive `Simulation::tick` with commands and assert on state and events. One test per rule, named as a sentence. Tests that need the hero in the main hall start from `common::in_main_hall()` (`tests/common/mod.rs`), because the player now starts in a small far room.
   **World data is simulation data too.** What the floor is made of (`SurfaceKind`, `Simulation::surface_at`), where containers and items lie, the rooms, corridors and walls (`DungeonLayout`), what blocks movement (`Obstacle`) and scripted events (`Trigger`, `WallCrack`; skill `valefrio-dungeon-collision`): it lives in the simulation, the client draws it from read-only queries (`surface_patches()`) and asks it when it needs it (footsteps). Never hard-code a world fact in the client, or the dungeon generator and co-op will have two sources of truth.
5. **Input** (`crates/valefrio_client/src/player_input.rs`): keyboard and gamepad both map to the command, in `SimulationSet::GatherCommands`.
6. **Presentation** (`crates/valefrio_client/src/`): a system that reads `SimulationOutput` and plays the animation, sound, hit-stop or camera shake. It never changes game state. Every sound goes through `AudioMixer::mixed_sound` with its `SoundCategory`, never a bare `AudioPlayer`, or the volume sliders will not reach it (skill `valefrio-audio`). A sound or effect that belongs to a body movement (a foot landing, a blade cutting) is fired by an animation event on the hero's clip, not by the simulation event, so it stays in sync with the animation; the simulation event only says *which* sound.
   **Restart (`session.rs`):** The `VIAGEM` window (`F5`, or `Viagem` on the pause menu) replaces the simulation (beginning, checkpoint or the refuge) and despawns every entity tagged `SessionEntity`. Anything the client spawns that belongs to the run (a model, a ground item, a sound tied to a creature) gets `SessionEntity`; a system that spawns it at `Startup` also runs in `Update` with `.in_set(SessionSet::Respawn).run_if(session_started)`; client state kept in a resource or `Local` (gauges, open windows, "already played" flags) is reset the same way or by reading `SessionStarted`. The capture script ends with a restart and `restarted.png`, which must match `start.png`.

## After the feature works: keep the skills current
When a feature is done and approved, before committing, ask: would the next agent need to rediscover something here? If so, write it down:
- **Update an existing skill** when the feature extends an area it covers (new sound -> `valefrio-audio`, new item -> `valefrio-inventory-items`, new Bevy pitfall -> `bevy-020-notes`).
- **Create a new skill** in `.agents/skills/<name>/SKILL.md` when the feature opens a new area with its own files, pipeline or pitfalls (as `valefrio-creatures` and `valefrio-dungeon-collision` did). Frontmatter `name` and a `description` that says what it covers and when to use it; body in English, with tables of files, the non-obvious reasons, the user's decisions and a checklist.
- Write what the code cannot say (it has no comments): why a value is what it is, what was tried and rejected, what the user chose.
- A one-off helper that proved its worth during the work (a measurement, a check) moves from the scratchpad to `tools/` and the skill points to it.
- List a new skill in `AGENTS.md` (section 2, "Skills do projeto"). Skip the skill when the feature is small and `AGENTS.md` already says enough.

## Reviewing an agent's work (Antigravity, Claude or other)
Run this list on any large change before merging it:
1. `git fetch`, `git log main..origin/main`, `git diff --stat main origin/main`: what changed and whether anything was deleted.
2. `valefrio_sim` still has no Bevy dependency (`git grep bevy -- crates/valefrio_sim`), `Cargo.toml` gained no crate, no test was removed or weakened, no art in `assets/` was deleted or moved.
3. **Rules leaking into the client:** search the client for `distance_to`, ranges, capacities and `match` over several candidates before a `pending.0.push`. Anything that decides *what happens* moves to the simulation.
4. **Input conflicts:** the same mouse button or key doing two things (UI click and attack, for example). New player input must also stop while the pause menu is open (`run_if(pause_menu_closed)`).
5. **Sounds outside the mixer:** search for `AudioPlayer::new` outside `audio_mixer.rs`; each hit is a sound the volume sliders cannot reach.
6. **Files outside the repository:** textures or sources referenced by absolute paths on the author's machine (copy them next to their FBX in `assets/`).
7. fmt, clippy with zero warnings, tests. Then **ask the user, every time, how to test in the game**: manually (Leonardo or Matheus play it with `cargo dev` and report back) or automatically (capture mode, and **look at the PNGs**).

## Checks before delivering
```powershell
cargo fmt --all
cargo clippy --workspace --features valefrio_client/dev
cargo test --workspace
cargo dev                                               # manual test: the user plays
$env:VALEFRIO_CAPTURE_DIR = "screenshots"; cargo dev   # automatic test: look at the PNGs
```
Zero warnings. Ask which in-game test the user wants (manual or capture) before running either. Do not say a mechanic works until one of them confirmed it; otherwise say it was not checked in the game.
