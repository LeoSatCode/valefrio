use bevy::animation::AnimationEvent;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use valefrio_sim::{
    EquipmentSlot, GREAT_SWORD_HEAVY_SWING, ItemKind, SHORT_SWORD_HEAVY_SWING, SimulationEvent,
    Striker, SurfaceKind, TICK_SECONDS, WeaponSwing as SimulatedSwing,
};

use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};
use crate::weapon_hit_sounds::{SWING_LEAD_SECONDS, SwingWhoosh, whoosh_settings};

const HERO_CLIP_FRAMES_PER_SECOND: f32 = 24.0;
const WEAPON_SWING_FRAMES: [(&str, f32); 2] = [("attack", 17.0), ("sword_attack", 16.0)];
const HEAVY_WEAPON_SWINGS: [(&str, SimulatedSwing); 2] = [
    ("heavy_attack", GREAT_SWORD_HEAVY_SWING),
    ("sword_heavy_attack", SHORT_SWORD_HEAVY_SWING),
];
const WEAPON_SWING_VOLUME: f32 = 0.3;
const HEAVY_WEAPON_SWING_VOLUME: f32 = 0.42;
const HEAVY_WEAPON_SWING_PITCH: f32 = 0.82;
const PANTING_SOUND: &str = "audio/hero/panting_0.ogg";
const PANTING_VOLUME: f32 = 0.28;
const GREAT_SWORD_SWING_SOUND: &str = "audio/weapons/great_sword_swing.ogg";
const GREAT_SWORD_SWING_SPEED: f32 = 1.0;
const SHORT_SWORD_SWING_SPEED: f32 = 1.2;
const SURFACES_WITH_FOOTSTEPS: [SurfaceKind; 3] =
    [SurfaceKind::Stone, SurfaceKind::Wood, SurfaceKind::Dirt];
