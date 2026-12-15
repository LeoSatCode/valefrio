use valefrio_sim::{
    Collider, Gait, GroundVector, Loadout, PLAYER_MAX_HEALTH, PLAYER_RADIUS, PlayerCommand, Prop,
    PropKind, REFUGE_BONFIRE_POSITION, REFUGE_PALISADE_BACK, REFUGE_PALISADE_FRONT,
    REFUGE_PALISADE_HALF_WIDTH, REFUGE_PLAYER_FACING, REFUGE_PLAYER_START, Simulation,
    VILLAGER_RADIUS, VillagerKind,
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

#[test]
fn the_blacksmith_stands_at_the_forge_facing_the_bonfire() {
    let simulation = Simulation::at_refuge();
    let forge = simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Forge)
        .expect("the refuge has a forge");
    let villagers = simulation.villagers();

    assert_eq!(villagers.len(), 1);
    let blacksmith = villagers[0];
    assert_eq!(blacksmith.kind, VillagerKind::Blacksmith);
    assert!((blacksmith.position - forge.position).length() < 2.5);
    assert_eq!(blacksmith.yaw, forge.yaw);
    let facing = GroundVector::new(blacksmith.yaw.sin(), blacksmith.yaw.cos());
    let toward_fire = REFUGE_BONFIRE_POSITION - blacksmith.position;
    assert!(facing.x * toward_fire.x + facing.z * toward_fire.z > 0.0);
}

#[test]
fn the_blacksmith_stands_in_front_of_the_forge_where_the_hero_can_reach_him() {
    let mut simulation = Simulation::at_refuge();
    let forge = *simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Forge)
        .expect("the refuge has a forge");
    let blacksmith = simulation.villagers()[0];
    let offset = blacksmith.position - forge.position;
    let (sin, cos) = forge.yaw.sin_cos();
    let along_front = offset.x * sin + offset.z * cos;
    let Collider::Box { half_extents } = forge.kind.collider() else {
        panic!("the forge has a box collider");
    };
    assert!(along_front > half_extents.z + VILLAGER_RADIUS);

    let mut closest = f32::MAX;
    for _ in 0..WALK_TICKS {
        let toward_him = blacksmith.position - simulation.player().position;
        simulation.tick(&[PlayerCommand::Move {
            direction: toward_him.normalized(),
            gait: Gait::Walk,
        }]);
        closest = closest.min((simulation.player().position - blacksmith.position).length());
    }

    assert!(closest < VILLAGER_RADIUS + PLAYER_RADIUS + 0.05);
    assert!(closest >= VILLAGER_RADIUS + PLAYER_RADIUS - 0.01);
}

#[test]
fn the_dungeon_has_no_villagers() {
    assert!(Simulation::new().villagers().is_empty());
    assert!(Simulation::at_checkpoint().villagers().is_empty());
}

#[test]
fn the_hero_cannot_walk_through_the_blacksmith() {
    let mut simulation = Simulation::at_refuge();
    let blacksmith = simulation.villagers()[0].position;
    let toward = blacksmith - simulation.player().position;
    walk(&mut simulation, toward.normalized(), WALK_TICKS);

    let distance = (simulation.player().position - blacksmith).length();
    assert!(distance >= VILLAGER_RADIUS + PLAYER_RADIUS - 0.01);
}

#[test]
fn the_anvil_stands_next_to_the_blacksmith() {
    let simulation = Simulation::at_refuge();
    let anvil = simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Anvil)
        .expect("the refuge has an anvil");
    let blacksmith = simulation.villagers()[0];
    let Collider::Circle { radius } = PropKind::Anvil.collider() else {
        panic!("the anvil should have a circle collider");
    };
    let distance = (anvil.position - blacksmith.position).length();

    assert!(distance > VILLAGER_RADIUS + radius, "{distance}");
    assert!(distance < 0.8, "{distance}");
}

