//! Visual do herói: o GLB com armadura e espada, e a animação que acompanha o movimento.
//! A posição vem da simulação (ver `arena::apply_player_moves`); aqui só se escolhe a pose.

use std::time::Duration;

use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

const HERO_MODEL: &str = "models/hero.glb";
/// O modelo tem ~3,9 unidades de altura no Blender; o herói deve ter ~1,8 m.
const HERO_SCALE: f32 = 0.46;
const POSE_BLEND: Duration = Duration::from_millis(180);

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_hero_assets).add_systems(
            Update,
            (
                build_hero_animations.run_if(not(resource_exists::<HeroAnimations>)),
                update_hero_pose.run_if(resource_exists::<HeroAnimations>),
            ),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HeroPose {
    Idle,
    Run,
    Attack,
}

impl HeroPose {
    const ALL: [HeroPose; 3] = [HeroPose::Idle, HeroPose::Run, HeroPose::Attack];

    fn clip_name(self) -> &'static str {
        match self {
            HeroPose::Idle => "idle",
            HeroPose::Run => "run",
            HeroPose::Attack => "attack",
        }
    }

    fn loops(self) -> bool {
        self != HeroPose::Attack
    }
}

/// Fica no modelo do herói. `wanted` é escrito por quem sabe se ele está andando.
#[derive(Component)]
pub struct HeroModel {
    pub wanted: HeroPose,
    current: Option<HeroPose>,
    rig: Option<Entity>,
}

#[derive(Resource)]
struct HeroAssets {
    gltf: Handle<Gltf>,
}

#[derive(Resource)]
struct HeroAnimations {
    graph: Handle<AnimationGraph>,
    nodes: HashMap<HeroPose, AnimationNodeIndex>,
}

fn load_hero_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(HeroAssets {
        gltf: asset_server.load(HERO_MODEL),
    });
}

/// Filho visual do jogador: o GLB escalado, que liga a animação quando a cena termina de carregar.
pub fn hero_model_bundle(assets: &AssetServer) -> impl Bundle {
    (
        Name::new("HeroModel"),
        HeroModel {
            wanted: HeroPose::Idle,
            current: None,
            rig: None,
        },
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(HERO_MODEL))),
        Transform::from_scale(Vec3::splat(HERO_SCALE)),
    )
}

pub fn prepare_hero_rig(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut heroes: Query<&mut HeroModel>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let hero_entity = ready.event_target();
    let Ok(mut hero) = heroes.get_mut(hero_entity) else {
        return;
    };
    for descendant in children.iter_descendants(hero_entity) {
        if players.contains(descendant) {
            hero.rig = Some(descendant);
        }
        if meshes.contains(descendant) {
            // A tocha fica colada no herói: se ele projetasse sombra, cobriria a sala inteira.
            commands.entity(descendant).insert(NotShadowCaster);
        }
    }
}

fn build_hero_animations(
    mut commands: Commands,
    assets: Res<HeroAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Some(gltf) = gltfs.get(&assets.gltf) else {
        return;
    };
    let mut graph = AnimationGraph::new();
    let mut nodes = HashMap::new();
    for pose in HeroPose::ALL {
        let Some(clip) = gltf.named_animations.get(pose.clip_name()) else {
            error!("Hero animation clip '{}' is missing", pose.clip_name());
            continue;
        };
        nodes.insert(pose, graph.add_clip(clip.clone(), 1.0, graph.root));
    }
    commands.insert_resource(HeroAnimations {
        graph: graphs.add(graph),
        nodes,
    });
}

fn update_hero_pose(
    mut commands: Commands,
    animations: Res<HeroAnimations>,
    mut heroes: Query<&mut HeroModel>,
    mut rigs: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
) {
    for mut hero in &mut heroes {
        let Some(rig) = hero.rig else {
            continue;
        };
        if hero.current == Some(hero.wanted) {
            continue;
        }
        let Ok((mut player, transitions)) = rigs.get_mut(rig) else {
            continue;
        };
        let Some(transitions) = transitions else {
            commands.entity(rig).insert((
                AnimationGraphHandle(animations.graph.clone()),
                AnimationTransitions::new(),
            ));
            continue;
        };
        let Some(&node) = animations.nodes.get(&hero.wanted) else {
            continue;
        };
        let animation = transitions.into_inner().play(&mut player, node, POSE_BLEND);
        if hero.wanted.loops() {
            animation.repeat();
        }
        hero.current = Some(hero.wanted);
    }
}