const STONE_FOOTSTEP_SOUNDS: [&str; 8] = [
    "audio/footsteps/boot_stone_step_0.ogg",
    "audio/footsteps/boot_stone_step_1.ogg",
    "audio/footsteps/boot_stone_step_2.ogg",
    "audio/footsteps/boot_stone_step_3.ogg",
    "audio/footsteps/boot_stone_step_4.ogg",
    "audio/footsteps/boot_stone_step_5.ogg",
    "audio/footsteps/boot_stone_step_6.ogg",
    "audio/footsteps/boot_stone_step_7.ogg",
];
const WOOD_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/wood_step_0.ogg",
    "audio/footsteps/wood_step_1.ogg",
    "audio/footsteps/wood_step_2.ogg",
    "audio/footsteps/wood_step_3.ogg",
    "audio/footsteps/wood_step_4.ogg",
];
const DIRT_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/boot_dirt_step_0.ogg",
    "audio/footsteps/boot_dirt_step_1.ogg",
    "audio/footsteps/boot_dirt_step_2.ogg",
    "audio/footsteps/boot_dirt_step_3.ogg",
    "audio/footsteps/boot_dirt_step_4.ogg",
];
const BAREFOOT_STONE_FOOTSTEP_SOUNDS: [&str; 8] = [
    "audio/footsteps/barefoot_stone_step_0.ogg",
    "audio/footsteps/barefoot_stone_step_1.ogg",
    "audio/footsteps/barefoot_stone_step_2.ogg",
    "audio/footsteps/barefoot_stone_step_3.ogg",
    "audio/footsteps/barefoot_stone_step_4.ogg",
    "audio/footsteps/barefoot_stone_step_5.ogg",
    "audio/footsteps/barefoot_stone_step_6.ogg",
    "audio/footsteps/barefoot_stone_step_7.ogg",
];
const BAREFOOT_WOOD_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/barefoot_wood_step_0.ogg",
    "audio/footsteps/barefoot_wood_step_1.ogg",
    "audio/footsteps/barefoot_wood_step_2.ogg",
    "audio/footsteps/barefoot_wood_step_3.ogg",
    "audio/footsteps/barefoot_wood_step_4.ogg",
];
const BAREFOOT_DIRT_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/barefoot_dirt_step_0.ogg",
    "audio/footsteps/barefoot_dirt_step_1.ogg",
    "audio/footsteps/barefoot_dirt_step_2.ogg",
    "audio/footsteps/barefoot_dirt_step_3.ogg",
    "audio/footsteps/barefoot_dirt_step_4.ogg",
];
const BAREFOOT_VOLUME_SCALE: f32 = 1.0;
const FOOTSTEP_PLAYBACK_SPEEDS: [f32; 4] = [1.0, 0.94, 1.05, 0.97];
const WALK_FOOTSTEP_VOLUME: f32 = 0.3;
const RUN_FOOTSTEP_VOLUME: f32 = 0.45;
const MIN_FOOTSTEP_CLIP_WEIGHT: f32 = 0.5;
const FOOTSTEP_TIMINGS: [FootstepTiming; 12] = [
    FootstepTiming {
        clip: "walk",
        contact_frames: [9.0, 26.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_walk",
        contact_frames: [9.0, 25.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "run",
        contact_frames: [5.0, 13.0],
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_walk",
        contact_frames: [9.0, 22.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_run",
        contact_frames: [6.0, 15.0],
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_run",
        contact_frames: [7.0, 16.0],
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_walk_back",
        contact_frames: [12.0, 26.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_strafe_left",
        contact_frames: [7.0, 19.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_strafe_right",
        contact_frames: [7.0, 16.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_walk_back",
        contact_frames: [11.0, 26.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_strafe_left",
        contact_frames: [13.0, 20.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_strafe_right",
        contact_frames: [7.0, 25.0],
        volume: WALK_FOOTSTEP_VOLUME,
    },
];

pub struct HeroSoundsPlugin;

impl Plugin for HeroSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AttackingWeapon>()
            .init_resource::<FootstepCycle>()
            .add_systems(Startup, load_footstep_sounds)
            .add_systems(Update, (remember_attacking_weapon, pant_when_exhausted))
            .add_observer(play_weapon_swing)
            .add_observer(play_footstep);
    }
}

#[derive(AnimationEvent, Clone)]
struct WeaponSwing;

#[derive(Resource, Default)]
struct AttackingWeapon {
    swing_sound: Option<(Handle<AudioSource>, f32, f32)>,
}

struct FootstepTiming {
    clip: &'static str,
    contact_frames: [f32; 2],
    volume: f32,
}

#[derive(Event, Clone, Copy)]
struct Footstep {
    volume: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Footwear {
    Shod,
    Barefoot,
}

impl Footwear {
    const ALL: [Self; 2] = [Self::Shod, Self::Barefoot];
}

#[derive(Resource)]
struct FootstepSounds(HashMap<(SurfaceKind, Footwear), Vec<Handle<AudioSource>>>);

#[derive(Resource, Default)]
struct FootstepCycle(usize);

pub fn add_hero_sound_events(clip_name: &str, clip: &mut AnimationClip) {
    if let Some(&(_, frame)) = WEAPON_SWING_FRAMES
        .iter()
        .find(|(clip, _)| *clip == clip_name)
    {
        clip.add_event(
            (clip_seconds(frame) - SWING_LEAD_SECONDS).max(0.0),
            WeaponSwing,
        );
    }
    if let Some(&(_, swing)) = HEAVY_WEAPON_SWINGS
        .iter()
        .find(|(clip, _)| *clip == clip_name)
    {
        let swing_seconds = swing.duration_ticks as f32 * TICK_SECONDS;
        let clip_speed = clip.duration() / swing_seconds;
        let strike_seconds =
            clip.duration() * swing.strike_tick as f32 / swing.duration_ticks as f32;
        clip.add_event(
            (strike_seconds - SWING_LEAD_SECONDS * clip_speed).max(0.0),
            WeaponSwing,
        );
    }
    let Some(timing) = FOOTSTEP_TIMINGS
        .iter()
        .find(|timing| timing.clip == clip_name)
    else {
        return;
    };
    let footstep = Footstep {
        volume: timing.volume,
    };
    for frame in timing.contact_frames {
        clip.add_event_fn(
            clip_seconds(frame),
            move |commands, _player, _time, weight| {
                if weight >= MIN_FOOTSTEP_CLIP_WEIGHT {
                    commands.trigger(footstep);
                }
            },
        );
    }
}

fn clip_seconds(frame: f32) -> f32 {
    frame / HERO_CLIP_FRAMES_PER_SECOND
}

fn weapon_swing_sound(weapon: ItemKind) -> Option<(&'static str, f32)> {
    match weapon {
        ItemKind::GreatSword => Some((GREAT_SWORD_SWING_SOUND, GREAT_SWORD_SWING_SPEED)),
        ItemKind::ShortSword => Some((GREAT_SWORD_SWING_SOUND, SHORT_SWORD_SWING_SPEED)),
        ItemKind::RustyTorso
        | ItemKind::RustyShoulders
        | ItemKind::RustyGloves
        | ItemKind::OldPants
        | ItemKind::RustyBoots
        | ItemKind::CrackedShield => None,
    }
}

fn remember_attacking_weapon(
    mut outputs: MessageReader<SimulationOutput>,
    asset_server: Res<AssetServer>,
    mut attacking: ResMut<AttackingWeapon>,
) {
    for SimulationOutput(event) in outputs.read() {
        if let SimulationEvent::PlayerAttacked { weapon, heavy, .. } = *event {
            let (pitch, volume) = if heavy {
                (HEAVY_WEAPON_SWING_PITCH, HEAVY_WEAPON_SWING_VOLUME)
            } else {
                (1.0, WEAPON_SWING_VOLUME)
            };
            attacking.swing_sound = weapon_swing_sound(weapon)
                .map(|(path, speed)| (asset_server.load(path), speed * pitch, volume));
        }
    }
}

fn play_weapon_swing(
    _swing: On<WeaponSwing>,
    attacking: Res<AttackingWeapon>,
    mixer: Res<AudioMixer>,
    mut commands: Commands,
) {
    let Some((sound, speed, volume)) = &attacking.swing_sound else {
        return;
    };
    commands.spawn((
        SwingWhoosh(Striker::Player),
        mixer.mixed_sound(
            sound.clone(),
            SoundCategory::Effects,
            *volume,
            whoosh_settings(PlaybackSettings::DESPAWN.with_speed(*speed)),
        ),
    ));
}

fn footstep_sound_paths(surface: SurfaceKind, footwear: Footwear) -> &'static [&'static str] {
    match (surface, footwear) {
        (SurfaceKind::Stone, Footwear::Shod) => &STONE_FOOTSTEP_SOUNDS,
        (SurfaceKind::Wood, Footwear::Shod) => &WOOD_FOOTSTEP_SOUNDS,
        (SurfaceKind::Dirt, Footwear::Shod) => &DIRT_FOOTSTEP_SOUNDS,
        (SurfaceKind::Stone, Footwear::Barefoot) => &BAREFOOT_STONE_FOOTSTEP_SOUNDS,
        (SurfaceKind::Wood, Footwear::Barefoot) => &BAREFOOT_WOOD_FOOTSTEP_SOUNDS,
        (SurfaceKind::Dirt, Footwear::Barefoot) => &BAREFOOT_DIRT_FOOTSTEP_SOUNDS,
    }
}

fn load_footstep_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(FootstepSounds(
        SURFACES_WITH_FOOTSTEPS
            .into_iter()
            .flat_map(|surface| Footwear::ALL.map(|footwear| (surface, footwear)))
            .map(|key| {
                let sounds = footstep_sound_paths(key.0, key.1)
                    .iter()
                    .map(|path| asset_server.load(*path))
                    .collect();
                (key, sounds)
            })
            .collect(),
    ));
}

fn play_footstep(
    footstep: On<Footstep>,
    sounds: Res<FootstepSounds>,
    simulation: Res<SimulationWorld>,
    mixer: Res<AudioMixer>,
    mut cycle: ResMut<FootstepCycle>,
    mut commands: Commands,
) {
    let player = simulation.0.player();
    let surface = simulation.0.surface_at(player.position);
    let footwear = if player.loadout.equipped(EquipmentSlot::Feet).is_some() {
        Footwear::Shod
    } else {
        Footwear::Barefoot
    };
    let volume = match footwear {
        Footwear::Shod => footstep.volume,
        Footwear::Barefoot => footstep.volume * BAREFOOT_VOLUME_SCALE,
    };
    let Some(variants) = sounds
        .0
        .get(&(surface, footwear))
        .filter(|variants| !variants.is_empty())
    else {
        return;
    };
    let step = cycle.0;
    cycle.0 = cycle.0.wrapping_add(1);
    let sound = &variants[step % variants.len()];
    let speed = FOOTSTEP_PLAYBACK_SPEEDS[step % FOOTSTEP_PLAYBACK_SPEEDS.len()];
    commands.spawn(mixer.mixed_sound(
        sound.clone(),
        SoundCategory::Effects,
        volume,
        PlaybackSettings::DESPAWN.with_speed(speed),
    ));
}

fn pant_when_exhausted(
    mut outputs: MessageReader<SimulationOutput>,
    mut was_exhausted: Local<bool>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mixer: Res<AudioMixer>,
) {
    for SimulationOutput(event) in outputs.read() {
        let SimulationEvent::StaminaChanged { exhausted, .. } = *event else {
            continue;
        };
        if exhausted && !*was_exhausted {
            commands.spawn((
                Name::new("HeroPanting"),
                SessionEntity,
                mixer.mixed_sound(
                    asset_server.load(PANTING_SOUND),
                    SoundCategory::Effects,
                    PANTING_VOLUME,
                    PlaybackSettings::DESPAWN,
                ),
            ));
        }
        *was_exhausted = exhausted;
    }
}