#[test]
fn the_bonfire_is_surrounded_by_seats_the_hero_cannot_walk_through() {
    let simulation = Simulation::at_refuge();
    let seats: Vec<_> = simulation
        .props()
        .iter()
        .filter(|prop| {
            matches!(
                prop.kind,
                PropKind::LogBench
                    | PropKind::WoodBench
                    | PropKind::StoneSeat
                    | PropKind::StumpSeat
            )
        })
        .copied()
        .collect();

    assert_eq!(seats.len(), 5);
    for seat in &seats {
        let distance = seat.position.distance_to(REFUGE_BONFIRE_POSITION);
        assert!(
            (2.0..=3.0).contains(&distance),
            "{seat:?} at distance {distance}"
        );
    }

    let stump = seats
        .iter()
        .find(|prop| prop.kind == PropKind::StumpSeat)
        .copied()
        .expect("refuge has a stump seat");
    let Collider::Circle { radius } = PropKind::StumpSeat.collider() else {
        panic!("the stump seat should be round");
    };
    let mut walkable = Simulation::at_refuge();
    let toward = (stump.position - walkable.player().position).normalized();
    walk(&mut walkable, toward, 240);
    let clearance = walkable.player().position.distance_to(stump.position);
    assert!(clearance >= radius + PLAYER_RADIUS - 0.01, "{clearance}");
}

fn footprint_edges(prop: &Prop) -> Vec<(GroundVector, GroundVector)> {
    let (sin, cos) = prop.yaw.sin_cos();
    let local: Vec<GroundVector> = match prop.kind.collider() {
        Collider::Box { half_extents } => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(x, z)| GroundVector::new(x * half_extents.x, z * half_extents.z))
            .collect(),
        Collider::Circle { radius } => (0..8)
            .map(|step| {
                let angle = step as f32 * std::f32::consts::FRAC_PI_4;
                GroundVector::new(angle.cos() * radius, angle.sin() * radius)
            })
            .collect(),
    };
    let corners: Vec<GroundVector> = local
        .into_iter()
        .map(|local| {
            prop.position
                + GroundVector::new(
                    local.x * cos + local.z * sin,
                    -local.x * sin + local.z * cos,
                )
        })
        .collect();
    let count = corners.len();
    let mut edges: Vec<_> = (0..count)
        .map(|index| (corners[index], corners[(index + 1) % count]))
        .collect();
    edges.extend((0..count / 2).map(|index| (corners[index], corners[index + count / 2])));
    edges
}

#[test]
fn the_refuge_holds_the_storehouse_and_the_well() {
    let simulation = Simulation::at_refuge();

    assert!(has_prop(&simulation, PropKind::Storehouse));
    assert!(has_prop(&simulation, PropKind::Well));
}

#[test]
fn the_storehouse_and_the_well_touch_no_other_building() {
    let simulation = Simulation::at_refuge();

    for prop in simulation.props() {
        if !matches!(prop.kind, PropKind::Storehouse | PropKind::Well) {
            continue;
        }
        for other in simulation.props() {
            if std::ptr::eq(other, prop) {
                continue;
            }
            for obstacle in other.obstacles() {
                for (from, to) in footprint_edges(prop) {
                    assert!(
                        !obstacle.blocks_segment(from, to),
                        "{:?} touches {:?}",
                        prop.kind,
                        other.kind
                    );
                }
            }
        }
    }
}

#[test]
fn the_trail_from_the_gate_to_the_bonfire_stays_open() {
    let mut simulation = Simulation::at_refuge();
    let gate = simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::PalisadeGate)
        .expect("the refuge has a gate")
        .position;
    let start = gate + GroundVector::new(0.0, 0.8);
    let toward_start = start - simulation.player().position;
    for _ in 0..WALK_TICKS {
        let toward = start - simulation.player().position;
        if toward.length() < 0.05 {
            break;
        }
        simulation.tick(&[PlayerCommand::Move {
            direction: toward.normalized(),
            gait: Gait::Walk,
        }]);
    }
    assert!(toward_start.length() > 0.0);
    assert!((simulation.player().position - start).length() < 0.3);

    for _ in 0..WALK_TICKS {
        let toward = REFUGE_BONFIRE_POSITION - simulation.player().position;
        simulation.tick(&[PlayerCommand::Move {
            direction: toward.normalized(),
            gait: Gait::Walk,
        }]);
    }
    let Collider::Circle { radius } = PropKind::Bonfire.collider() else {
        panic!("the bonfire has a round collider");
    };
    let distance = (simulation.player().position - REFUGE_BONFIRE_POSITION).length();
    assert!(distance < radius + PLAYER_RADIUS + 0.05, "{distance}");
}
