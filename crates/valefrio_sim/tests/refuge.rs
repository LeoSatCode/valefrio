use valefrio_sim::{
    Collider, EquipmentSlot, Gait, GroundVector, ItemKind, Loadout, PLAYER_MAX_HEALTH,
    PLAYER_RADIUS, PlayerCommand, Prop, PropKind, REFUGE_BONFIRE_POSITION, REFUGE_PALISADE_BACK,
    REFUGE_PALISADE_FRONT, REFUGE_PALISADE_HALF_WIDTH, REFUGE_PLAYER_FACING, REFUGE_PLAYER_START,
    Simulation, VILLAGER_RADIUS, Villager, VillagerKind, refuge_palisade_east,
    refuge_palisade_south,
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

fn walk_toward(simulation: &mut Simulation, target: GroundVector, ticks: usize) {
    for _ in 0..ticks {
        let delta = target - simulation.player().position;
        if delta.length() < 0.05 {
            break;
        }
        simulation.tick(&[PlayerCommand::Move {
            direction: delta,
            gait: Gait::Run,
        }]);
    }
}

fn villager(simulation: &Simulation, kind: VillagerKind) -> Villager {
    *simulation
        .villagers()
        .iter()
        .find(|villager| villager.kind == kind)
        .expect("the refuge has this villager")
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
fn the_hero_arrives_in_armor_with_weapon_and_shield_in_the_bag_and_may_run() {
    let simulation = Simulation::at_refuge();
    let mut expected_loadout = Loadout::starter();
    expected_loadout.unequip(EquipmentSlot::Weapon);
    expected_loadout.unequip(EquipmentSlot::OffHand);

    assert_eq!(simulation.player().loadout, expected_loadout);
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::Weapon),
        None
    );
    assert_eq!(
        simulation.player().loadout.equipped(EquipmentSlot::OffHand),
        None
    );
    let bag_kinds: Vec<ItemKind> = simulation
        .player()
        .inventory
        .items()
        .into_iter()
        .map(|item| item.kind)
        .collect();
    assert_eq!(
        bag_kinds,
        vec![ItemKind::ShortSword, ItemKind::CrackedShield]
    );
    assert!(simulation.player().running_unlocked);
}

#[test]
fn the_spawn_point_is_free() {
    let mut simulation = Simulation::at_refuge();

    simulation.tick(&[]);

    assert_eq!(simulation.player().position, REFUGE_PLAYER_START);
}

#[test]
fn the_refuge_has_no_enemies_cracks_or_stone_walls() {
    let simulation = Simulation::at_refuge();

    assert!(simulation.creatures().is_empty());
    assert!(simulation.wall_cracks().is_empty());
    assert!(simulation.layout().walls().is_empty());
}

