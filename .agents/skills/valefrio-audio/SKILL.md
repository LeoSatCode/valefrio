---
name: valefrio-audio
description: Valefrio's audio - every sound in the game (footsteps shod and barefoot, creature steps, weapon swings, chest, loot bag), recorded Freesound sources cut by tools/cut_sounds.py, positional sounds, sounds tied to hero animation frames, generated sounds, the volume system - the AudioMixer with master and per-category levels (Música, Som Ambiente, Efeitos Sonoros), how to play any new sound through it, the Esc pause menu with its volume sliders built on bevy::ui_widgets::Slider, and the audio.cfg file that keeps the levels between sessions. Use when adding or changing a sound, footsteps, weapon sounds, music, ambience, a volume category, the pause menu or its screens, or the saved audio settings.
---

# Valefrio audio: mixer, pause menu and saved volumes

Audio is presentation, so all of it lives in `crates/valefrio_client`. The simulation never knows about sound: the client plays sounds in reaction to `SimulationOutput` events (see the `add-mechanic` skill).

## Files
| File | Responsibility |
|---|---|
| `src/audio_mixer.rs` (`AudioMixerPlugin`) | `AudioMixer` resource, `SoundCategory`, `VolumeControl`, `MixedSound`, loading and saving `audio.cfg`, applying level changes to sounds that are already playing |
| `src/pause_menu.rs` (`PauseMenuPlugin`) | `Esc` menu (`PAUSA`) and the `Configurações de Áudio` screen with the four sliders; saves the mixer when the audio screen is left |
| `src/ui_theme.rs` | Shared palette, `UI_FONT_PATH` and `ui_text_font`, used by the pause menu and `inventory_ui.rs` so every window looks the same |
| `src/hero_voice.rs` (`HeroVoicePlugin`) | The hero's voice, from the simulation events of one tick (`strongest_cry`): death (`PlayerDied`) beats a bite cry (`PlayerBitten`), which beats a pain grunt (`PlayerDamaged` with health left, skipped when `PlayerBlocked` came in the same tick: the shield sound says it); a new cry cuts the last one; tagged `SessionEntity` |
| `src/hero_sounds.rs` (`HeroSoundsPlugin`) | Panting on exhaustion; footsteps and weapon swings, fired by animation events on the hero's clips; per-weapon sound table |
| `src/containers.rs` | Chest lock and lid sounds, loot bag open and close sounds |
| `src/ambience.rs` (`AmbiencePlugin`) | Ambience (`SessionEntity`, rebuilt on `SessionSet::Respawn`): dungeon air, torch and drips/pebbles indoors; cold open wind, tight spatial loops on the bonfire, forge and apothecary alembic, and sparse crow/wood-creak details outdoors |
| `src/deserter_sounds.rs` (`DeserterSoundsPlugin`) | Every deserter sound, positional: strike, panting, scream, weapons drop, lunge grunt, bite growl, bite; voices cut on flinch or death |
| `src/equipment_sounds.rs` (`EquipmentSoundsPlugin`) | The sound of putting on a piece (`ItemEquipped`, and the same sound when picking the item up from the ground, `ItemPickedUp`): blade for swords, leather and wood for the shield, cloth and rusty buckle for armor, cloth for the pants; nothing on unequip. Also the item hitting the floor (`ItemLanded` from `item_fall.rs`), spatial |
| `src/weapon_hit_sounds.rs` (`WeaponHitSoundsPlugin`) | The sound of a blade reaching a body (`WeaponHitBody`), per weapon, positional |
| `src/creature_sounds.rs` (`CreatureSoundsPlugin`) | First-sighting sting; creature steps: animation events on `crawl` and `dash` for visible creatures, distance walked for hidden ones; the only `SpatialListener` |
| `tools/cut_sounds.py` | Cuts, denoises, pitches and layers the recorded Freesound sources in `tools/sound_sources/freesound/` into `.ogg` files (needs ffmpeg) |
| `tools/measure_creature_timing.py` | Prints the frames where each hand and foot of the creature touches the floor in `crawl` and `dash` |
| `tools/build_sounds.py` | Synthesizes generated sounds (the great sword swing, the shield block and the guard break) and encodes them to `.ogg` with ffmpeg |
| `tools/measure_hero_timing.py` | Prints foot heights and right-hand speed per frame of `hero.glb`, to find the frames where sounds belong |
| `src/capture.rs` | Opens the menu, sets test levels and saves `pause_menu.png` and `audio_settings.png` |

## Every sound in the game
All of them are `SoundCategory::Effects`, except the ambience rows, which are `SoundCategory::Ambience` (the "Som Ambiente" slider).

