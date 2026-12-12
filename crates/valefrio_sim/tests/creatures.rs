use valefrio_sim::{Creature, CreatureId, CreatureKind, GroundVector, PlayerCommand, Simulation};

#[test]
fn the_test_room_has_a_lurker_watching_the_player_start() {
    let simulation = Simulation::new();
    let lurker = simulation
        .creatures()
        .iter()
        .find(|creature| creature.kind == CreatureKind::Lurker)
        .expect("the test room should have a lurker");

    let toward_player = (simulation.player().position - lurker.position).normalized();
    let alignment = lurker.facing.x * toward_player.x + lurker.facing.z * toward_player.z;

    assert!(alignment > 0.999);
    assert!(lurker.position.distance_to(simulation.player().position) > 3.0);
}

#[test]
fn a_lurker_stays_still_while_the_player_moves() {
    let mut simulation = Simulation::new();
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
