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
| `src/ambience.rs` (`AmbiencePlugin`) | Ambience: the dungeon air and torch loops, and random spatial details (drips, pebbles) around the hero |
| `src/deserter_sounds.rs` (`DeserterSoundsPlugin`) | Every deserter sound, positional: strike, panting, scream, weapons drop, lunge grunt, bite growl, bite; voices cut on flinch or death |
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
| Footsteps (shod) | `audio/footsteps/boot_stone_step_0..7.ogg` (Freesound 521590, 813622, with stone-room reverb), `wood_step_0..4.ogg` (Kenney `footstep_wood_000..004`) | Foot contact frames of `walk`, `unarmed_walk`, `run`, `unarmed_run`, chosen by the surface under the hero | 0.3 walking, 0.45 running | Freesound (CC0), Kenney Impact Sounds |
| Barefoot footsteps | `audio/footsteps/barefoot_stone_step_0..7.ogg`, `barefoot_wood_step_0..4.ogg` | Same frames as the shod steps, when nothing is in `EquipmentSlot::Feet` | shod volume x `BAREFOOT_VOLUME_SCALE` 1.0 (the recordings are already about 5 dB softer) | Freesound 245938, 272287 (stone, with stone-room reverb), 635054 (wood), CC0, cut by `tools/cut_sounds.py` |
| Lurker crawl steps | `audio/creatures/lurker_crawl_step_0..4.ogg` (palm slap pitched 0.6x + claw click) | `crawl` frames 0, 10, 20, 30; hidden creature every 0.25 / 0.6 m, audible only for `UNSEEN_STEPS_AUDIBLE_SECONDS` (12 s, the user cut the prowl's 20 s of steps by 40%) with a linear fade to silence over the last `UNSEEN_STEPS_FADE_SECONDS` (6 s); spatial | `CRAWL_STEP_VOLUME` 0.6 | Freesound 260824, 406662 (CC0) |
| Lurker dash steps | `audio/creatures/lurker_dash_step_0..3.ogg` (dog claws skittering 0.8x + low slap) | `dash` frames 1, 8, 13; spatial | `DASH_STEP_VOLUME` 0.7 | Freesound 208654, 260824 (CC0) |
| Lurker reveal sting | `audio/creatures/lurker_reveal_0.ogg` | The first `CreatureAppeared { hidden: false }` of the session (the crossing), not spatial | `REVEAL_VOLUME` 0.35 | YouTube "Scary Sound Effects" (Nicole Worrall), royalty free per the user; screen recording in `tools/sound_sources/screen_recordings/` |
| Hero panting | `audio/hero/panting_0.ogg` (5 s) | `StaminaChanged` turning `exhausted` on, not spatial | `PANTING_VOLUME` 0.28 | Freesound 395563 (CC0) |
| Dungeon air (ambience) | `audio/ambience/dungeon_air_loop.ogg` (48 s loop) | From startup, looped, not spatial | `DUNGEON_AIR_VOLUME` 0.38 | Freesound 530161 + 454356 under it (CC0) |
| Torch crackle (ambience) | `audio/ambience/torch_loop.ogg` (30 s loop) | From startup, looped, not spatial (the torch is on the hero) | `TORCH_VOLUME` 0.09 | Freesound 519520 (CC0) |
| Drips and pebbles (ambience) | `audio/ambience/drip_0..5.ogg`, `pebbles_0..2.ogg` | Every 8 to 25 s (first after 5 s), 70% drip / 30% pebbles, at a random point 4 to 10 m from the hero and 0.5 to 2.5 m high, playback speed 0.9 to 1.1, spatial | `DRIP_VOLUME` 0.33, `PEBBLE_VOLUME` 0.38 | Freesound 177958; 569746, 521956, 567251 low-passed (CC0) |
| Great sword swing | `audio/weapons/great_sword_swing.ogg` | Frame 17 of `attack`, when `PlayerAttacked { weapon: GreatSword }` started it | `WEAPON_SWING_VOLUME` 0.6 | Generated by `tools/build_sounds.py` |
| Short sword swing | the same file at speed 1.2 (`SHORT_SWORD_SWING_SPEED`), lighter | Frame 16 of `sword_attack`, when `PlayerAttacked { weapon: ShortSword }` started it | `WEAPON_SWING_VOLUME` 0.6 | Generated by `tools/build_sounds.py` |
| Deserter panting | `audio/creatures/deserter_panting_0.ogg` (3 s, the same recording from 5.85 s, pitched 0.8 so it is rougher and does not sound like the hero) | `CreatureActionChanged { action: Winded }`, spatial at the deserter's head (`STRIKE_HEARING_SCALE`); despawned when he flinches or dies | `DESERTER_PANTING_VOLUME` 0.75 | Freesound 395563 (CC0) |
| Deserter scream | `audio/creatures/deserter_scream_0.ogg` (2.3 s, pitched 0.9) | `CreatureActionChanged { action: Disarm }`, spatial at his head; cut on flinch or death | `SCREAM_VOLUME` 0.7 | Freesound 435651 (CC0, HQ preview) |
| Deserter weapons drop | `audio/weapons/deserter_weapons_drop_0.ogg` (blade on concrete + planks pitched 0.85, 70 ms later, at 0.6) | When `dropped_weapons.rs` spawns the floor models (`Added<DroppedWeapon>`), spatial at the floor | `WEAPONS_DROP_VOLUME` 0.55 | Freesound 434332, 478238 (CC0, HQ previews) |
| Deserter lunge grunt | `audio/creatures/deserter_lunge_0.ogg` (pitched 0.85) | `CreatureActionChanged { action: Lunge }`, spatial | `LUNGE_VOLUME` 0.33 | Freesound 517848 (CC0, HQ preview) |
| Deserter bite growl | `audio/creatures/deserter_bite_growl_0.ogg` (1.6 s, pitched 0.9) | `CreatureActionChanged { action: Grab }`, spatial; cut on flinch or death | `BITE_GROWL_VOLUME` 0.5 | Freesound 467701 (CC0, HQ preview) |
| Deserter bite | `audio/creatures/deserter_bite_0.ogg` (flesh crunch, pitched 0.9) | `PlayerBitten` (end of the grab, with the damage), spatial | `BITE_VOLUME` 1.0 | Freesound 155973 (CC0, HQ preview) |
| Shove | `audio/weapons/shield_block.ogg` at speed 0.75 (`SHOVE_THUD_VOLUME` 0.8) + `deserter_lunge_0.ogg` at speed 0.8 | `PlayerShoved`, spatial at the deserter (chest and head); cuts his bite growl first | 0.8 / 0.33 | the files above |
| Deserter pain | `creatures/deserter_hurt_*`: the three Kodack "Male Grunts" takes at 0.8x, loudness matched | `CreatureDamaged` with health left, voice at the head; skipped in the tick of `Disarm` (the scream says it) and on death (the death rasp) | 0.72 (-22 dB in game) | Freesound CC0 |
| Deserter death | `creatures/deserter_death_0.ogg`: tonsil5 "Zombie Death 1" at 0.85x, with the rasp of rezidentevil "dying monster" (1.6-4.6 s, 0.85x, 0.55 gain, 0.35 s later) | `CreatureDied`, voice at the head; cuts his other voices | 0.38 (-21 dB in game) | Freesound CC0 |
| Shield block | `audio/weapons/shield_block.ogg` | `PlayerBlocked`, not spatial | `SHIELD_BLOCK_VOLUME` 0.9 | Generated by `tools/build_sounds.py` |
| Guard break | `audio/weapons/shield_guard_break.ogg` | `PlayerGuardBroken`, not spatial | `GUARD_BREAK_VOLUME` 1.0 | Generated by `tools/build_sounds.py` |

Licenses: `assets/audio/KENNEY_RPG_AUDIO_LICENSE.txt`, `assets/audio/KENNEY_IMPACT_SOUNDS_LICENSE.txt`, and every file listed in `CREDITS.md`. When adding a sound from a pack, copy only the files used into `assets/audio/<area>/` with a descriptive name and record the original name in `CREDITS.md`. Never leave a whole pack or its `.zip` inside `assets/`: everything there ships to players.

## Sounds tied to animation frames
- A sound that belongs to a body movement (a foot touching the ground, a blade cutting the air) is fired by an **animation event**, not by a timer or by the simulation event. It then stays in sync with the clip, its speed and blending.
- `hero.rs::build_hero_animations` calls `hero_sounds::add_hero_sound_events(clip_name, clip)` once per clip name, on the hero's own copy of the clip (see `bevy-020-notes`, "Animation events"), when the hero animations are built; the build waits until every clip of `hero.glb` is in `Assets<AnimationClip>`.
- The frames are counted at **24 per second** (`HERO_CLIP_FRAMES_PER_SECOND`), the rate Blender uses when it imports `hero.glb`. `frame / 24` is the time in seconds inside the clip.
- **Weapon swing:** `WEAPON_SWING_FRAMES` gives each attack clip its frame: `attack` 17, `sword_attack` 16 (the right hand's peak speed in `tools/measure_hero_timing.py`). On `attack`, The hand only starts its fast arc at frame 17 (peak speed at frames 20 and 26). Frames 0 to 16 are the wind-up, so a sound at the start of the 110-tick attack would play before the blade moves.
- **Which weapon:** `PlayerAttacked` carries `weapon: ItemKind`, and `remember_attacking_weapon` loads that weapon's sound into `AttackingWeapon`. `play_weapon_swing` (an observer on `WeaponSwing`) plays it. To give a new weapon its own swing, add a match arm in `weapon_swing_sound`; a weapon without an arm swings in silence. A new weapon with a different attack clip needs its own entry in `WEAPON_SWING_FRAMES` too; `weapon_swing_sound` also returns the playback speed.
- **Footsteps:** `FOOTSTEP_TIMINGS` lists each locomotion clip with the two frames where a foot lands (`walk` 9 and 26, `unarmed_walk` 9 and 25, `sword_walk` 9 and 22, `run` 5 and 13, `unarmed_run` 7 and 16, `sword_run` 6 and 15) and its volume. They use `add_event_fn` so the step only sounds when the clip's blend weight is at least `MIN_FOOTSTEP_CLIP_WEIGHT` (0.5). Without that check, a clip fading out during the 180 ms pose blend adds an extra step.
- **Variation:** `play_footstep` cycles the five stone steps and four playback speeds (0.94 to 1.05) with a counter, so two consecutive steps never repeat the same file. No random crate is needed.
- **Measuring new frames:** run `tools/measure_hero_timing.py` (command in `AGENTS.md`).
  - **Footsteps:** a foot touches the ground on the first frame where its height reaches the bottom of its curve.
  - **Swing:** the blade cuts the air where the right-hand speed rises toward its highest values.
  - After a new Mixamo animation, measure again and update the constants. The clip names must match `HeroClip::name()`.

## Footsteps by surface
- **The floor is world data, so it lives in the simulation:** `valefrio_sim::SurfaceKind` (`Stone` by default, `Wood`) and `SurfacePatch` (an axis-aligned rectangle with a kind). `Simulation::surface_at(position)` returns the kind of the most recently added patch that contains the position (edges included), or `Stone` where no patch covers it. `surface_patches()` and `spawn_surface_patch()` expose and add patches. Tests are in `crates/valefrio_sim/tests/surfaces.rs`.
- **Test room:** `Simulation::default()` adds one wooden patch from (2.5, −0.5) to (5.5, 2.5), right of the start and clear of the chest and pillars. Capture mode runs onto it, so its first steps are stone and the last ones wood. It leaves `Simulation::default()` together with the test chest when dungeon generation exists; the generator will add patches (or replace them with its own floor data behind the same `surface_at`).
- **Drawing:** `arena.rs::spawn_surface_patch` draws each patch from the simulation: wood as 0.3 m planks in two alternating browns, stone as one slab.
- **Sound:** `play_footstep` asks `surface_at(player position)` and whether `EquipmentSlot::Feet` holds anything when the animation event fires, and plays the variants for that `(SurfaceKind, Footwear)` pair (`footstep_sound_paths`). Barefoot steps use the same base volume (`BAREFOOT_VOLUME_SCALE` 1.0): their recordings are already softer. A new surface needs both a shod and a barefoot set. The same counter cycles files and playback speeds on every surface.
- **Adding a surface** (for example dirt, water or metal grates for the sewers and furnaces):
  1. add the `SurfaceKind` variant and a surface test;
  2. add its sounds to `assets/audio/footsteps/` and `CREDITS.md`, and their paths in `footstep_sound_paths`;
  3. add it to `SURFACES_WITH_FOOTSTEPS`;
  4. add its look in `spawn_surface_patch`.

  The Impact Sounds pack in `tools/.cache/kenney/` also has `footstep_grass`, `footstep_snow` and `footstep_carpet`. It has no water or metal steps.

## Weapon impacts (planned, not implemented)
The user wants the sword to sound different when it hits an enemy's body, wood, a wall or a hard surface. Nothing exists yet because no attack hits anything: deciding what the blade touches is a combat rule that arrives with the combat prototype. When that work starts:
- **Simulation:** it decides the hit and emits something like `AttackLanded { weapon: ItemKind, material: ImpactMaterial, position }`, with a test per rule. `ImpactMaterial` would be at least `Flesh`, `Wood`, `Stone` and `Metal`. Enemies carry their material, and walls and props theirs, the same way `SurfaceKind` does for floors. The decision of what counts as each material is the users'.
- **Client:** a table `impact_sound(weapon, material)` next to `weapon_swing_sound`, played on `AttackLanded` itself (the moment of contact), not on the `WeaponSwing` animation frame. A heavy weapon can keep its swing sound and add the impact on top.
- **Candidate sounds** (Kenney Impact Sounds, already downloaded in `tools/.cache/kenney/`, five variants each):
  - enemy body: `impactPunch_heavy` or `impactSoft_heavy`;
  - wood: `impactWood_heavy`;
  - stone wall: `impactMining`;
  - metal or hard surface: `impactMetal_heavy` or `impactPlate_heavy`.

## Recorded sounds (`tools/cut_sounds.py`)
- **Where sounds come from:** Kenney first (CC0, already in `tools/.cache/kenney/`). When Kenney has nothing that fits (barefoot steps, a creature), Freesound with the CC0 filter (CC-BY is acceptable with a credit line; never NC, the game is sold). Downloading the originals needs a logged-in account: the user signs in and saves the files, since the browser's save dialog is theirs. Without a login, the HQ preview of a CC0 sound downloads directly (`https://cdn.freesound.org/previews/<id/1000>/<id>_<user id>-hq.mp3`, the link is in the sound page) and is good enough for the prototype; ask the user before downloading. The `tools/.cache/kenney/` folder is not in the repository: on a new machine, download the Kenney packs again from kenney.nl.
- Keep each original untouched in `tools/sound_sources/freesound/` (shipped never: `tools/` is in `.releaseignore`), with the Freesound id in the file name, and credit it in `CREDITS.md` with the id.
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
| Hero pain grunt (`hurt_*`, unfa, matched to the same loudness) / bite cry (`bitten_*`, the longest unfa grunts) / death (Replix, pitched 0.95) | -21 / -21 / -19 dB | 10 to 12 dB louder: getting hurt must be heard over the fight. All three pass through `in_stone_room` |
| Deserter panting (close; quieter further away) | -26 dB | 5 dB louder: it tells the player to strike now |
| Deserter scream | -20 dB | 11 dB louder: the change of phase must be heard |
| Deserter weapons drop / lunge grunt | -22 / -21 dB | 9 to 10 dB louder |
| Deserter bite growl / bite | -23 / -23 dB | 8 dB louder (the bite file is peaky; it cannot go higher without clipping) |
| Lurker crawl / dash steps (within 4 m; quieter further away) | -24 dB | 7 dB louder: the threat must cut through |
| Lurker reveal sting | -21 dB | 10 dB louder, once |
| Great sword swing | -21 dB | 10 dB louder |
| Chest rattle, lid, lock drop | -23 to -22 dB | 8 dB louder (close to the player, a big object) |
| Loot bag | -28 dB | 3 dB louder |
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