| Sound | File(s) | Plays on | Base volume | Source |
|---|---|---|---|---|
| Lock rattle and drop | `audio/containers/chest_lock_rattle.ogg`, `chest_lock_drop.ogg` | `ContainerUnlocked`, then when the lock lands | `LOCK_RATTLE_VOLUME` 0.7, `LOCK_DROP_VOLUME` 0.16 | Kenney RPG Audio |
| Chest lid | `audio/containers/chest_lid_open.ogg`, `chest_lid_close.ogg` | `ContainerOpening`, `ContainerClosed` of a chest | `LID_OPEN_VOLUME` 0.75, `LID_CLOSE_VOLUME` 0.36 | Kenney RPG Audio |
| Loot bag | `audio/containers/loot_bag_open.ogg` (`clothBelt`), `loot_bag_close.ogg` (`cloth2`) | `ContainerOpened` / `ContainerClosed` of a `LootBag` | `LOOT_BAG_SOUND_VOLUME` 0.8 | Kenney RPG Audio |
| Footsteps (shod) | `audio/footsteps/boot_stone_step_0..7.ogg` (Freesound 521590, 813622, with stone-room reverb), `wood_step_0..4.ogg` (Kenney `footstep_wood_000..004`), `boot_dirt_step_0..4.ogg` (Pixabay 73777 "Footsteps Dirt 01", cut by `cut_sounds.py`), `boot_water_step_0..4.ogg` (Pixabay 290821 "Foot stepping on a puddle", cut by `cut_sounds.py`, played when a foot lands in a refuge puddle via `is_puddle_at`) | Foot contact frames of `walk`, `unarmed_walk`, `run`, `unarmed_run`, chosen by the surface/puddle under the hero | 0.3 walking, 0.45 running | Freesound (CC0), Kenney Impact Sounds, Pixabay |
| Barefoot footsteps | `audio/footsteps/barefoot_stone_step_0..7.ogg`, `barefoot_wood_step_0..4.ogg`, `barefoot_dirt_step_0..4.ogg` (two layered Kenney `footstep_grass` rustles past the initial impact, soft fade-in, 450 Hz high-pass via `cut_sounds.py`), `barefoot_water_step_0..4.ogg` (Pixabay 290821 pitched lighter/softer via `cut_sounds.py`) | Same frames as the shod steps, when nothing is in `EquipmentSlot::Feet` | shod volume x `BAREFOOT_VOLUME_SCALE` 1.0 (the recordings are already softer) | Freesound 245938, 272287 (stone, with stone-room reverb), 635054 (wood), Kenney Impact Sounds (dirt), Pixabay 290821 (water), cut by `tools/cut_sounds.py` |
| Lurker crawl steps | `audio/creatures/lurker_crawl_step_0..4.ogg` (palm slap pitched 0.6x + claw click) | `crawl` frames 0, 10, 20, 30; hidden creature every 0.25 / 0.6 m, audible only for `UNSEEN_STEPS_AUDIBLE_SECONDS` (12 s, the user cut the prowl's 20 s of steps by 40%) with a linear fade to silence over the last `UNSEEN_STEPS_FADE_SECONDS` (6 s); spatial | `CRAWL_STEP_VOLUME` 0.6 | Freesound 260824, 406662 (CC0) |
| Lurker dash steps | `audio/creatures/lurker_dash_step_0..3.ogg` (dog claws skittering 0.8x + low slap) | `dash` frames 1, 8, 13; spatial | `DASH_STEP_VOLUME` 0.7 | Freesound 208654, 260824 (CC0) |
| Lurker reveal sting | `audio/creatures/lurker_reveal_0.ogg` | The first `CreatureAppeared { hidden: false }` of the session (the crossing), not spatial | `REVEAL_VOLUME` 0.35 | YouTube "Scary Sound Effects" (Nicole Worrall), royalty free per the user; screen recording in `tools/sound_sources/screen_recordings/` |
| Hero panting | `audio/hero/panting_0.ogg` (5 s) | `StaminaChanged` turning `exhausted` on, not spatial | `PANTING_VOLUME` 0.28 | Freesound 395563 (CC0) |
| Dungeon air (ambience) | `audio/ambience/dungeon_air_loop.ogg` (48 s loop) | From startup, looped, not spatial | `DUNGEON_AIR_VOLUME` 0.38 | Freesound 530161 + 454356 under it (CC0) |
| Torch crackle (ambience) | `audio/ambience/torch_loop.ogg` (30 s loop) | From startup, looped, not spatial (the torch is on the hero) | `TORCH_VOLUME` 0.09 | Freesound 519520 (CC0) |
| Drips and pebbles (ambience) | `audio/ambience/drip_0..5.ogg`, `pebbles_0..2.ogg` | Every 8 to 25 s (first after 5 s) in the dungeon, 70% drip / 30% pebbles, at a random point 4 to 10 m from the hero and 0.5 to 2.5 m high, playback speed 0.9 to 1.1, spatial | `DRIP_VOLUME` 0.33, `PEBBLE_VOLUME` 0.38 | Freesound 177958; 569746, 521956, 567251 low-passed (CC0) |
| Refuge wind (ambience) | `audio/ambience/refuge_wind_loop.ogg` (34 s loop) | Outdoors (`is_outdoor`), looped, not spatial, `SessionEntity` | `REFUGE_WIND_VOLUME` 0.14 | Freesound 697217 (CC0, HQ preview) |
| Bonfire & forge (ambience) | `audio/ambience/bonfire_loop.ogg`, `forge_hearth_loop.ogg` (low-passed 850 Hz) | Outdoors, spatial loops at `Bonfire` and `Forge` with tight `SpatialScale` (0.60 / 0.65) | `0.42` / `0.65` | Freesound 519520 (CC0) |
| Workshop details (ambience) | `ember_pop_0..1.ogg`, `bellows_puff_0..1.ogg`, `alembic_bubble_0..1.ogg`, `glass_clink_0..3.ogg`, `parchment_rustle_0..1.ogg`, `parchment_shuffle_0..1.ogg`, `canvas_flap_0..1.ogg`, `infirmary_cough_0..2.ogg` | Every 6 to 12 s outdoors for the nearest station within 5.5 m (`Bonfire` crackle, `Forge`, `ApothecaryTent` alternating slow bubbling and glass handling/clinks, `ScribeDesk` alternating writing and paper shuffling, `Infirmary` canvas flap); `Infirmary` cough plays immediately on arriving within 5.5 m and every 18–25 s while near, spatial (`SpatialScale` 0.60–0.65), and publishes `InfirmaryCoughed` so `refuge_art.rs` triggers the patient's `cough` clip in sync | `0.95` (bonfire) / `0.85` (forge) / `0.55` / `0.78` (bubble) / `0.55` (glass) / `0.42` (writing) / `0.46` (shuffle) / `0.46` (canvas) / `0.62` (cough) | Freesound 519520, 368498, 533147, 852571, 753281, 330638, 407839 (CC0, HQ previews) |
| Refuge details (ambience) | `audio/ambience/crow_0..1.ogg`, `wind_gust_0..1.ogg`, `wood_creak_0..1.ogg`, `canvas_flap_0..1.ogg` | Every 15 to 35 s outdoors: 35% crow (global, heard across the whole camp), 25% wind gust, 20% wood creak, 20% canvas flap (spatial) | `0.22` / `0.26` / `0.45` / `0.46` | Freesound 512780, 813115, 521820, 506665, 618085, 330638 (CC0, HQ previews) |
| Anvil hammer strikes (ambience) | `audio/ambience/anvil_strike_0..2.ogg` | Synced to the 3 impact frames (33.7, 63.7, 93.7 at 30 fps — 1.0 s cadence) of Borin's `hammer` clip in `villagers.rs` (alternating 8 s and 18 s idle pauses), spatial on the anvil (`SpatialScale` 0.70) | `ANVIL_STRIKE_VOLUME` 0.45 | User-supplied (`tools/sound_sources/user_anvil_strike.mp3`) |
| Great sword swing | `audio/weapons/great_sword_swing.ogg` | `SWING_LEAD_SECONDS` (0.17 s) before frame 17 of `attack` (the contact), when `PlayerAttacked { weapon: GreatSword }` started it; starts part-way in (`whoosh_settings`) so its peak meets the contact; faded out in 60 ms when the blade connects | `WEAPON_SWING_VOLUME` 0.3 | Generated by `tools/build_sounds.py` |
| Short sword swing | the same file at speed 1.2 (`SHORT_SWORD_SWING_SPEED`), lighter | 0.17 s before frame 16 of `sword_attack`, same lead, skip and cut | `WEAPON_SWING_VOLUME` 0.3 | Generated by `tools/build_sounds.py` |
| Heavy swing (both weapons) | the weapon's swing file at its speed × 0.82, lower | `SWING_LEAD_SECONDS` × clip speed before the strike fraction of `sword_heavy_attack` or `heavy_attack` (`HEAVY_WEAPON_SWINGS` pairs each clip with its simulation swing, so the fraction is `strike_tick / duration_ticks` and moves with the simulation); same skip and cut as the light swing | 0.42, louder | Generated by `tools/build_sounds.py` |
| Deserter panting | `audio/creatures/deserter_panting_0.ogg` (3 s, the same recording from 5.85 s, pitched 0.8 so it is rougher and does not sound like the hero) | `CreatureActionChanged { action: Winded }`, spatial at the deserter's head (`STRIKE_HEARING_SCALE`); despawned when he flinches or dies | `DESERTER_PANTING_VOLUME` 0.75 | Freesound 395563 (CC0) |
| Deserter scream | `audio/creatures/deserter_scream_0.ogg` (2.3 s, pitched 0.9) | `CreatureActionChanged { action: Disarm }`, spatial at his head; cut on flinch or death | `SCREAM_VOLUME` 0.7 | Freesound 435651 (CC0, HQ preview) |
| Deserter weapons drop | `audio/weapons/deserter_weapons_drop_0.ogg` (blade on concrete + planks pitched 0.85, 70 ms later, at 0.6) | When `dropped_weapons.rs` spawns the floor models (`Added<DroppedWeapon>`), spatial at the floor | `WEAPONS_DROP_VOLUME` 0.55 | Freesound 434332, 478238 (CC0, HQ previews) |
| Deserter lunge grunt | `audio/creatures/deserter_lunge_0.ogg` (short 0.62 s variation of `DEMON_SCREAM` from 0.14 s, pitched 0.96, same voice as the disarm scream) | `CreatureActionChanged { action: Lunge }`, spatial | `LUNGE_VOLUME` 0.55 (-22 dB in game) | Freesound 435651 (CC0, HQ preview) |
| Deserter bite growl | `audio/creatures/deserter_bite_growl_0.ogg` (1.6 s, pitched 0.9) | `CreatureActionChanged { action: Grab }`, spatial; cut on flinch or death | `BITE_GROWL_VOLUME` 0.5 | Freesound 467701 (CC0, HQ preview) |
| Deserter bite | `audio/creatures/deserter_bite_0.ogg` (flesh crunch, pitched 0.9) | `PlayerBitten` (end of the grab, with the damage), spatial | `BITE_VOLUME` 1.0 | Freesound 155973 (CC0, HQ preview) |
| Shove | `audio/weapons/shield_block.ogg` at speed 0.75 (`SHOVE_THUD_VOLUME` 0.8) + `deserter_lunge_0.ogg` at speed 0.8 | `PlayerShoved`, spatial at the deserter (chest and head); cuts his bite growl first | 0.8 / 0.33 | the files above |
| Deserter pain | `creatures/deserter_hurt_*`: the three Kodack "Male Grunts" takes at 0.8x, loudness matched | `CreatureDamaged` with health left, voice at the head; skipped in the tick of `Disarm` (the scream says it) and on death (the death rasp) | 0.72 (-22 dB in game) | Freesound CC0 |
| Deserter death | `creatures/deserter_death_0.ogg`: tonsil5 "Zombie Death 1" at 0.85x, with the rasp of rezidentevil "dying monster" (1.6-4.6 s, 0.85x, 0.55 gain, 0.35 s later) | `CreatureDied`, voice at the head; cuts his other voices | 0.38 (-21 dB in game) | Freesound CC0 |
| Short sword hitting a body | `audio/weapons/short_sword_body_hit_0..2.ogg` | `WeaponHitBody { weapon: ShortSword }` (the hero's cut or the deserter's), spatial at chest height | `SHORT_SWORD_BODY_HIT_VOLUME` 1.0 | Freesound 877025-7, 635046, 870738, 528834 (CC0, HQ previews) |
| Great sword hitting a body | `audio/weapons/great_sword_body_hit_0..2.ogg` | `WeaponHitBody { weapon: GreatSword }`, spatial at chest height | `GREAT_SWORD_BODY_HIT_VOLUME` 1.0 | Freesound 877025-7, 635046, 870738, 528834, 641046 (CC0, HQ previews) |
| Equipping | `audio/equipment/short_sword_equip_0..1`, `great_sword_equip_0..1`, `shield_equip_0..1`, `armor_equip_0..2` (rusty pieces), `cloth_equip_0..1` (pants) | `ItemEquipped` and `ItemPickedUp`, by `item.kind` (`EquipmentSounds::for_item`), not spatial | `EQUIP_VOLUME` 0.7 | Kenney RPG Audio, layered by `cut_sounds.py` (`EQUIP_SOUNDS`) |
| Item hitting the floor | `audio/equipment/short_sword_drop_0..1` and `great_sword_drop_0..1` (Freesound `metal-blade-drop`, pitch 1.1 and 0.8, the clean takes at 0.45 s and 2.78 s; the 7.56 s take has a second, louder hit), `shield_drop_0..1` (`planks-clattering` + Kenney `dropLeather`), `armor_drop_0..1` (`dropLeather` + `metalClick`/`metalLatch`), `cloth_drop_0..1` (`dropLeather` + cloth) | `ItemLanded` (the dropped item's first touch of the floor), by `kind` (`EquipmentSounds::drop`), spatial (`HEARING_SCALE` 0.25) at the landing point | `DROP_VOLUME` 0.6 | `cut_sounds.py` (`DROP_SOUNDS`, loudness -22 dBFS) |
| Blade on the cracked shield | `audio/weapons/short_sword_shield_hit_0..2.ogg`, `great_sword_shield_hit_0..2.ogg` | `CreatureBlocked { weapon }` (the hero's blow on the deserter's shield) and `PlayerBlocked { weapon: Some(..) }` (the deserter's sword on the hero's shield; the user asked for both to sound the same, it is the same shield), spatial at 1.3 m, cycling variants and speeds like the body hits; the striker's whoosh is cut | 1.0 (about -19 / -21 dB in game) | Kenney RPG `chop` (blade biting wood: 1.0-1.1 short, 0.75-0.85 great) + Kenney Impact `impactWood_medium`/`heavy` + `impactMetal_light`/`medium` at 0.4-0.45, stone room, `cut_sounds.py` (`short_sword_shield_hits`, `great_sword_shield_hits`). The user wanted "metal hitting wood" |
| Deserter block effort | `creatures/deserter_hurt_*` at speed 1.05 (same voice as his pain grunt, softer and slightly brisker) | `CreatureDamaged` in a tick with his `CreatureBlocked`, 0.1 s after the impact, voice | `BLOCK_EFFORT_VOLUME` 0.36 (-6 dB under `HURT_VOLUME`) | Freesound CC0 (Kodack) |
| Shield block (no blade) | `audio/weapons/shield_block.ogg` | `PlayerBlocked { weapon: None }` (the desperate lunge stopped by the shield), not spatial | `SHIELD_BLOCK_VOLUME` 0.9 | Generated by `tools/build_sounds.py` |
| Guard break | `audio/weapons/shield_guard_break.ogg` | `PlayerGuardBroken`, not spatial | `GUARD_BREAK_VOLUME` 1.0 | Generated by `tools/build_sounds.py` |

Licenses: `assets/audio/KENNEY_RPG_AUDIO_LICENSE.txt`, `assets/audio/KENNEY_IMPACT_SOUNDS_LICENSE.txt`, and every file listed in `CREDITS.md`. When adding a sound from a pack, copy only the files used into `assets/audio/<area>/` with a descriptive name and record the original name in `CREDITS.md`. Never leave a whole pack or its `.zip` inside `assets/`: everything there ships to players.

## Sounds tied to animation frames
- A sound that belongs to a body movement (a foot touching the ground, a blade cutting the air) is fired by an **animation event**, not by a timer or by the simulation event. It then stays in sync with the clip, its speed and blending.
- `hero.rs::build_hero_animations` calls `hero_sounds::add_hero_sound_events(clip_name, clip)` once per clip name, on the hero's own copy of the clip (see `bevy-020-notes`, "Animation events"), when the hero animations are built; the build waits until every clip of `hero.glb` is in `Assets<AnimationClip>`.
- The frames are counted at **24 per second** (`HERO_CLIP_FRAMES_PER_SECOND`), the rate Blender uses when it imports `hero.glb`. `frame / 24` is the time in seconds inside the clip.
- **Weapon swing:** `WEAPON_SWING_FRAMES` gives each attack clip its frame: `attack` 17, `sword_attack` 16 (the right hand's peak speed in `tools/measure_hero_timing.py`). On `attack`, The hand only starts its fast arc at frame 17 (peak speed at frames 20 and 26). Frames 0 to 16 are the wind-up, so a sound at the start of the 110-tick attack would play before the blade moves. The frames are the **contact** frames (the simulation's `strike_tick`); the event fires `SWING_LEAD_SECONDS` earlier (see "Hit order" below).
- **Which weapon:** `PlayerAttacked` carries `weapon: ItemKind`, and `remember_attacking_weapon` loads that weapon's sound into `AttackingWeapon`. `play_weapon_swing` (an observer on `WeaponSwing`) plays it. To give a new weapon its own swing, add a match arm in `weapon_swing_sound`; a weapon without an arm swings in silence. A new weapon with a different attack clip needs its own entry in `WEAPON_SWING_FRAMES` too; `weapon_swing_sound` also returns the playback speed.
- **Footsteps:** `FOOTSTEP_TIMINGS` lists each locomotion clip with the two frames where a foot lands (`walk` 9 and 26, `unarmed_walk` 9 and 25, `sword_walk` 9 and 22, `run` 5 and 13, `unarmed_run` 7 and 16, `sword_run` 6 and 15) and its volume. They use `add_event_fn` so the step only sounds when the clip's blend weight is at least `MIN_FOOTSTEP_CLIP_WEIGHT` (0.5). Without that check, a clip fading out during the 180 ms pose blend adds an extra step.
- **Variation:** `play_footstep` cycles the five stone steps and four playback speeds (0.94 to 1.05) with a counter, so two consecutive steps never repeat the same file. No random crate is needed.
- **Measuring new frames:** run `tools/measure_hero_timing.py` (command in `AGENTS.md`).
  - **Footsteps:** a foot touches the ground on the first frame where its height reaches the bottom of its curve.
  - **Swing:** the blade cuts the air where the right-hand speed rises toward its highest values.
  - After a new Mixamo animation, measure again and update the constants. The clip names must match `HeroClip::name()`.

## Footsteps by surface
- **The floor is world data, so it lives in the simulation:** `valefrio_sim::SurfaceKind` (`Stone` by default, `Wood`, `Dirt`) and `SurfacePatch` (an axis-aligned rectangle with a kind). `Simulation::surface_at(position)` returns the kind of the most recently added patch that contains the position (edges included), or `Dirt` inside an `AreaKind::Ground` area (the Last Light refuge), or `Stone` otherwise. `surface_patches()` and `spawn_surface_patch()` expose and add patches. Tests are in `crates/valefrio_sim/tests/surfaces.rs`.
- **Test room:** `Simulation::default()` adds one wooden patch from (2.5, −0.5) to (5.5, 2.5), right of the start and clear of the chest and pillars. Capture mode runs onto it, so its first steps are stone and the last ones wood. It leaves `Simulation::default()` together with the test chest when dungeon generation exists; the generator will add patches (or replace them with its own floor data behind the same `surface_at`).
- **Drawing:** `arena.rs::spawn_surface_patch` draws each patch from the simulation: wood as 0.3 m planks in two alternating browns, stone as one slab.
- **Sound:** `play_footstep` asks `surface_at(player position)` and whether `EquipmentSlot::Feet` holds anything when the animation event fires, and plays the variants for that `(SurfaceKind, Footwear)` pair (`footstep_sound_paths`). Barefoot steps use the same base volume (`BAREFOOT_VOLUME_SCALE` 1.0): their recordings are already softer. A new surface needs both a shod and a barefoot set. The same counter cycles files and playback speeds on every surface.
- **Adding a surface** (for example dirt, water or metal grates for the sewers and furnaces):
  1. add the `SurfaceKind` variant and a surface test;
  2. add its sounds to `assets/audio/footsteps/` and `CREDITS.md`, and their paths in `footstep_sound_paths`;
  3. add it to `SURFACES_WITH_FOOTSTEPS`;
  4. add its look in `spawn_surface_patch`.

  The Impact Sounds pack in `tools/.cache/kenney/` also has `footstep_grass`, `footstep_snow` and `footstep_carpet`. It has no water or metal steps.

## Weapon impacts (`weapon_hit_sounds.rs`)
- **Simulation:** `SimulationEvent::WeaponHitBody { weapon: ItemKind, position }` is emitted when a blade reaches a body: in `resolve_player_strike`, once per creature in the arc, at its position, with the hero's weapon (`PlayerState::attack_swing` keeps the `ItemKind` with the `WeaponSwing`); and in `strike_player`, when the deserter's strike gets past the shield, at the hero's position, with `DESERTER_WEAPON` (`ShortSword`, the same sword the hero finds). It comes before the `CreatureDamaged`/`PlayerDamaged` of the same hit. A strike caught on the shield is no body hit (the shield sound says it), and neither is the bite. Tests in `tests/weapon_hits.rs` and `tests/desperate.rs::the_bite_is_not_a_weapon_hit`.
- **Client:** `WeaponHitSoundsPlugin` plays the weapon's body hit on that event (base volume 1.0, about -16 dB in game, 10 to 11 dB over the whoosh), positional at chest height (1.2 m) at the event's position, cycling the three variants and four playback speeds (0.96 to 1.04). `WeaponHitSounds::body_hit` is the table: a weapon without an arm hits in silence. It plays on top of the swing (hero: animation frame; deserter: `CreatureStruck`) and the victim's pain voice.
- **Hit order** (asked by the user, December 2026: "whoosh, then impact, then the groan"; the impact louder than the whoosh, and the whoosh cut into the impact when the blade connects):
  1. **Whoosh first.** Every swing whoosh starts `SWING_LEAD_SECONDS` (0.17 s) before the contact: the hero's on an animation event at the contact frame minus the lead; the deserter's when his `Fighter` is in `WindUp` with `ticks_left` equal to the lead in ticks (10), read from the simulation after each step (`CreatureStruck` no longer plays it). `whoosh_settings` sets `start_position` to `0.30 s - lead x speed`, so the file's peak (0.30 s) lands on the contact instead of 0.3 s late.
  2. **Cut on contact.** Whoosh entities carry `SwingWhoosh(Striker)`. `WeaponHitBody { striker, .. }` (the simulation says who struck: `Striker::Player` or `Striker::Creature(id)`), `PlayerBlocked` (the shield is a contact too) and the striker's `Flinch` give that striker's whoosh `FadeOut::over(0.06)`, a 60 ms fade into the impact. A miss lets it ring out.
  3. **Impact** in the contact tick, louder than everything else in the exchange.
  4. **Voice 0.1 s later** (`VOICE_AFTER_IMPACT_SECONDS` in `hero_voice.rs` and `deserter_sounds.rs`): pain, bite and death cries spawn paused with `StartDelay` and start after the delay, so the cry answers the blow instead of masking it.
- **`FadeOut` and `StartDelay`** live in `audio_mixer.rs` and work on any mixed sound, plain or spatial. `StartDelay::delayed(seconds, settings)` returns the component and the settings with `paused: true`; spawn both. `FadeOut` lowers the volume linearly from the mixer level and despawns the sound at the end.
- **Sounds** (`tools/cut_sounds.py`, both through `in_stone_room` and matched to -20 dB RMS):
  - `weapons/short_sword_body_hit_0..2`: flesh only, from the first millisecond. A designed meaty sword hit (877025/6/7) as the onset; a wet watermelon slash (635046 at 21.53, 38.1 and 28.15 s, 0.5 s, pitch 0.95) at 0.9 with no delay, so the flesh tears open right at the contact; a knife stabbing raw chicken (870738 at 1.52, 4.86 and 9.31 s, pitch 0.9) at 0.5; a sloppy splosh (528834) at 0.4, 20 ms later. Matched to -17 dB RMS. Base volume 1.0 (about -17 dB in game).
  - `weapons/great_sword_body_hit_0..2`: the same layers lower and longer: the meaty hit at pitch 0.8, a 0.7 s tear at 0.85 and 0.95 (28.15, 21.53, 38.1 s), the chicken stab at 0.75 (3.34, 11.99, 14.06 s), the splosh at 0.75, plus the wet "Gore Impact" (641046, pitch 0.8) at 0.45. Base volume 1.0 (about -16 dB in game).
  - History (December 2026): (1) a dry knife stab with a bright slice; (2) raw-chicken stab and watermelon tear ("lacks blade hitting flesh"); (3) a butcher's cleaver chop, a bone crack and a low punch for drama ("too dry"); (4) the same plus the wet tear and a splosh, which still opened with the cleaver on a wooden board (the user: "sounds like wood, a dry cleaver chop; I want flesh being cut the moment the blade connects"). (5), the current one: no chop, no bone, no punch, no steel. Every layer is wet flesh and the tear starts with the onset. Never put a chopping-board or cleaver recording (it carries the board's wood knock) or a dry crack at the front of a body hit.
  - `tools/sound_sources/kenney_rpg/` holds the Kenney RPG originals that `cut_sounds.py` layers (`KENNEY_RPG` prefix, relative to `freesound/`), and `tools/sound_sources/kenney_impact/` the Impact Sounds files used by the shield hits (`KENNEY_IMPACT`, helper `impact()`).
- `python tools/cut_sounds.py assets/audio --only <prefix> ...` renders only the listed sounds or loops, so the other files are not rewritten.
- **Still planned:** other materials (wood, stone wall, metal) need the simulation to say what the blade touched; they would become `WeaponHit { weapon, material, position }` with `ImpactMaterial` (`Flesh`, `Wood`, `Stone`, `Metal`), and the decision of what counts as each is the user's. Kenney candidates in `tools/.cache/kenney/`: `impactWood_heavy`, `impactMining`, `impactMetal_heavy`, `impactPlate_heavy`.
- `cut_sounds.py` rewrites every sound; to add one without touching the others' bytes, render into a scratch folder and copy only the new files. A layer must start at least `PRE_ROLL` (0.01 s) into its source, or the cut is empty.

## Recorded sounds (`tools/cut_sounds.py`)
- **Where sounds come from:** Kenney first (CC0, already in `tools/.cache/kenney/`). When Kenney has nothing that fits (barefoot steps, a creature), Freesound with the CC0 filter (CC-BY is acceptable with a credit line; never NC, the game is sold). Downloading the originals needs a logged-in account: the user signs in and saves the files, since the browser's save dialog is theirs. Without a login, the HQ preview of a CC0 sound downloads directly (`https://cdn.freesound.org/previews/<id/1000>/<id>_<user id>-hq.mp3`, the link is in the sound page) and is good enough for the prototype; ask the user before downloading. The `tools/.cache/kenney/` folder is not in the repository: on a new machine, download the Kenney packs again from kenney.nl.
- Keep each original untouched in `tools/sound_sources/freesound/` (shipped never: `tools/` is in `.releaseignore`), with the Freesound id in the file name, and credit it in `CREDITS.md` with the id.
- ffmpeg is not bundled: on Windows install it with `winget install Gyan.FFmpeg`; in Git Bash put it on the PATH with `export PATH="$(ls -d /c/Users/$USER/AppData/Local/Microsoft/WinGet/Packages/Gyan.FFmpeg*/ffmpeg-*/bin):$PATH"` (a new terminal picks it up by itself). `cut_sounds.py` rewrites every file it knows, so to change only a few, render into a scratch folder and copy just those files into `assets/audio/`.
- `tools/cut_sounds.py` decodes with ffmpeg to 48 kHz mono, optionally filters a source (`SOURCE_FILTERS`: `afftdn` denoise on the barefoot concrete run, low-pass on the pebbles), cuts each hit from 10 ms before its onset, resamples for pitch (lower and longer together, like slowing a tape), fades the tail, mixes layers with a delay and gain, peaks every file at -1 dBFS (the level of the Kenney steps) and writes Vorbis `.ogg`. Every cut is a start time in seconds in `SOUNDS`.
- **Stone needs a room.** The user heard both the Kenney concrete steps and a dry barefoot-on-tile recording as wood: a dry thump with no hard attack reads as a house floor. Stone steps now come from real stone or concrete recordings and pass through `in_stone_room` (`STONE_ROOM_SOUNDS`): a convolution with five early reflections (7 to 43 ms) and a dark noise tail (decay 85 ms, low-passed at 3.5 kHz, 0.4 s), then every file is matched to the same average loudness (`STONE_STEP_LOUDNESS_DBFS`, -23 dB RMS, peaks capped at -1 dB) instead of the same peak, because long soft barefoot pads would otherwise play 7 dB louder than boots. Wood steps stay dry.
- **Choosing the hits:** find onsets on the RMS envelope, then reject hits that are tonal or periodic (a voice, a creak, a dog's panting) and look at the waveforms of the results before shipping. Takes rejected so far: baby slaps with ripples at 4.864 s and 7.767 s, the wood step at 6.563 s (creak).
- **The creature is layered**, because no recording of a monster crawling on stone was good: a crawling child's palm slap pitched to 0.6x is the heavy pad, a fingernail tap at half volume 15 ms later is the claw; the dash uses a dog's claws skittering on concrete at 0.8x over a slap at 0.5x.

## The mix (December 2026)
The level a player hears is the file's loudness plus `20 * log10(base volume)`. `tools/measure_sound_levels.py` prints each file's loudness (loudest 0.3 s window for one-shots, average for `*_loop` files, with a 100 Hz high-pass so laptop speakers and headphones agree); add the base volume to get the in-game level, and keep every sound near its target, relative to the hero's walking step:

| Sound | In game | Relative to a walking step |
|---|---|---|
| Hero walking / running step (shod) | -31 / -27 dB | reference |
| Barefoot step | -36 / -33 dB | 5 dB softer |
| Panting | -28 dB | like a running step |
| Hero pain grunt (`hurt_*`, unfa, cut to 0.4 s so a hit reads as a short "ai", not a long cry (the user's call, December 2026); same peak as before) / bite cry (`bitten_*`, the longest unfa grunts) / death (Replix, pitched 0.95) | -21 / -21 / -19 dB | 10 to 12 dB louder: getting hurt must be heard over the fight. All three pass through `in_stone_room` |
| Deserter panting (close; quieter further away) | -26 dB | 5 dB louder: it tells the player to strike now |
| Deserter scream | -20 dB | 11 dB louder: the change of phase must be heard |
| Deserter weapons drop / lunge grunt | -22 / -21 dB | 9 to 10 dB louder |
| Deserter bite growl / bite | -23 / -23 dB | 8 dB louder (the bite file is peaky; it cannot go higher without clipping) |
| Lurker crawl / dash steps (within 4 m; quieter further away) | -24 dB | 7 dB louder: the threat must cut through |
| Lurker reveal sting | -21 dB | 10 dB louder, once |
| Hero swing whoosh / deserter whoosh | -27 / -27 dB | 4 dB louder; about 12 dB under the impact it leads into (the user wants the hit clearly over the swing) |
| Short / great sword hitting a body | -17 / -16 dB | 14 to 15 dB louder: the loudest sound of an exchange, over the whoosh and the cry |
| Chest rattle, lid, lock drop | -23 to -22 dB | 8 dB louder (close to the player, a big object) |
| Loot bag | -28 dB | 3 dB louder |
| Equipping a piece | -26 dB | 5 dB louder: it answers a click, close to the hero |
| Drips / pebbles (before distance) | -32 / -35 dB | a little softer, then fading with distance |
| Dungeon air loop | -40 dB | 9 dB softer: a continuous sound feels louder than its level |
| Torch loop | -46 dB | barely there |

The first pass had the sting at -13 dB and the chest lock drop at -8 dB (the Kenney `metalPot2` file is very hot), which the user heard as far too loud. A new sound: measure it, pick its place in this table and set the base volume from the difference. The user listens on laptop speakers too, so check that nothing important lives only below about 150 Hz.

## Ambience (`ambience.rs`)
- No music for now: the user wanted the silence filled, and the room itself (air, drips, falling grit) is scarier than a score. A music track would go in `SoundCategory::Music`.
- **Loops** (`LOOPS` in `cut_sounds.py`): each layer is cut `length + crossfade` long, scaled to equal RMS times its gain, summed, and the last `crossfade` seconds are blended into the first with an equal-power fade, so the loop point is seamless; the result sits at `LOOP_LOUDNESS_DBFS` (-20) RMS and the game sets the real level with the base volume.
- **Details** are what keeps the bed from sounding like a recording: a xorshift clock in `DetailClock` (seeded from the system time; no random crate) picks the gap, the sound, the direction, the distance and the playback speed. They are spatial, so they come from the dark around the player.
- Drip takes were chosen where the next drip in the recording starts more than about 2.5 s later, so a cut never carries a second drip in its tail. Pebbles are low-passed in `SOURCE_FILTERS` (3 kHz, 2.2 kHz for the heavy "Stones Falling", also pitched 0.8) to sound far away, and matched to -30 dB RMS by `at_loudness` (never past -1 dBFS peak, so the soft gravel stays quieter).
- `530161` is 51 MB; only the excerpt used (60 s to 115 s, flac) is kept in `tools/sound_sources/freesound/`. Keep big sources trimmed: GitHub refuses files over 100 MB, and the 112 MB torch loop by LordStirling was skipped for that reason.

## Generated sounds (`tools/build_sounds.py`)
- Plain Python with numpy, encoded by ffmpeg on the PATH, like `cut_sounds.py`: `python tools/build_sounds.py assets/audio/weapons [file_name ...]` (names limit the run, e.g. `shield_block`). It used to run inside Blender and convert with `sound.mixdown`, but in Blender 5.2 that writes **silent** files (-91 dB), so check any new file with `python tools/measure_sound_levels.py assets/audio`. Bevy here only decodes `.ogg` (the `vorbis` feature); do not ship `.wav`.
- **Great sword swing:** band-passed noise whose center sweeps from 170 Hz up to 520 Hz and back, plus a low "body" layer and a quiet "air" layer. The envelope peaks at 0.30 s of 0.62 s, and a fixed seed keeps it reproducible. To tweak it, change the values in `GREAT_SWORD_SWING` and regenerate.
- **Shield block / guard break** (`SHIELD_BLOCK`, `SHIELD_GUARD_BREAK`, kind `impact`): damped sine modes for the wood (86 to 305 Hz) and a quieter metal rim (810 to 2270 Hz), plus a short low-passed noise knock; the break is lower, longer and adds band-passed splinter crackle. Both at about -22 dB RMS.
- A synthesized sound is fine for the prototype. A recorded or licensed sound can replace the file later without touching the code, as long as it keeps the name.

## The mixer
- `SoundCategory` is what a sound **is**: `Music`, `Ambience`, `Effects`. `SoundCategory::ALL` lists them in menu order.
- `VolumeControl` is what a slider **controls**: `Master` or `Category(SoundCategory)`. `VolumeControl::ALL` is master first, then the categories. `display_name()` gives the pt-BR label (`Volume Geral`, `Música`, `Som Ambiente`, `Efeitos Sonoros`) and `settings_key()` the key in `audio.cfg`.
- Levels are linear, `0.0..=1.0`, clamped in `AudioMixer::set_level`. A sound's final volume is `base_volume × master × category`.
- `apply_mixer_levels` runs when `AudioMixer` changes and updates every `AudioSink` that carries a `MixedSound`, so long sounds (music, ambience loops) follow the slider while playing. One-shot sounds get the right volume at spawn.

## Playing a new sound
Never spawn a bare `AudioPlayer`: it would ignore every slider. Always go through the mixer:

```rust
fn play_footstep(mut commands: Commands, mixer: Res<AudioMixer>, sounds: Res<HeroSounds>) {
    commands.spawn(mixer.mixed_sound(
        sounds.footstep.clone(),
        SoundCategory::Effects,
        FOOTSTEP_VOLUME,
        PlaybackSettings::DESPAWN,
    ));
}
```

- **Category:** combat, items, doors, chests and UI clicks are `Effects`; wind, dripping water and crowd murmur are `Ambience`; the soundtrack is `Music`.
- **Base volume:** a `const` at the top of the file (like `CHEST_SOUND_VOLUME`), used to balance sounds against each other. Keep it at or below `1.0`.
- **Playback settings:** `PlaybackSettings::DESPAWN` for one-shots and `PlaybackSettings::LOOP` for music and ambience. `mixed_sound` overrides the volume in the settings, so don't set it yourself.
- Load handles once in a `Startup` system into a resource (see `ChestSounds`), and play them from systems that read `SimulationOutput`.
- **Positional sounds:** add `.with_spatial(true)` (and a `SpatialScale`) to the settings and spawn the mixed sound with a `Transform` at the source. The only listener is `PlayerListener` in `creature_sounds.rs`; don't add a second one. The mixer updates `SpatialAudioSink` volumes too.
- Audio files go in `assets/audio/<area>/` as `.ogg`, and their license goes in `CREDITS.md` (and the license file next to them when the pack ships one).

## Adding a volume category
1. Add the variant to `SoundCategory` and `SoundCategory::ALL`.
2. Add a field to `AudioMixer` (with `FULL_LEVEL` in `Default`) and cover it in `level` and `set_level`.
3. Add it to `VolumeControl::ALL`, `display_name` (pt-BR) and `settings_key` (English, never renamed afterwards: an old key in a player's file would be ignored and that level would go back to 100%).
4. The audio screen builds one slider per entry of `SoundCategory::ALL`, so nothing else changes there. Extend the tests in `audio_mixer.rs`.

## Pause menu
- **Esc order** (`toggle_pause_menu`, which runs before `inventory_ui::handle_hotkeys`):
  1. If an inventory panel or a container is open, `Esc` belongs to the inventory and closes them.
  2. With nothing open, `Esc` opens `PAUSA`.
  3. From the audio screen it goes back to `PAUSA`, and from `PAUSA` it closes the menu.
  4. `X` closes the menu from any screen, and `Voltar` goes back.
- **Modal while open:** `pause_menu_closed` gates the inventory hotkeys and the player's movement, attack and interact input. The backdrop is a full-screen `Node` at `GlobalZIndex(50)` (below the inventory's `DragGhost` at 100), so it also swallows clicks.
- **The game does not pause.** The simulation keeps ticking; only the player's input stops. Real pause was left open on purpose: it touches the simulation and co-op.
- **Not done yet:** the gamepad cannot open or navigate the menu.
- **State:** `PauseMenuState::show(Some(screen))` or `show(None)` is the only way to change screens. It sets `dirty`, and `sync_pause_menu` despawns and rebuilds the whole menu. Sliders read their start value from the mixer at that moment.
- **Visual:** it follows the chest window: a 2 px `BORDER_OUTER` frame, a 1 px `CHEST_INNER_BORDER`, a `CHEST_HEADER_BG` header with a `TEXT_ACCENT` title and the red `X`. Buttons use `SLOT_BG` with a `SLOT_BORDER` and turn `SLOT_HOVER_BG` with a gold border on hover. A 1 px `DIVIDER_COLOR` line separates `Volume Geral` from the category sliders.
- **New menu entry:** add a `MenuButton` variant, handle it in `on_menu_button_click`, and if it opens a screen, add a `PauseMenuScreen` variant and its `spawn_*_screen` function. Remember the `Esc` match in `toggle_pause_menu`.

## Sliders (`bevy::ui_widgets::Slider`)
- The widget is headless: it handles clicks, drags and value math, but moving the thumb is our job (`sync_volume_sliders`, on `Changed<SliderValue>`, `Changed<Hovered>` and `Changed<SliderDragState>`).
- The values shown are percent: `SliderRange::new(0.0, 100.0)`, `SliderStep(5.0)`, `SliderPrecision(0)` (whole numbers), `TrackClick::Snap`. The mixer gets `value / 100`.
- `on_volume_change` (an observer on `ValueChange<f32>`) must insert the new `SliderValue` itself: the widget does not update its own value.
- The thumb sits inside an absolute container whose `right` is the thumb width, so `left: percent(..)` never overhangs. The widget's drag math already subtracts the thumb size.

## Saved volumes (`audio.cfg`)
- **Path:** `%APPDATA%\Valefrio\audio.cfg` on Windows, `$HOME/.config/Valefrio/audio.cfg` elsewhere (`settings_path`). It belongs to the player, never to the repository or the release.
- **Format:** plain text, one `key = level` per line with two decimals, keys `master`, `music`, `ambience`, `effects`. No new crate: parsing is `split_once('=')` plus `parse::<f32>()`.
- **Loading:** `AudioMixer::load` runs when the plugin is built. A missing file, an unknown key, a non-number or a missing `=` is ignored and that level stays at 100%. Values are clamped to `0..=1`.
- **Saving:** only when `has_unsaved_changes()` is true (`set_level` marks it only when the level really changes):
  - when the menu leaves the audio screen (`sync_pause_menu`);
  - when the game closes (`save_mixer_on_exit` in `Last`, after `ExitSystems`, gated by `on_message::<AppExit>`).

  The game does not write on every drag frame. A crash in the middle of a change loses only that change.
- **Capture mode never writes the file:** `capture.rs` calls `forget_settings_file()` at `Startup`, because it sets test levels. It still loads the player's file first; only levels it does not override (today, `Som Ambiente`) show the saved value in `audio_settings.png`.
- Write errors only log a `warn!`; the game keeps running with the levels in memory.

## Checks
```powershell
cargo fmt --all
cargo clippy --workspace --all-targets --features valefrio_client/dev
cargo test --workspace
$env:VALEFRIO_CAPTURE_DIR = "screenshots"; cargo dev
```
- Look at `pause_menu.png` and `audio_settings.png`.
- The tests in `audio_mixer.rs` cover the file round trip, invalid lines and a missing file.
- A new sound is only verified by listening to it in the game at different slider levels.
- To test loading on purpose, write a temporary `audio.cfg` with `ambience = 0.30`, run capture mode, check that the slider shows 30%, then delete the file. Never leave a test file in the player's `%APPDATA%`.
