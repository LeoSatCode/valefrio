---
name: valefrio-dungeon-collision
description: Valefrio's map, collision and camera occlusion - the DungeonLayout of rooms and corridors (FloorArea), walls generated from the floor on a 1 m grid, the player start, pillars and other obstacles (Collider circle or yawed box, Obstacle::push_out), the player's collision circle and sliding, colliders of chests and creatures, how the client draws floors, walls and pillars, the CameraOccluder fade that makes walls between the camera and the hero transparent, and the capture-mode route through the map. Use when changing the test map, adding a room, corridor, wall, pillar, prop or anything that blocks movement, touching collision, the follow camera's view of the hero, or the capture script. Random dungeon generation is an open decision - ask first.
---

# Valefrio map, collision and occlusion fade

## Where things live
| What | Where |
|---|---|
| Layout: rooms, corridors, walls, start | `crates/valefrio_sim/src/dungeon.rs` (`DungeonLayout`, `FloorArea`, `AreaKind`, `WALL_CELL_SIZE`) |
| Colliders | `crates/valefrio_sim/src/collision.rs` (`Collider`, `Obstacle::push_out`) |
| Player collision, pillars | `crates/valefrio_sim/src/simulation.rs` (`PLAYER_RADIUS`, `TEST_LEVEL_PILLARS`, `resolve_collisions`) |
| Drawing floor, walls, pillars | `crates/valefrio_client/src/arena.rs` (`spawn_room`) |
| Transparent walls | `crates/valefrio_client/src/occlusion_fade.rs` (`CameraOccluder`, `OcclusionFadePlugin`) |
| Capture route | `crates/valefrio_client/src/capture.rs` (`SCRIPT`) |
| Tests | `tests/dungeon.rs`, `tests/collision.rs`, helper `tests/common/mod.rs` |

The map is world data, so it lives in the simulation and the client only draws it (rule from `add-mechanic`).

## The layout
- A `DungeonLayout` is a list of `FloorArea { kind: Room | Corridor, min, max }` plus a `player_start`. The floor is the union of the areas, and `is_walkable(point)` asks it.
- **Walls are generated, never listed by hand.** `DungeonLayout::new` walks a 1 m grid: every cell that is not floor but touches a floor cell (8 neighbours) becomes an `Obstacle` box of 1 x 1 m (`walls()`). Change the rectangles and the walls follow, which is what a future generator will rely on.
- **Every area edge must sit on the 1 m grid (whole metres).** An edge at x.5 leaves a half-metre strip that is walkable (the cell centre is inside the area) but has no floor drawn, so the hero walks over the void. `every_area_edge_lies_on_the_wall_grid` guards it.
- Corridors overlap the rooms they join a little, or at least touch them, so the walls open where they meet. `every_corridor_joins_two_rooms` checks it.
- **The floor drawn is exactly the walkable floor.** A 2 m corridor is 2 m of floor; the hero's centre has 1.4 m of it (0.3 m radius on each side).
- `DungeonLayout::test_level()` is a hand-built test map. **Random generation is an open decision**: do not write a generator without the user deciding how runs and maps work.

