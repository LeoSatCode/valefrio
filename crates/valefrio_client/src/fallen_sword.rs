use bevy::prelude::*;
use valefrio_sim::{EquipmentItem, EquipmentSlot, GroundVector, ItemKind, SimulationEvent};

use crate::arena::facing_rotation;
use crate::hero::HeroModel;
use crate::item_fall::{HAND_REACH, ItemFall};
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};

const GREAT_SWORD_MODEL: &str = "models/items/great_sword.glb";
const HELD_GREAT_SWORD: &str = "GreatSword";
const SWORD_LEAVES_THE_HAND_TICKS: u32 = 90;
const HAND_AT_RELEASE: Vec3 = Vec3::new(-0.62, 0.0, -0.89);
const SWORD_RESTING_PLACE: Vec3 = Vec3::new(-0.96, 0.0, -2.1);
const SWORD_RESTING_DIRECTION: Vec3 = Vec3::new(-0.43, 0.0, -0.9);

pub struct FallenSwordPlugin;

impl Plugin for FallenSwordPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (start_sword_slip, let_the_sword_slip, return_the_sword)
                .chain()
                .after(SimulationSet::Step),
        );
    }
}

#[derive(Component)]
struct SlippingSword {
    ticks_left: u32,
}

#[derive(Component)]
struct FallenSword;

type SwordLeftovers<'w, 's> = Query<'w, 's, Entity, Or<(With<FallenSword>, With<SlippingSword>)>>;

fn wielded_great_sword(simulation: &SimulationWorld) -> Option<EquipmentItem> {
    simulation
        .0
        .player()
        .loadout
        .equipped(EquipmentSlot::Weapon)
        .filter(|item| item.kind == ItemKind::GreatSword)
}

fn start_sword_slip(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    simulation: Res<SimulationWorld>,
) {
    for SimulationOutput(event) in outputs.read() {
        if matches!(event, SimulationEvent::PlayerDied)
            && wielded_great_sword(&simulation).is_some()
        {
            commands.spawn((
                SlippingSword {
                    ticks_left: SWORD_LEAVES_THE_HAND_TICKS,
                },
                SessionEntity,
            ));
        }
    }
}

fn let_the_sword_slip(
    mut commands: Commands,
    mut slipping: Query<(Entity, &mut SlippingSword)>,
    simulation: Res<SimulationWorld>,
    asset_server: Res<AssetServer>,
    heroes: Query<Entity, With<HeroModel>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (entity, mut slip) in &mut slipping {
        slip.ticks_left = slip.ticks_left.saturating_sub(1);
        if slip.ticks_left > 0 {
            continue;
        }
        commands.entity(entity).despawn();
        let Some(sword) = wielded_great_sword(&simulation) else {
            continue;
        };
        show_held_sword(&mut commands, &heroes, &children, &names, false);
        let player = simulation.0.player();
        let turn = facing_rotation(player.facing);
        let body = Vec3::new(player.position.x, 0.0, player.position.z);
        let hand = body + turn * HAND_AT_RELEASE;
        let target = body + turn * SWORD_RESTING_PLACE;
        let resting =
            Quat::from_rotation_arc(Vec3::Z, (turn * SWORD_RESTING_DIRECTION).normalize());
        let away = (target - hand).normalize_or(Vec3::Z);
        let from = hand - away * HAND_REACH;
        let fall = ItemFall::new(sword, GroundVector::new(from.x, from.z), target, resting);
        commands.spawn((
            Name::new("FallenSword"),
            FallenSword,
            SessionEntity,
            WorldAssetRoot(
                asset_server.load(GltfAssetLabel::Scene(0).from_asset(GREAT_SWORD_MODEL)),
            ),
            fall.starting_transform(),
            fall,
        ));
    }
}

fn return_the_sword(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    simulation: Res<SimulationWorld>,
    leftovers: SwordLeftovers,
    heroes: Query<Entity, With<HeroModel>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    let respawned = outputs
        .read()
        .any(|SimulationOutput(event)| matches!(event, SimulationEvent::PlayerRespawned { .. }));
    if !respawned {
        return;
    }
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
    if wielded_great_sword(&simulation).is_some() {
        show_held_sword(&mut commands, &heroes, &children, &names, true);
    }
}

fn show_held_sword(
    commands: &mut Commands,
    heroes: &Query<Entity, With<HeroModel>>,
    children: &Query<&Children>,
    names: &Query<&Name>,
    shown: bool,
) {
    let visibility = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for hero in heroes {
        for descendant in children.iter_descendants(hero) {
            if names
                .get(descendant)
                .is_ok_and(|name| name.as_str() == HELD_GREAT_SWORD)
            {
                commands.entity(descendant).insert(visibility);
            }
        }
    }
}
