use bevy::prelude::*;
use valefrio_sim::{
    CreatureAction, CreatureId, CreatureKind, ItemInstanceId, ItemKind, SimulationEvent,
};

use crate::creatures::CreatureModel;
use crate::session::SessionEntity;
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};

const HELD_WEAPON_NODES: [&str; 2] = ["ShortSword", "BrokenShield"];
const DROPPED_SWORD_TURN: f32 = 0.6;
const DROPPED_SHIELD_TURN: f32 = -0.9;
const WEAPONS_LEAVE_HANDS_TICKS: u32 = 37;

pub struct DroppedWeaponsPlugin;

impl Plugin for DroppedWeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                start_disarm,
                drop_weapons,
                restore_weapons,
                hide_weapons_of_the_dead,
            )
                .chain()
                .after(SimulationSet::Step),
        );
    }
}

#[derive(Component)]
pub struct DroppedWeapon {
    pub owner: CreatureId,
    pub item: ItemInstanceId,
}

#[derive(Component)]
struct PendingWeaponDrop {
    creature_id: CreatureId,
    ticks_left: u32,
}

fn start_disarm(mut commands: Commands, mut outputs: MessageReader<SimulationOutput>) {
    for SimulationOutput(event) in outputs.read() {
        if let SimulationEvent::CreatureActionChanged {
            creature_id,
            action: CreatureAction::Disarm,
        } = *event
        {
            commands.spawn((
                PendingWeaponDrop {
                    creature_id,
                    ticks_left: WEAPONS_LEAVE_HANDS_TICKS,
                },
                SessionEntity,
            ));
        }
    }
}

fn drop_weapons(
    mut commands: Commands,
    mut pending: Query<(Entity, &mut PendingWeaponDrop)>,
    asset_server: Res<AssetServer>,
    simulation: Res<SimulationWorld>,
    creatures: Query<(Entity, &CreatureModel)>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (drop_entity, mut drop) in &mut pending {
        drop.ticks_left = drop.ticks_left.saturating_sub(1);
        if drop.ticks_left > 0 {
            continue;
        }
        commands.entity(drop_entity).despawn();
        let creature_id = drop.creature_id;
        let Some(creature) = simulation.0.creature(creature_id) else {
            continue;
        };
        for (entity, model) in &creatures {
            if model.id == creature_id && model.kind == CreatureKind::Deserter {
                set_held_weapons(&mut commands, entity, &children, &names, false);
            }
        }
        let Some(fallen) = simulation
            .0
            .fighter(creature_id)
            .and_then(|fighter| fighter.dropped_weapons)
        else {
            continue;
        };
        for ground_item in fallen {
            let Some(model) = dropped_model(ground_item.item.kind) else {
                continue;
            };
            let yaw = creature.facing.x.atan2(creature.facing.z) + model.1;
            let point = ground_item.position;
            commands.spawn((
                Name::new("DroppedWeapon"),
                DroppedWeapon {
                    owner: creature_id,
                    item: ground_item.item.id,
                },
                SessionEntity,
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model.0))),
                Transform::from_translation(Vec3::new(point.x, 0.0, point.z))
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
    }
}

fn dropped_model(kind: ItemKind) -> Option<(&'static str, f32)> {
    match kind {
        ItemKind::ShortSword => Some(("models/items/short_sword.glb", DROPPED_SWORD_TURN)),
        ItemKind::CrackedShield => Some(("models/items/cracked_shield.glb", DROPPED_SHIELD_TURN)),
        _ => None,
    }
}

fn hide_weapons_of_the_dead(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    creatures: Query<(Entity, &CreatureModel)>,
    pending: Query<(Entity, &PendingWeaponDrop)>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for SimulationOutput(event) in outputs.read() {
        let SimulationEvent::CreatureDied { creature_id, .. } = *event else {
            continue;
        };
        for (entity, drop) in &pending {
            if drop.creature_id == creature_id {
                commands.entity(entity).despawn();
            }
        }
        for (entity, model) in &creatures {
            if model.id == creature_id && model.kind == CreatureKind::Deserter {
                set_held_weapons(&mut commands, entity, &children, &names, false);
            }
        }
    }
}

fn restore_weapons(
    mut commands: Commands,
    mut outputs: MessageReader<SimulationOutput>,
    simulation: Res<SimulationWorld>,
    creatures: Query<(Entity, &CreatureModel)>,
    children: Query<&Children>,
    names: Query<&Name>,
    dropped: Query<(Entity, &DroppedWeapon)>,
) {
    for SimulationOutput(event) in outputs.read() {
        if matches!(event, SimulationEvent::PlayerRespawned { .. }) {
            for (entity, model) in &creatures {
                let armed = simulation
                    .0
                    .fighter(model.id)
                    .is_some_and(|fighter| !fighter.desperate);
                if !armed {
                    continue;
                }
                set_held_weapons(&mut commands, entity, &children, &names, true);
                for (weapon, owner) in &dropped {
                    if owner.owner == model.id {
                        commands.entity(weapon).despawn();
                    }
                }
            }
        }
    }
}

fn set_held_weapons(
    commands: &mut Commands,
    creature: Entity,
    children: &Query<&Children>,
    names: &Query<&Name>,
    shown: bool,
) {
    let visibility = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for descendant in children.iter_descendants(creature) {
        if names
            .get(descendant)
            .is_ok_and(|name| HELD_WEAPON_NODES.contains(&name.as_str()))
        {
            commands.entity(descendant).insert(visibility);
        }
    }
}