#[test]
fn the_storehouse_has_an_unlocked_chest_the_hero_can_open() {
    let mut simulation = Simulation::at_refuge();
    assert_eq!(simulation.containers().len(), 1);
    let chest = &simulation.containers()[0];
    let chest_id = chest.id;
    let chest_pos = chest.position;
    assert_eq!(chest.kind, valefrio_sim::ContainerKind::Chest);
    assert!(!chest.locked);

    walk_toward(&mut simulation, GroundVector::new(7.4, chest_pos.z), 300);
    walk_toward(&mut simulation, chest_pos, 120);

    assert_eq!(
        simulation.interaction_target(),
        Some(valefrio_sim::InteractionTarget::Container(chest_id)),
        "hero at {:?} could not reach storehouse chest at {:?}",
        simulation.player().position,
        chest_pos
    );

    let first_events = simulation.tick(&[PlayerCommand::Interact]);
    assert!(!first_events.iter().any(|event| matches!(
        event,
        valefrio_sim::SimulationEvent::ContainerUnlocked { .. }
    )));
    assert!(first_events.iter().any(|event| matches!(
        event,
        valefrio_sim::SimulationEvent::ContainerOpening { container_id } if *container_id == chest_id
    )));

    let mut opened = false;
    for _ in 0..valefrio_sim::CHEST_LID_OPEN_TICKS {
        let events = simulation.tick(&[]);
        if events.iter().any(|event| {
            matches!(
                event,
                valefrio_sim::SimulationEvent::ContainerOpened {
                    container_id,
                    kind: valefrio_sim::ContainerKind::Chest,
                } if *container_id == chest_id
            )
        }) {
            opened = true;
        }
    }
    assert!(opened);
    assert_eq!(simulation.open_container_id(), Some(chest_id));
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
            prop.position.x > -REFUGE_PALISADE_HALF_WIDTH
                && prop.position.x < refuge_palisade_east(prop.position.z),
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
            position.x > -REFUGE_PALISADE_HALF_WIDTH
                && position.x < refuge_palisade_east(position.z),
            "{direction:?} {position:?}"
        );
        assert!(
            (REFUGE_PALISADE_BACK..refuge_palisade_south(position.x)).contains(&position.z),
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
    let blacksmith = villager(&simulation, VillagerKind::Blacksmith);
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
    let blacksmith = villager(&simulation, VillagerKind::Blacksmith);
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
fn the_refuge_has_all_four_villagers() {
    let simulation = Simulation::at_refuge();
    let mut kinds: Vec<VillagerKind> = simulation
        .villagers()
        .iter()
        .map(|villager| villager.kind)
        .collect();
    kinds.sort_by_key(|kind| format!("{kind:?}"));

    assert_eq!(
        kinds,
        vec![
            VillagerKind::Apothecary,
            VillagerKind::Blacksmith,
            VillagerKind::Nurse,
            VillagerKind::Scribe,
        ]
    );
}

fn tent(simulation: &Simulation) -> Prop {
    *simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::ApothecaryTent)
        .expect("the refuge has an apothecary tent")
}

fn local_to(prop: &Prop, point: GroundVector) -> GroundVector {
    let offset = point - prop.position;
    let (sin, cos) = prop.yaw.sin_cos();
    GroundVector::new(
        offset.x * cos - offset.z * sin,
        offset.x * sin + offset.z * cos,
    )
}

fn inside_the_tent(local: GroundVector) -> bool {
    (-2.1..=2.1).contains(&local.x) && (-1.5..=1.5).contains(&local.z)
}

#[test]
fn the_apothecary_stands_inside_the_tent_by_the_right_wall_ahead_of_the_bench_facing_the_entrance()
{
    let simulation = Simulation::at_refuge();
    let tent = tent(&simulation);
    let apothecary = villager(&simulation, VillagerKind::Apothecary);
    let local = local_to(&tent, apothecary.position);
    assert!(inside_the_tent(local), "apothecary at local {local:?}");
    assert!(
        local.x > 1.2 && local.z > -0.5,
        "apothecary should stand by the right wall, ahead of the bench: local {local:?}"
    );
    for obstacle in tent.obstacles() {
        let correction = obstacle.push_out(apothecary.position, VILLAGER_RADIUS);
        assert!(
            correction.length() < 1e-4,
            "apothecary overlaps a tent obstacle: {correction:?}"
        );
    }

    let facing = GroundVector::new(apothecary.yaw.sin(), apothecary.yaw.cos());
    let (sin, cos) = tent.yaw.sin_cos();
    let outward = GroundVector::new(sin, cos);
    assert!(facing.x * outward.x + facing.z * outward.z > 0.9);
}

#[test]
fn the_hero_can_walk_into_the_apothecary_tent_through_its_entrance() {
    let mut simulation = Simulation::at_refuge();
    let tent = tent(&simulation);
    let (sin, cos) = tent.yaw.sin_cos();
    let inward = GroundVector::new(-sin, -cos);
    simulation.player_mut().position = tent.position - inward * 3.5;

    walk(&mut simulation, inward, 150);

    let local = local_to(&tent, simulation.player().position);
    assert!(
        inside_the_tent(local) && local.z < 0.5,
        "expected the hero inside the tent, got local {local:?}"
    );
}

