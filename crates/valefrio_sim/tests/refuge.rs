use valefrio_sim::{
    Collider, Gait, GroundVector, Loadout, PLAYER_MAX_HEALTH, PLAYER_RADIUS, PlayerCommand,
    PropKind, REFUGE_BONFIRE_POSITION, REFUGE_PALISADE_BACK, REFUGE_PALISADE_FRONT,
    REFUGE_PALISADE_HALF_WIDTH, REFUGE_PLAYER_FACING, REFUGE_PLAYER_START, Simulation,
};

const WALK_TICKS: usize = 1200;

fn walk(simulation: &mut Simulation, direction: GroundVector, ticks: usize) {
    for _ in 0..ticks {
        simulation.tick(&[PlayerCommand::Move {
            direction,
            gait: Gait::Run,
        }]);
    }
}

fn has_prop(simulation: &Simulation, kind: PropKind) -> bool {
    simulation.props().iter().any(|prop| prop.kind == kind)
}

#[test]
fn the_hero_arrives_at_the_spawn_point_facing_the_bonfire() {
    let simulation = Simulation::at_refuge();

    assert_eq!(simulation.player().position, REFUGE_PLAYER_START);
    assert_eq!(simulation.player().facing, REFUGE_PLAYER_FACING);
    assert_eq!(simulation.player().health, PLAYER_MAX_HEALTH);
    let toward_fire = REFUGE_BONFIRE_POSITION - REFUGE_PLAYER_START;
    assert!(toward_fire.x * REFUGE_PLAYER_FACING.x + toward_fire.z * REFUGE_PLAYER_FACING.z > 0.0);
}

#[test]
fn the_hero_arrives_equipped_and_may_run() {
    let simulation = Simulation::at_refuge();

    assert_eq!(simulation.player().loadout, Loadout::starter());
    assert!(simulation.player().running_unlocked);
}

#[test]
fn the_spawn_point_is_free() {
    let mut simulation = Simulation::at_refuge();

    simulation.tick(&[]);

    assert_eq!(simulation.player().position, REFUGE_PLAYER_START);
}

#[test]
fn the_refuge_has_no_enemies_chests_or_stone_walls() {
    let simulation = Simulation::at_refuge();

    assert!(simulation.creatures().is_empty());
    assert!(simulation.containers().is_empty());
    assert!(simulation.wall_cracks().is_empty());
    assert!(simulation.layout().walls().is_empty());
}

#[test]
fn the_refuge_holds_the_bonfire_and_the_four_workshops() {
    let simulation = Simulation::at_refuge();

    for kind in [
        PropKind::Bonfire,
        PropKind::Forge,
        PropKind::ApothecaryTent,
        PropKind::ScribeDesk,
        PropKind::Infirmary,
        PropKind::PalisadeGate,
    ] {
        assert!(has_prop(&simulation, kind), "missing {kind:?}");
    }
}

#[test]
fn the_dungeon_has_no_refuge_props() {
    assert!(Simulation::new().props().is_empty());
    assert!(Simulation::at_checkpoint().props().is_empty());
}

#[test]
fn every_workshop_stands_inside_the_palisade() {
    let simulation = Simulation::at_refuge();

    for prop in simulation.props() {
        if matches!(
            prop.kind,
            PropKind::PalisadeWall | PropKind::DamagedPalisade | PropKind::PalisadeGate
        ) {
            continue;
        }
        assert!(
            prop.position.x.abs() < REFUGE_PALISADE_HALF_WIDTH,
            "{prop:?}"
        );
        assert!(
            (REFUGE_PALISADE_BACK..REFUGE_PALISADE_FRONT).contains(&prop.position.z),
            "{prop:?}"
        );
    }
}

#[test]
fn the_palisade_keeps_the_hero_inside_the_refuge() {
    for direction in [
        GroundVector::new(1.0, 0.0),
        GroundVector::new(-1.0, 0.0),
        GroundVector::new(0.0, 1.0),
        GroundVector::new(0.0, -1.0),
        GroundVector::new(0.7, 0.7),
        GroundVector::new(-0.7, 0.7),
    ] {
        let mut simulation = Simulation::at_refuge();
        walk(&mut simulation, direction, WALK_TICKS);
        let position = simulation.player().position;

        assert!(
            position.x.abs() < REFUGE_PALISADE_HALF_WIDTH,
            "{direction:?} {position:?}"
        );
        assert!(
            (REFUGE_PALISADE_BACK..REFUGE_PALISADE_FRONT).contains(&position.z),
            "{direction:?} {position:?}"
        );
    }
}

#[test]
fn the_hero_cannot_walk_into_the_bonfire() {
    let mut simulation = Simulation::at_refuge();
    let Collider::Circle { radius } = PropKind::Bonfire.collider() else {
        panic!("the bonfire should be round");
    };

    walk(&mut simulation, REFUGE_PLAYER_FACING, 240);

    let distance = simulation
        .player()
        .position
        .distance_to(REFUGE_BONFIRE_POSITION);
    assert!(distance >= radius + PLAYER_RADIUS - 0.01, "{distance}");
}

#[test]
fn the_hero_can_walk_into_the_infirmary_through_its_doorway() {
    let mut simulation = Simulation::at_refuge();
    let infirmary = simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Infirmary)
        .copied()
        .expect("refuge has an infirmary");
    let (sin, cos) = infirmary.yaw.sin_cos();
    let inward = GroundVector::new(-sin, -cos);
    simulation.player_mut().position = infirmary.position - inward * 3.0;

    walk(&mut simulation, inward, 120);

    let offset = simulation.player().position - infirmary.position;
    let local_x = offset.x * cos - offset.z * sin;
    let local_z = offset.x * sin + offset.z * cos;
    assert!(
        (-2.0..=1.6).contains(&local_x) && (-1.2..=1.3).contains(&local_z),
        "expected hero inside infirmary, got local ({local_x:.2}, {local_z:.2})"
    );
}