### The current test map
- Main hall: x -10..10, z -10..7. The lurker, the chest, the loot bag and the wooden floor patch live here. The user wants it kept at this size.
- Two cramped rooms (about 7 m, "claustrophobic, suffocating", the user's words): middle room x 18..25, z -3..4 and far room x 18..25, z 12..18.
- Corridors, 2 m wide: x 10..18, z 0..2 (hall to middle room) and x 21..23, z 4..12 (middle room to far room).
- **The player starts in the far room** (22, 15.5), facing -z, and crosses the middle room to the hall.
- Nine pillars (`TEST_LEVEL_PILLARS`): six in the hall, two in the middle room, one in the far room.

Changing the start breaks every test that assumes the hero is in the hall next to the chest. Those tests build their world with `common::in_main_hall()` (`tests/common/mod.rs`, declared with `mod common;` at the top of each test file), which puts the hero at the origin facing +z. Use it for new tests about things in the hall.

## Collision
- The player is a circle of `PLAYER_RADIUS` (0.3 m). After moving, `resolve_collisions` pushes the wanted position out of every blocker within `COLLISION_REACH` (2.5 m), repeating up to `COLLISION_PASSES` (4) until nothing moves. Pushing out along the surface is what makes the hero slide along walls instead of stopping dead.
- `Obstacle { position, yaw, collider }`, where `Collider` is `Circle { radius }` or `Box { half_extents }`. `push_out` rotates the point by -yaw, pushes it out of the shape (along the axis of least penetration when the centre is inside a box), and rotates back.
- Blockers: the layout walls, the pillars (`obstacles()`), containers with a collider (`ContainerKind::collider()`: the chest is a 1.1 x 0.72 m box turned by `Container::yaw`; the loot bag has none), and creatures (`Creature::obstacle()`, see `valefrio-creatures`). Ground items never block.
- **Something new that blocks movement** gets an `obstacle()` and joins the chain in `resolve_collisions`, plus a test in `tests/collision.rs` that walks into it and checks the hero stops outside. A blocker farther than `COLLISION_REACH` from its centre is skipped, so a single obstacle bigger than about 4 m across must be split, or the reach raised.
- Collision tests: walk with `Move` for a fixed number of ticks and assert on the distance to the obstacle. Aim straight at it or along its long axis; a diagonal approach can slide past the shape and pass for the wrong reason.

## Drawing (`arena.rs`)
- One floor plane per `FloorArea`, one 1 x 2.5 x 1 m cuboid per wall, one cuboid or cylinder per pillar, rotated by `yaw`.
- **Each wall and pillar gets its own material** (`materials.add(..)` per entity), because the fade changes the material's alpha and a shared material would fade every wall at once.

## Occlusion fade (`occlusion_fade.rs`)
The user's choice: walls keep their full 2.5 m height, and whatever hides the hero becomes see-through. (Low "cutaway" walls were tried and rejected.)
- Every entity with `CameraOccluder::new(half_extents)` is tested each frame in `PostUpdate`, after `TransformSystems::Propagate`. A segment from the camera to the hero at three heights (`SIGHT_HEIGHTS`: feet, chest, head) is tested against the occluder's box (slab test, `segment_hits_box`, with a 5 cm margin).
- If a segment hits, the alpha moves smoothly towards `FADED_ALPHA` (0.18); otherwise back to 1. The material switches to `AlphaMode::Blend` while faded and back to `Opaque` at full alpha, so walls that never fade stay in the cheap opaque pass.
- Anything tall that is added to the world and can stand between the camera and the hero (props, doors, big creatures) gets a `CameraOccluder` with its own material.
- The fade works per 1 m wall block, so the transparent patch has straight edges. A wider patch or soft edges are possible if the user asks.
- The camera sits at offset (0, 5.5, 4.5) from the hero, looking towards -z: screen up is -z, screen right is +x. Walls on the hero's south side (+z) are the ones that hide him.

## Capture mode route (`capture.rs`)
The script is a list of `Step`s (`Wait`, `Shot`, `Walk`, `WalkTo`, `WalkToChest`, `Attack`, `Interact`, `CloseContainer`, pause menu steps, `Exit`), run one after another. Walking steps finish on arrival, so the route survives map changes as long as the waypoints are on the floor.
- When the map changes, update the `WalkTo` waypoints (they must be reachable in straight lines between pillars and walls) and look at every PNG.
- `wall_fade.png` stops the hero against the hall's south wall to prove the fade works.
- Run with `VALEFRIO_CAPTURE_DIR` set to an existing absolute folder. A missing PNG at the end of the list usually means a waypoint is unreachable and the hero is pushing against a wall.

## Checklist when changing the map
1. Edit the rectangles in `test_level()` with whole-metre edges, move `player_start` and the pillars if needed.
2. `cargo test -p valefrio_sim`: the dungeon tests check floor, walls, connections and start. Fix tests that assumed old positions; never weaken them.
3. Update the capture waypoints, run capture mode, look at the PNGs (floor reaching the walls, fade working).
4. Update `AGENTS.md` (current state) and this skill.
