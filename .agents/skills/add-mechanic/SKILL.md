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
2. If the mechanic depends on an **open decision** listed in `AGENTS.md` (stamina vs cooldowns, death penalty, diseases, vision, traps, telegraphs, map), stop and ask the user. Never pick one silently.
3. Ruled out for good: item durability or breakage, losing levels on death.

## The road
1. **Command** (`crates/valefrio_sim/src/command.rs`): what the player *wants*, never the result. `Attack`, not `DealDamage`.
2. **Simulation** (`crates/valefrio_sim/src/`): the rule itself, inside `Simulation::tick`, in its own module when it grows. All timings are counted in ticks or derived from `TICK_SECONDS`, never from wall time. No Bevy types here.
3. **Event** (`crates/valefrio_sim/src/event.rs`): what *happened*, with everything the client needs to show it (positions, amounts, who). Serde-derived, like every command and event.
4. **Test** (`crates/valefrio_sim/tests/<mechanic>.rs`): drive `Simulation::tick` with commands and assert on state and events. One test per rule, named as a sentence.
5. **Input** (`crates/valefrio_client/src/player_input.rs`): keyboard and gamepad both map to the command, in `SimulationSet::GatherCommands`.
6. **Presentation** (`crates/valefrio_client/src/`): a system that reads `SimulationOutput` and plays the animation, sound, hit-stop or camera shake. It never changes game state.

## Checks before delivering
```powershell
cargo fmt --all
cargo clippy --workspace --features valefrio_client/dev
cargo test --workspace
$env:VALEFRIO_CAPTURE_DIR = "screenshots"; cargo dev   # capture mode: look at the PNGs
```
Zero warnings. Look at the running game (or a screenshot) before saying a mechanic works, then close the client.
