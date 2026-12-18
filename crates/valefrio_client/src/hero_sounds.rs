use bevy::animation::AnimationEvent;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use valefrio_sim::{
    EquipmentSlot, GREAT_SWORD_HEAVY_SWING, ItemKind, Loadout, SHORT_SWORD_HEAVY_SWING,
    SimulationEvent, Striker, SurfaceKind, TICK_SECONDS, WeaponSwing as SimulatedSwing,
};

use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::hero::HeroModel;
use crate::refuge_ground::{ground_vec, is_puddle_at};
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationWorld};
use crate::terrain::Terrain;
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
const WATER_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/boot_water_step_0.ogg",
    "audio/footsteps/boot_water_step_1.ogg",
    "audio/footsteps/boot_water_step_2.ogg",
    "audio/footsteps/boot_water_step_3.ogg",
    "audio/footsteps/boot_water_step_4.ogg",
];
const BAREFOOT_WATER_FOOTSTEP_SOUNDS: [&str; 5] = [
    "audio/footsteps/barefoot_water_step_0.ogg",
    "audio/footsteps/barefoot_water_step_1.ogg",
    "audio/footsteps/barefoot_water_step_2.ogg",
    "audio/footsteps/barefoot_water_step_3.ogg",
    "audio/footsteps/barefoot_water_step_4.ogg",
];
const ANKLE_TO_FOOT_CENTER: f32 = 0.55;
const BAREFOOT_VOLUME_SCALE: f32 = 1.0;
const FOOTSTEP_PLAYBACK_SPEEDS: [f32; 4] = [1.0, 0.94, 1.05, 0.97];
const WALK_FOOTSTEP_VOLUME: f32 = 0.3;
const RUN_FOOTSTEP_VOLUME: f32 = 0.45;
const MIN_FOOTSTEP_CLIP_WEIGHT: f32 = 0.5;
const FOOTSTEP_TIMINGS: [FootstepTiming; 12] = [
    FootstepTiming {
        clip: "walk",
        left_contact_frame: 9.0,
        right_contact_frame: 26.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_walk",
        left_contact_frame: 9.0,
        right_contact_frame: 25.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "run",
        left_contact_frame: 5.0,
        right_contact_frame: 13.0,
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_walk",
        left_contact_frame: 9.0,
        right_contact_frame: 22.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_run",
        left_contact_frame: 6.0,
        right_contact_frame: 15.0,
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_run",
        left_contact_frame: 7.0,
        right_contact_frame: 16.0,
        volume: RUN_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_walk_back",
        left_contact_frame: 12.0,
        right_contact_frame: 26.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_strafe_left",
        left_contact_frame: 7.0,
        right_contact_frame: 19.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "sword_strafe_right",
        left_contact_frame: 16.0,
        right_contact_frame: 7.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_walk_back",
        left_contact_frame: 11.0,
        right_contact_frame: 26.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_strafe_left",
        left_contact_frame: 13.0,
        right_contact_frame: 20.0,
        volume: WALK_FOOTSTEP_VOLUME,
    },
    FootstepTiming {
        clip: "unarmed_strafe_right",
        left_contact_frame: 7.0,
        right_contact_frame: 25.0,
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
    left_contact_frame: f32,
    right_contact_frame: f32,
    volume: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Foot {
    Left,
    Right,
}

#[derive(Event, Clone, Copy)]
pub struct Footstep {
    pub foot: Foot,
    volume: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Footwear {
    Shod,
    Barefoot,
}

impl Footwear {
    const ALL: [Self; 2] = [Self::Shod, Self::Barefoot];

    pub fn worn_by(loadout: &Loadout) -> Self {
        if loadout.equipped(EquipmentSlot::Feet).is_some() {
            Self::Shod
        } else {
            Self::Barefoot
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum FootstepMedium {
    Surface(SurfaceKind),
    Water,
}

#[derive(Resource)]
struct FootstepSounds(HashMap<(FootstepMedium, Footwear), Vec<Handle<AudioSource>>>);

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
    for (foot, frame) in [
        (Foot::Left, timing.left_contact_frame),
        (Foot::Right, timing.right_contact_frame),
    ] {
        let footstep = Footstep {
            foot,
            volume: timing.volume,
        };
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

fn footstep_sound_paths(medium: FootstepMedium, footwear: Footwear) -> &'static [&'static str] {
    match (medium, footwear) {
        (FootstepMedium::Surface(SurfaceKind::Stone), Footwear::Shod) => &STONE_FOOTSTEP_SOUNDS,
        (FootstepMedium::Surface(SurfaceKind::Wood), Footwear::Shod) => &WOOD_FOOTSTEP_SOUNDS,
        (FootstepMedium::Surface(SurfaceKind::Dirt), Footwear::Shod) => &DIRT_FOOTSTEP_SOUNDS,
        (FootstepMedium::Water, Footwear::Shod) => &WATER_FOOTSTEP_SOUNDS,
        (FootstepMedium::Surface(SurfaceKind::Stone), Footwear::Barefoot) => {
            &BAREFOOT_STONE_FOOTSTEP_SOUNDS
        }
        (FootstepMedium::Surface(SurfaceKind::Wood), Footwear::Barefoot) => {
            &BAREFOOT_WOOD_FOOTSTEP_SOUNDS
        }
        (FootstepMedium::Surface(SurfaceKind::Dirt), Footwear::Barefoot) => {
            &BAREFOOT_DIRT_FOOTSTEP_SOUNDS
        }
        (FootstepMedium::Water, Footwear::Barefoot) => &BAREFOOT_WATER_FOOTSTEP_SOUNDS,
    }
}

fn load_footstep_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let media = SURFACES_WITH_FOOTSTEPS
        .into_iter()
        .map(FootstepMedium::Surface)
        .chain([FootstepMedium::Water]);
    commands.insert_resource(FootstepSounds(
        media
            .flat_map(|medium| Footwear::ALL.map(|footwear| (medium, footwear)))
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

fn foot_bones(foot: Foot) -> (&'static str, &'static str) {
    match foot {
        Foot::Left => ("mixamorig:LeftFoot", "mixamorig:LeftToeBase"),
        Foot::Right => ("mixamorig:RightFoot", "mixamorig:RightToeBase"),
    }
}

fn foot_ground_point(
    foot: Foot,
    heroes: &Query<Entity, With<HeroModel>>,
    children: &Query<&Children>,
    bones: &Query<(&Name, &GlobalTransform)>,
) -> Option<Vec2> {
    let hero = heroes.single().ok()?;
    let (ankle_bone, toe_bone) = foot_bones(foot);
    let bone_on_ground = |wanted: &str| {
        children.iter_descendants(hero).find_map(|bone| {
            let (name, transform) = bones.get(bone).ok()?;
            (name.as_str() == wanted).then(|| transform.translation().xz())
        })
    };
    let (ankle, toe) = (bone_on_ground(ankle_bone)?, bone_on_ground(toe_bone)?);
    Some(ankle.lerp(toe, ANKLE_TO_FOOT_CENTER))
}

#[allow(clippy::too_many_arguments)]
fn play_footstep(
    footstep: On<Footstep>,
    sounds: Res<FootstepSounds>,
    simulation: Res<SimulationWorld>,
    terrain: Res<Terrain>,
    heroes: Query<Entity, With<HeroModel>>,
    children: Query<&Children>,
    bones: Query<(&Name, &GlobalTransform)>,
    mixer: Res<AudioMixer>,
    mut cycle: ResMut<FootstepCycle>,
    mut commands: Commands,
) {
    let player = simulation.0.player();
    let surface = simulation.0.surface_at(player.position);
    let foot_point = foot_ground_point(footstep.foot, &heroes, &children, &bones)
        .unwrap_or_else(|| ground_vec(player.position));
    let medium =
        if surface == SurfaceKind::Dirt && is_puddle_at(&simulation.0, &terrain, foot_point) {
            FootstepMedium::Water
        } else {
            FootstepMedium::Surface(surface)
        };
    let footwear = Footwear::worn_by(&player.loadout);
    let volume = match footwear {
        Footwear::Shod => footstep.volume,
        Footwear::Barefoot => footstep.volume * BAREFOOT_VOLUME_SCALE,
    };
    let Some(variants) = sounds
        .0
        .get(&(medium, footwear))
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