#[test]
fn the_hero_reaches_the_apothecary_inside_the_tent() {
    let mut simulation = Simulation::at_refuge();
    let tent = tent(&simulation);
    let apothecary = villager(&simulation, VillagerKind::Apothecary);
    let (sin, cos) = tent.yaw.sin_cos();
    let inward = GroundVector::new(-sin, -cos);
    simulation.player_mut().position = tent.position - inward * 3.5;
    walk(&mut simulation, inward, 90);
    for _ in 0..WALK_TICKS {
        let toward = apothecary.position - simulation.player().position;
        if toward.length() < 0.05 {
            break;
        }
        simulation.tick(&[PlayerCommand::Move {
            direction: toward.normalized(),
            gait: Gait::Walk,
        }]);
    }

    let gap = (apothecary.position - simulation.player().position).length();
    assert!(
        gap < PLAYER_RADIUS + VILLAGER_RADIUS + 0.15,
        "the hero stopped {gap:.2} m from the apothecary"
    );
}

#[test]
fn the_hero_cannot_walk_through_the_cautery_brazier_or_the_basin_stool() {
    let pieces = [
        (
            GroundVector::new(-1.70, -1.02),
            0.31,
            GroundVector::new(1.0, 0.0),
        ),
        (
            GroundVector::new(0.09, -0.75),
            0.19,
            GroundVector::new(-1.0, 0.0),
        ),
    ];
    for (piece, half_size, approach) in pieces {
        let mut simulation = Simulation::at_refuge();
        let infirmary = *simulation
            .props()
            .iter()
            .find(|prop| prop.kind == PropKind::Infirmary)
            .expect("the refuge has an infirmary");
        let (sin, cos) = infirmary.yaw.sin_cos();
        let to_world = |local: GroundVector| {
            GroundVector::new(
                local.x * cos + local.z * sin,
                -local.x * sin + local.z * cos,
            )
        };
        let target = infirmary.position + to_world(piece);
        let away = to_world(approach);
        simulation.player_mut().position = target + away * 0.9;

        walk(&mut simulation, away * -1.0, 120);

        let offset = simulation.player().position - target;
        let distance_on_the_approach_side = offset.x * away.x + offset.z * away.z;
        assert!(
            distance_on_the_approach_side > half_size + PLAYER_RADIUS - 0.02,
            "the hero walked into the piece at local {piece:?}"
        );
    }
}

#[test]
fn the_hero_cannot_walk_through_the_apothecary_cauldron() {
    let mut simulation = Simulation::at_refuge();
    let tent = tent(&simulation);
    let (sin, cos) = tent.yaw.sin_cos();
    let to_world = |local: GroundVector| {
        GroundVector::new(
            local.x * cos + local.z * sin,
            -local.x * sin + local.z * cos,
        )
    };
    let cauldron = tent.position + to_world(GroundVector::new(-1.15, 0.6));
    let away = to_world(GroundVector::new(1.0, 0.0));
    simulation.player_mut().position = cauldron + away * 1.0;

    walk(&mut simulation, away * -1.0, 120);

    let offset = simulation.player().position - cauldron;
    let distance_on_the_approach_side = offset.x * away.x + offset.z * away.z;
    assert!(
        distance_on_the_approach_side > 0.36 + PLAYER_RADIUS - 0.02,
        "the hero walked into the cauldron"
    );
}

