use bevy::audio::SpatialScale;
use bevy::prelude::*;
use valefrio_sim::{ItemKind, SimulationEvent};

use crate::audio_mixer::{AudioMixer, SoundCategory};
use crate::item_fall::ItemLanded;
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet};

const EQUIP_VOLUME: f32 = 0.7;
const DROP_VOLUME: f32 = 0.6;
const HEARING_SCALE: f32 = 0.25;
const SHORT_SWORD_DROP: [&str; 2] = [
    "audio/equipment/short_sword_drop_0.ogg",
    "audio/equipment/short_sword_drop_1.ogg",
];
const GREAT_SWORD_DROP: [&str; 2] = [
    "audio/equipment/great_sword_drop_0.ogg",
    "audio/equipment/great_sword_drop_1.ogg",
];
const SHIELD_DROP: [&str; 2] = [
    "audio/equipment/shield_drop_0.ogg",
    "audio/equipment/shield_drop_1.ogg",
];
const ARMOR_DROP: [&str; 2] = [
    "audio/equipment/armor_drop_0.ogg",
    "audio/equipment/armor_drop_1.ogg",
];
const CLOTH_DROP: [&str; 2] = [
    "audio/equipment/cloth_drop_0.ogg",
    "audio/equipment/cloth_drop_1.ogg",
];
const SHORT_SWORD_EQUIP: [&str; 2] = [
    "audio/equipment/short_sword_equip_0.ogg",
    "audio/equipment/short_sword_equip_1.ogg",
];
const GREAT_SWORD_EQUIP: [&str; 2] = [
    "audio/equipment/great_sword_equip_0.ogg",
    "audio/equipment/great_sword_equip_1.ogg",
];
const SHIELD_EQUIP: [&str; 2] = [
    "audio/equipment/shield_equip_0.ogg",
    "audio/equipment/shield_equip_1.ogg",
];
const ARMOR_EQUIP: [&str; 3] = [
    "audio/equipment/armor_equip_0.ogg",
    "audio/equipment/armor_equip_1.ogg",
    "audio/equipment/armor_equip_2.ogg",
];
const CLOTH_EQUIP: [&str; 2] = [
    "audio/equipment/cloth_equip_0.ogg",
    "audio/equipment/cloth_equip_1.ogg",
];

pub struct EquipmentSoundsPlugin;

impl Plugin for EquipmentSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_equipment_sounds)
            .add_systems(FixedUpdate, play_equip_sounds.after(SimulationSet::Step))
            .add_systems(Update, play_drop_sounds);
    }
}

#[derive(Resource)]
struct EquipmentSounds {
    equip: SoundsByItem,
    drop: SoundsByItem,
}

struct SoundsByItem {
    short_sword: Vec<Handle<AudioSource>>,
    great_sword: Vec<Handle<AudioSource>>,
    shield: Vec<Handle<AudioSource>>,
    armor: Vec<Handle<AudioSource>>,
    cloth: Vec<Handle<AudioSource>>,
}

impl SoundsByItem {
    fn for_item(&self, kind: ItemKind) -> &[Handle<AudioSource>] {
        match kind {
            ItemKind::ShortSword => &self.short_sword,
            ItemKind::GreatSword => &self.great_sword,
            ItemKind::CrackedShield => &self.shield,
            ItemKind::RustyTorso
            | ItemKind::RustyShoulders
            | ItemKind::RustyGloves
            | ItemKind::RustyBoots => &self.armor,
            ItemKind::OldPants => &self.cloth,
        }
    }
}

fn load_equipment_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    let load_all = |paths: &[&'static str]| -> Vec<Handle<AudioSource>> {
        paths.iter().map(|path| asset_server.load(*path)).collect()
    };
    commands.insert_resource(EquipmentSounds {
        equip: SoundsByItem {
            short_sword: load_all(&SHORT_SWORD_EQUIP),
            great_sword: load_all(&GREAT_SWORD_EQUIP),
            shield: load_all(&SHIELD_EQUIP),
            armor: load_all(&ARMOR_EQUIP),
            cloth: load_all(&CLOTH_EQUIP),
        },
        drop: SoundsByItem {
            short_sword: load_all(&SHORT_SWORD_DROP),
            great_sword: load_all(&GREAT_SWORD_DROP),
            shield: load_all(&SHIELD_DROP),
            armor: load_all(&ARMOR_DROP),
            cloth: load_all(&CLOTH_DROP),
        },
    });
}

fn play_equip_sounds(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    mixer: Res<AudioMixer>,
    sounds: Res<EquipmentSounds>,
    mut equip_cycle: Local<usize>,
) {
    for SimulationOutput(event) in outputs.read() {
        let (SimulationEvent::ItemEquipped { item, .. }
        | SimulationEvent::ItemPickedUp { item, .. }) = *event
        else {
            continue;
        };
        let variants = sounds.equip.for_item(item.kind);
        *equip_cycle += 1;
        commands.spawn((
            Name::new("EquipSound"),
            mixer.mixed_sound(
                variants[*equip_cycle % variants.len()].clone(),
                SoundCategory::Effects,
                EQUIP_VOLUME,
                PlaybackSettings::DESPAWN,
            ),
        ));
    }
}

fn play_drop_sounds(
    mut commands: Commands,
    mut landings: MessageReader<ItemLanded>,
    mixer: Res<AudioMixer>,
    sounds: Res<EquipmentSounds>,
    mut drop_cycle: Local<usize>,
) {
    for landing in landings.read() {
        let variants = sounds.drop.for_item(landing.kind);
        *drop_cycle += 1;
        commands.spawn((
            Name::new("ItemDropSound"),
            SessionEntity,
            mixer.mixed_sound(
                variants[*drop_cycle % variants.len()].clone(),
                SoundCategory::Effects,
                DROP_VOLUME,
                PlaybackSettings::DESPAWN
                    .with_spatial(true)
                    .with_spatial_scale(SpatialScale::new(HEARING_SCALE)),
            ),
            Transform::from_translation(landing.position),
        ));
    }
}
