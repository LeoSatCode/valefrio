use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use valefrio_sim::{
    EquipmentItem, GroundVector, InteractionTarget, ItemInstanceId, ItemKind, SimulationEvent,
};

use crate::dropped_weapons::DroppedWeapon;
use crate::item_fall::ItemFall;
use crate::session::{SessionEntity, SessionSet, session_started};
use crate::simulation_bridge::{SimulationOutput, SimulationSet, SimulationWorld};
use crate::terrain::Terrain;

const PROMPT_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.92);
const PROMPT_BORDER: Color = Color::srgb(0.35, 0.28, 0.19);
const PROMPT_TEXT_COLOR: Color = Color::srgb(0.92, 0.87, 0.77);

pub struct GroundItemsPlugin;

impl Plugin for GroundItemsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (load_item_models, spawn_initial_items, setup_pickup_prompt).chain(),
        )
        .add_systems(
            Update,
            spawn_initial_items
                .in_set(SessionSet::Respawn)
                .run_if(session_started),
        )
        .add_systems(FixedUpdate, sync_ground_items.after(SimulationSet::Step))
        .add_systems(Update, update_pickup_prompt);
    }
}

#[derive(Resource)]
struct GroundItemModels(HashMap<ItemKind, Handle<WorldAsset>>);

#[derive(Component)]
struct GroundItemVisual(ItemInstanceId);

#[derive(Component)]
struct PickupPromptBanner;

#[derive(Component)]
struct PickupPromptText;

fn item_model_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::RustyTorso => "models/items/rusty_torso.glb",
        ItemKind::RustyShoulders => "models/items/rusty_shoulders.glb",
        ItemKind::RustyGloves => "models/items/rusty_gloves.glb",
        ItemKind::OldPants => "models/items/old_pants.glb",
        ItemKind::RustyBoots => "models/items/rusty_boots.glb",
        ItemKind::GreatSword => "models/items/great_sword.glb",
        ItemKind::ShortSword => "models/items/short_sword.glb",
        ItemKind::CrackedShield => "models/items/cracked_shield.glb",
    }
}

fn load_item_models(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut handles = HashMap::new();
    for kind in ItemKind::ALL {
        let handle = asset_server.load(GltfAssetLabel::Scene(0).from_asset(item_model_path(kind)));
        handles.insert(kind, handle);
    }
    commands.insert_resource(GroundItemModels(handles));
}

fn spawn_initial_items(
    mut commands: Commands,
    simulation: Res<SimulationWorld>,
    models: Res<GroundItemModels>,
    terrain: Res<Terrain>,
) {
    for ground_item in simulation.0.ground_items() {
        spawn_ground_item(
            &mut commands,
            &models,
            &terrain,
            ground_item.item,
            ground_item.position,
        );
    }
}

fn sync_ground_items(
    mut commands: Commands,
    models: Res<GroundItemModels>,
    terrain: Res<Terrain>,
    mut outputs: MessageReader<SimulationOutput>,
    visuals: Query<(Entity, &GroundItemVisual)>,
    fallen_weapons: Query<(Entity, &DroppedWeapon)>,
) {
    for SimulationOutput(event) in outputs.read() {
        match *event {
            SimulationEvent::ItemDropped {
                item,
                position,
                from,
            } => {
                let lying_there = fallen_weapons
                    .iter()
                    .find(|(_, weapon)| weapon.item == item.id);
                if let Some((entity, _)) = lying_there {
                    commands.entity(entity).remove::<DroppedWeapon>().insert((
                        Name::new(item.kind.display_name()),
                        GroundItemVisual(item.id),
                    ));
                } else if let Some(entity) =
                    spawn_ground_item(&mut commands, &models, &terrain, item, position)
                {
                    let resting = ground_item_transform(&terrain, item, position);
                    let fall = ItemFall::new(item, from, resting.translation, resting.rotation);
                    commands
                        .entity(entity)
                        .insert((fall.starting_transform(), fall));
                }
            }
            SimulationEvent::ItemPickedUp { item, .. } => {
                for (entity, visual) in &visuals {
                    if visual.0 == item.id {
                        commands.entity(entity).despawn();
                    }
                }
            }
            _ => {}
        }
    }
}

fn spawn_ground_item(
    commands: &mut Commands,
    models: &GroundItemModels,
    terrain: &Terrain,
    item: EquipmentItem,
    position: GroundVector,
) -> Option<Entity> {
    let scene = models.0.get(&item.kind)?;
    let entity = commands
        .spawn((
            Name::new(item.kind.display_name()),
            GroundItemVisual(item.id),
            SessionEntity,
            WorldAssetRoot(scene.clone()),
            ground_item_transform(terrain, item, position),
        ))
        .id();
    Some(entity)
}

fn ground_item_transform(
    terrain: &Terrain,
    item: EquipmentItem,
    position: GroundVector,
) -> Transform {
    let yaw = (item.id.0 as f32) * 1.1;
    Transform::from_translation(terrain.point_on_ground(position))
        .with_rotation(Quat::from_rotation_y(yaw))
}

fn setup_pickup_prompt(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/FiraSans-Regular.ttf");
    commands
        .spawn((
            Name::new("PickupPrompt"),
            PickupPromptBanner,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(24.0),
                left: percent(50.0),
                margin: UiRect::left(px(-140.0)),
                width: px(280.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(14.0), px(8.0)),
                border: UiRect::all(px(1.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PROMPT_BG),
            BorderColor::all(PROMPT_BORDER),
        ))
        .with_child((
            PickupPromptText,
            Text::new(""),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(PROMPT_TEXT_COLOR),
        ));
}

fn update_pickup_prompt(
    simulation: Res<SimulationWorld>,
    mut banners: Query<&mut Node, With<PickupPromptBanner>>,
    mut labels: Query<&mut Text, With<PickupPromptText>>,
) {
    let world = &simulation.0;
    let message = world.interaction_target().map(|target| match target {
        InteractionTarget::GroundItem(item) => {
            ground_item_prompt(item, world.player().inventory.is_full())
        }
        InteractionTarget::Container(id) => container_prompt(
            world
                .container(id)
                .map_or("", |container| container.kind.display_name()),
            world.open_container_id() == Some(id),
        ),
        InteractionTarget::Seat(_) => "[F] Sentar".to_string(),
        InteractionTarget::StandUp => "[F] Levantar".to_string(),
    });

    for mut node in &mut banners {
        node.display = if message.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Some(message) = message {
        for mut text in &mut labels {
            text.0 = message.clone();
        }
    }
}

fn ground_item_prompt(ground_item: valefrio_sim::GroundItem, bag_full: bool) -> String {
    if bag_full {
        format!(
            "Alforje cheio — {} (Nív. {})",
            ground_item.item.kind.display_name(),
            ground_item.item.level
        )
    } else {
        format!(
            "[F] Pegar {} (Nív. {})",
            ground_item.item.kind.display_name(),
            ground_item.item.level
        )
    }
}

fn container_prompt(name: &str, is_open: bool) -> String {
    if is_open {
        format!("[F] Fechar {name}")
    } else {
        format!("[F] Abrir {name}")
    }
}