#[test]
fn the_nurse_stands_inside_the_infirmary_beside_the_cot_without_touching_walls() {
    let simulation = Simulation::at_refuge();
    let infirmary = *simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::Infirmary)
        .expect("the refuge has an infirmary");
    let nurse = villager(&simulation, VillagerKind::Nurse);
    let offset = nurse.position - infirmary.position;
    let (sin, cos) = infirmary.yaw.sin_cos();
    let local_x = offset.x * cos - offset.z * sin;
    let local_z = offset.x * sin + offset.z * cos;
    assert!(
        (-2.0..=1.6).contains(&local_x) && (-1.2..=1.3).contains(&local_z),
        "expected nurse inside infirmary, got local ({local_x:.2}, {local_z:.2})"
    );
    for obstacle in infirmary.obstacles() {
        let correction = obstacle.push_out(nurse.position, VILLAGER_RADIUS);
        assert!(
            correction.length() < 1e-4,
            "nurse overlaps an infirmary obstacle: {correction:?}"
        );
    }
}

fn scribe_desk(simulation: &Simulation) -> Prop {
    *simulation
        .props()
        .iter()
        .find(|prop| prop.kind == PropKind::ScribeDesk)
        .expect("the refuge has the scribe desk")
}

fn desk_local(desk: &Prop, point: GroundVector) -> GroundVector {
    let offset = point - desk.position;
    let (sin, cos) = desk.yaw.sin_cos();
    GroundVector::new(
        offset.x * cos - offset.z * sin,
        offset.x * sin + offset.z * cos,
    )
}

#[test]
fn the_scribe_sits_behind_the_counter_facing_the_village() {
    let simulation = Simulation::at_refuge();
    let desk = scribe_desk(&simulation);
    let scribe = villager(&simulation, VillagerKind::Scribe);

    let Collider::Box { half_extents } = desk.kind.collider() else {
        panic!("the desk has a box collider");
    };
    let local = desk_local(&desk, scribe.position);
    assert!(local.x.abs() < half_extents.x);
    assert!(local.z < 0.0 && local.z > -half_extents.z);

    let facing = GroundVector::new(scribe.yaw.sin(), scribe.yaw.cos());
    let (sin, cos) = desk.yaw.sin_cos();
    let desk_front = GroundVector::new(sin, cos);
    assert!(facing.x * desk_front.x + facing.z * desk_front.z > 0.99);
}

#[test]
fn the_hero_walks_up_to_the_scribe_counter() {
    let mut simulation = Simulation::at_refuge();
    let desk = scribe_desk(&simulation);
    let (sin, cos) = desk.yaw.sin_cos();
    let inward = GroundVector::new(-sin, -cos);
    simulation.player_mut().position = desk.position - inward * 4.0;

    walk(&mut simulation, inward, 150);

    let local = desk_local(&desk, simulation.player().position);
    assert!(
        local.x.abs() < 0.5 && (0.8..1.3).contains(&local.z),
        "expected the hero at the counter, got local {local:?}"
    );
}

#[test]
fn the_dungeon_has_no_villagers() {
    assert!(Simulation::new().villagers().is_empty());
    assert!(Simulation::at_checkpoint().villagers().is_empty());
}

#[test]
fn the_hero_cannot_walk_through_the_blacksmith() {
    let mut simulation = Simulation::at_refuge();
    let blacksmith = villager(&simulation, VillagerKind::Blacksmith).position;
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
    let blacksmith = villager(&simulation, VillagerKind::Blacksmith);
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
fn the_storehouse_the_well_and_the_apothecary_tent_touch_no_other_building() {
    let simulation = Simulation::at_refuge();

    for prop in simulation.props() {
        if !matches!(
            prop.kind,
            PropKind::Storehouse | PropKind::Well | PropKind::ApothecaryTent
        ) {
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
    let inward = (REFUGE_BONFIRE_POSITION - gate).normalized();
    let start = gate + inward * 0.8;
    let around_barricade = GroundVector::new(2.8, 9.2);
    walk_toward(&mut simulation, around_barricade, WALK_TICKS);
    walk_toward(&mut simulation, start, WALK_TICKS);
    assert!((simulation.player().position - start).length() < 0.3);

    walk_toward(&mut simulation, around_barricade, WALK_TICKS);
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
