mod common;

use valefrio_sim::{
    CHEST_HALF_EXTENTS, Collider, ContainerKind, Creature, CreatureId, CreatureKind, Gait,
    GroundVector, LURKER_BODY_RADIUS, Obstacle, PILLAR_HALF_EXTENTS, PLAYER_RADIUS, PlayerCommand,
    Simulation,
};

const PILLAR: GroundVector = GroundVector::new(4.0, -3.0);
const EPSILON: f32 = 1e-3;

fn walk(simulation: &mut Simulation, direction: GroundVector, ticks: usize) {
    for _ in 0..ticks {
        simulation.tick(&[PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        }]);
    }
}

fn place_player(simulation: &mut Simulation, position: GroundVector) {
    simulation.player_mut().position = position;
}

fn container_position(simulation: &Simulation, kind: ContainerKind) -> GroundVector {
    simulation
        .containers()
        .iter()
        .find(|container| container.kind == kind)
        .expect("the test room should have this container")
        .position
}

#[test]
fn the_test_level_pillars_are_obstacles() {
    let simulation = common::in_main_hall();

    assert_eq!(simulation.obstacles().len(), 9);
    assert!(
        simulation
            .obstacles()
            .iter()
            .any(|obstacle| obstacle.position == PILLAR)
    );
}

#[test]
fn the_player_stops_against_a_pillar() {
    let mut simulation = common::in_main_hall();
    place_player(&mut simulation, GroundVector::new(2.0, -3.0));

    walk(&mut simulation, GroundVector::new(1.0, 0.0), 120);

    let stop = PILLAR.x - PILLAR_HALF_EXTENTS.x - PLAYER_RADIUS;
    assert!((simulation.player().position.x - stop).abs() < EPSILON);
    assert!((simulation.player().position.z - PILLAR.z).abs() < EPSILON);
}

#[test]
fn the_player_slides_along_a_pillar_when_walking_diagonally() {
    let mut simulation = common::in_main_hall();
    let start = GroundVector::new(3.0, -3.4);
    place_player(&mut simulation, start);

    walk(&mut simulation, GroundVector::new(1.0, 1.0), 12);

    let position = simulation.player().position;
    let face = PILLAR.x - PILLAR_HALF_EXTENTS.x - PLAYER_RADIUS;
    assert!((position.x - face).abs() < EPSILON);
    assert!(position.z > start.z + 0.4);
}

#[test]
fn the_player_cannot_walk_through_the_chest() {
    let mut simulation = common::in_main_hall();
    let chest = simulation
        .containers()
        .iter()
        .find(|container| container.kind == ContainerKind::Chest)
        .expect("the test room should have a chest")
        .clone();
    let (sin, cos) = chest.yaw.sin_cos();
    let long_axis = GroundVector::new(cos, -sin);
    place_player(&mut simulation, chest.position - long_axis * 2.0);

    walk(&mut simulation, long_axis, 120);

    let gap = simulation.player().position.distance_to(chest.position);
    assert!((gap - (CHEST_HALF_EXTENTS.x + PLAYER_RADIUS)).abs() < EPSILON);
}

#[test]
fn the_player_walks_over_the_loot_bag() {
    let mut simulation = common::in_main_hall();
    let bag = container_position(&simulation, ContainerKind::LootBag);
    place_player(&mut simulation, bag + GroundVector::new(-1.5, 0.0));

    walk(&mut simulation, GroundVector::new(1.0, 0.0), 120);

    assert!(simulation.player().position.x > bag.x + 1.5);
}

#[test]
fn the_player_cannot_walk_through_the_lurker() {
    let mut simulation = common::in_main_hall();
    let lurker = Creature::new(
        CreatureId(1),
        CreatureKind::Lurker,
        GroundVector::new(-3.2, 1.6),
    )
    .facing_toward(GroundVector::ZERO);
    simulation.spawn_creature(lurker);
    let body = lurker.obstacle().position;
    let toward_body = (body - simulation.player().position).normalized();

    walk(&mut simulation, toward_body, 240);

    let gap = simulation.player().position.distance_to(body);
    assert!((gap - (PLAYER_RADIUS + LURKER_BODY_RADIUS)).abs() < EPSILON);
}

#[test]
fn a_rotated_box_pushes_along_its_own_axes() {
    let quarter_turn = std::f32::consts::FRAC_PI_2;
    let wall = Obstacle::new(
        GroundVector::ZERO,
        quarter_turn,
        Collider::Box {
            half_extents: GroundVector::new(2.0, 0.1),
        },
    );

    let correction = wall.push_out(GroundVector::new(0.2, 1.0), 0.3);

    assert!((correction.x - 0.2).abs() < EPSILON);
    assert!(correction.z.abs() < EPSILON);
}

#[test]
fn an_obstacle_far_away_does_not_push() {
    let pillar = Obstacle::new(GroundVector::ZERO, 0.0, Collider::Circle { radius: 0.5 });

    assert_eq!(
        pillar.push_out(GroundVector::new(3.0, 0.0), PLAYER_RADIUS),
        GroundVector::ZERO
    );
}
