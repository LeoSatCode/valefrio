use valefrio_sim::{Creature, CreatureId, CreatureKind, GroundVector, PlayerCommand, Simulation};

#[test]
fn no_lurker_waits_in_the_dungeon_at_the_start() {
    let simulation = Simulation::new();

    assert!(
        simulation
            .creatures()
            .iter()
            .all(|creature| creature.kind != CreatureKind::Lurker)
    );
}

#[test]
fn a_creature_facing_toward_a_point_looks_straight_at_it() {
    let lurker = Creature::new(
        CreatureId(1),
        CreatureKind::Lurker,
        GroundVector::new(-3.2, 1.6),
    )
    .facing_toward(GroundVector::ZERO);

    let toward_center = (GroundVector::ZERO - lurker.position).normalized();
    let alignment = lurker.facing.x * toward_center.x + lurker.facing.z * toward_center.z;

    assert!(alignment > 0.999);
}

#[test]
fn a_lurker_stays_still_while_the_player_moves() {
    let mut simulation = Simulation::new();
    simulation.spawn_creature(Creature::new(
        CreatureId(1),
        CreatureKind::Lurker,
        GroundVector::new(20.0, 0.0),
    ));
    let before = simulation.creatures().to_vec();

    for _ in 0..120 {
        simulation.tick(&[PlayerCommand::Move {
            direction: GroundVector::new(1.0, 0.0),
            gait: Default::default(),
        }]);
    }

    assert_eq!(simulation.creatures(), before.as_slice());
}

#[test]
fn a_creature_facing_its_own_position_keeps_its_facing() {
    let creature = Creature::new(
        CreatureId(7),
        CreatureKind::Lurker,
        GroundVector::new(1.0, 1.0),
    );

    let turned = creature.facing_toward(GroundVector::new(1.0, 1.0));

    assert_eq!(turned.facing, creature.facing);
}

#[test]
fn spawned_creatures_join_the_simulation() {
    let mut simulation = Simulation::new();
    let count = simulation.creatures().len();

    simulation.spawn_creature(Creature::new(
        CreatureId(9),
        CreatureKind::Lurker,
        GroundVector::new(5.0, 5.0),
    ));

    assert_eq!(simulation.creatures().len(), count + 1);
}
