---
name: valefrio-combat
description: Valefrio combat - player health, each weapon's swing (WeaponSwing - short sword, great sword) landing on a creature, the Fighter state machine of the hungry deserter (approach in guard, wind-up, strike, recovery, breath, winded, flinch), player death and respawn, creature death, and the client feedback (deserter clips per action, health bar, wound flash, death veil, strike sound). Use when changing damage, health, reach, timings, enemy combat behavior, death, or how combat looks and sounds. Dodge, block, the deserter's shield and guard break, grabs and hunger bites are planned next parts - confirm the design with the user first.
---

# Valefrio combat

Design agreed with the user: the **Desertor Faminto** is exhausted, every strike costs him. The long, visible wind-up **is** the attack warning (no UI marker), the slow recovery is the punish window, and he only has breath for two strikes before he must stand and pant. He is slower than the hero's walk, so walking away always works. Planned parts, in order: (1) this one, (2) shield, guard and guard break, (3) short sprint bursts and a desperate grab-and-bite, (4) exhausted animations refined by script. The hero's defense will be a **dodge** (needs a Mixamo clip; re-upload `CHARACTER_BASE` first). The hero's stamina will pay for attacks and dodges too.

## Files
| What | Where |
|---|---|
| Numbers, `WeaponSwing` per weapon (`weapon_swing`), `Fighter`, `CreatureAction`, `within_arc` | `crates/valefrio_sim/src/combat.rs` |
| Player strike, fighters, damage, death, respawn | `simulation.rs` (`resolve_player_strike`, `advance_fighter`, `damage_player`, `damage_creature`, `respawn_player`) |
| Tests | `tests/combat.rs`, `tests/deserter.rs` |
| Deserter clips per action | `crates/valefrio_client/src/creatures.rs` (`play_deserter_pose`) |
| Health bar, wound flash, "Tombaste", strike sound | `crates/valefrio_client/src/combat_feedback.rs` |
| Respawn teleport of the hero | `arena.rs` (`PlayerRespawned`) |
| Capture steps | `capture.rs` (`WaitForDeserter`, `WaitForPlayerDeath`, `WaitForRespawn`, `StrikeDeserter`, `WaitForDeserterDeath`) |

## Rules
- Hero: 100 health. Each weapon has a `WeaponSwing { duration_ticks, strike_tick, damage, reach }`, stored in `PlayerState::attack_swing` when the attack starts; the strike lands once, `strike_tick` ticks in, on the frame where the swing sound plays (`WEAPON_SWING_FRAMES`, 24 fps). Arc: reach plus the target's body radius, cosine 0.35.
  - Short sword (`SHORT_SWORD_SWING`, the starter weapon): 92 ticks, strike at 40 (frame 16 of `sword_attack`), reach 1.8 m, 25 damage, 4 hits kill a deserter.
  - Great sword (`GREAT_SWORD_SWING`, out of the chest for now): 110 ticks, strike at 42 (frame 17 of `attack`), reach 2.2 m, 35 damage, 3 hits.
  - A new weapon needs its `WeaponSwing` (timed from its clip with `tools/measure_hero_timing.py`), a `HeroStance` and clips in `hero.rs`, and a swing sound.
  - The shield (`CrackedShield`, `EquipmentSlot::OffHand`) does not block yet: blocking is part 2.
- Deserter (`Fighter`): `Idle` -> `Approach` when the hero is within 6 m (gives up beyond 9 m) at 0.9 m/s with collision (`resolve_circle`, the hero's body included) -> `WindUp` at 1.5 m for 60 ticks, turning toward the hero until the last 20 (`DESERTER_AIM_LOCK_TICKS`) -> strike: lands if the hero is within 1.9 m and cosine 0.5 of his facing, 25 damage -> `Recover` 80 ticks -> after 2 strikes `Winded` 150 ticks; with no breath he pants instead of winding up. Any hit -> `Flinch` 45 ticks, cancelling a wind-up.
- Events: `CreatureActionChanged`, `CreatureStruck { landed }`, `CreatureDamaged`, `CreatureDied` (creature and fighter removed, so no collision; the client keeps the corpse), `PlayerDamaged`, `PlayerDied`, `PlayerRespawned`.
- Death is provisional: 180 ticks of nothing, then the hero returns to `PLAYER_RESPAWN_POSITION` (hall entrance) with full health and stamina, an open container closes, living fighters go home with full health. Dead ones stay dead. Nothing is lost yet: equipment on death is still an open decision.
- Client timing: the attack clip plays at `cut / wind-up` during `WindUp` and from the cut to the end over `Recover`, so the blade falls exactly on the strike tick. Change both sides together. On `Recover` the running attack only changes speed (no restart). Every other deserter clip change goes through `AnimationTransitions` with a 150 ms blend (`DESERTER_POSE_BLEND`); a hard `stop_all` + `play` read as a flicker in the game.
- Feedback has no impact sounds yet: the strike reuses the great sword swing, lower and positional.
