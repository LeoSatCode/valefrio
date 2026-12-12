use valefrio_sim::{
    AreaKind, DungeonLayout, FloorArea, Gait, GroundVector, PLAYER_RADIUS, PlayerCommand,
    Simulation, WALL_CELL_SIZE,
};

fn walk(simulation: &mut Simulation, direction: GroundVector, ticks: usize) {
    for _ in 0..ticks {
        simulation.tick(&[PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        }]);
    }
}

fn touches(first: &FloorArea, second: &FloorArea) -> bool {
    first.min.x <= second.max.x
        && second.min.x <= first.max.x
        && first.min.z <= second.max.z
        && second.min.z <= first.max.z
}

#[test]
fn the_test_level_has_three_rooms_and_two_corridors() {
    let layout = DungeonLayout::test_level();

    assert_eq!(layout.rooms().count(), 3);
    assert_eq!(
        layout
            .areas()
            .iter()
            .filter(|area| area.kind == AreaKind::Corridor)
            .count(),
        2
    );
}

#[test]
fn every_corridor_joins_two_rooms() {
    let layout = DungeonLayout::test_level();

    for corridor in layout
        .areas()
        .iter()
        .filter(|area| area.kind == AreaKind::Corridor)
    {
        assert_eq!(
            layout
                .rooms()
                .filter(|room| touches(room, corridor))
                .count(),
            2
        );
    }
}

#[test]
fn the_player_starts_on_the_floor() {
    let simulation = Simulation::new();

    assert!(
        simulation
            .layout()
            .is_walkable(simulation.player().position)
    );
}

#[test]
fn the_player_starts_in_the_small_room_far_from_the_main_hall() {
    let simulation = Simulation::new();
    let layout = simulation.layout();
    let start = simulation.player().position;
    let start_room = layout
        .rooms()
        .find(|room| room.contains(start))
        .expect("the player should start inside a room");
    let main_hall = layout
        .rooms()
        .find(|room| room.contains(GroundVector::ZERO))
        .expect("the main hall should contain the origin");
    let area = |room: &FloorArea| (room.max.x - room.min.x) * (room.max.z - room.min.z);

    assert_eq!(start, layout.player_start());
    assert!(area(start_room) < area(main_hall) / 4.0);
}

#[test]
fn every_area_edge_lies_on_the_wall_grid() {
    let simulation = Simulation::new();
    let on_grid = |value: f32| (value / WALL_CELL_SIZE).fract().abs() < 1e-4;

    for area in simulation.layout().areas() {
        assert!(on_grid(area.min.x) && on_grid(area.min.z), "{area:?}");
        assert!(on_grid(area.max.x) && on_grid(area.max.z), "{area:?}");
    }
}

#[test]
fn walls_never_cover_the_floor() {
    let layout = DungeonLayout::test_level();

    assert!(!layout.walls().is_empty());
    assert!(
        layout
            .walls()
            .iter()
            .all(|wall| !layout.is_walkable(wall.position))
    );
}

#[test]
fn walls_keep_the_player_inside_the_room() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::new(-6.0, 6.0);

    walk(&mut simulation, GroundVector::new(-1.0, 1.0), 600);

    let position = simulation.player().position;
    assert!(simulation.layout().is_walkable(position));
    assert!((position.x - (-10.0 + PLAYER_RADIUS)).abs() < 1e-3);
    assert!((position.z - (7.0 - PLAYER_RADIUS)).abs() < 1e-3);
}

#[test]
fn the_first_corridor_leads_from_the_main_hall_to_the_middle_room() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::new(8.5, 1.0);

    walk(&mut simulation, GroundVector::new(1.0, 0.0), 600);

    assert!(simulation.player().position.x > 20.0);
}

#[test]
fn the_second_corridor_leads_from_the_middle_room_to_the_start_room() {
    let mut simulation = Simulation::new();
    simulation.player_mut().position = GroundVector::new(22.0, 0.0);

    walk(&mut simulation, GroundVector::new(0.0, 1.0), 600);

    assert!(simulation.player().position.z > 14.0);
}
