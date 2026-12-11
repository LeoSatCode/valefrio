use valefrio_sim::{GroundVector, Simulation, SurfaceKind, SurfacePatch};

#[test]
fn the_floor_is_stone_where_no_patch_covers_it() {
    let simulation = Simulation::new();

    assert_eq!(
        simulation.surface_at(GroundVector::ZERO),
        SurfaceKind::Stone
    );
    assert_eq!(
        simulation.surface_at(GroundVector::new(-9.0, -9.0)),
        SurfaceKind::Stone
    );
}

#[test]
fn the_test_room_has_a_wooden_floor_patch() {
    let simulation = Simulation::new();

    assert_eq!(
        simulation.surface_at(GroundVector::new(4.5, 1.0)),
        SurfaceKind::Wood
    );
    assert_eq!(
        simulation.surface_at(GroundVector::new(2.4, 1.0)),
        SurfaceKind::Stone
    );
}

#[test]
fn a_patch_covers_its_edges() {
    let mut simulation = Simulation::new();
    simulation.spawn_surface_patch(SurfacePatch::new(
        SurfaceKind::Wood,
        GroundVector::new(-2.0, -6.0),
        GroundVector::new(-4.0, -8.0),
    ));

    assert_eq!(
        simulation.surface_at(GroundVector::new(-2.0, -6.0)),
        SurfaceKind::Wood
    );
    assert_eq!(
        simulation.surface_at(GroundVector::new(-4.0, -8.0)),
        SurfaceKind::Wood
    );
    assert_eq!(
        simulation.surface_at(GroundVector::new(-4.01, -7.0)),
        SurfaceKind::Stone
    );
}

#[test]
fn the_most_recent_patch_wins_where_patches_overlap() {
    let mut simulation = Simulation::new();
    simulation.spawn_surface_patch(SurfacePatch::new(
        SurfaceKind::Stone,
        GroundVector::new(4.0, 0.0),
        GroundVector::new(5.0, 1.0),
    ));

    assert_eq!(
        simulation.surface_at(GroundVector::new(4.5, 0.5)),
        SurfaceKind::Stone
    );
    assert_eq!(
        simulation.surface_at(GroundVector::new(5.5, 2.0)),
        SurfaceKind::Wood
    );
}
