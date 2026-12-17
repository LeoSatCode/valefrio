use bevy::prelude::*;
use valefrio_sim::{GroundVector, Prop, PropKind, Simulation};

use crate::refuge_ground::ground_vec;

pub const MAX_RUT_POINTS: usize = 88;
pub const MAX_RUT_PATHS: usize = 4;
pub const RUT_HALF_GAUGE: f32 = 0.6;
pub const MAX_PASS_SPREAD: f32 = 0.45;
const WHEEL_CLEARANCE: f32 = 0.12;
const SAMPLES_PER_STRETCH: usize = 2;
const BEYOND_THE_GATE: Vec2 = Vec2::new(0.0, 3.5);
const INSIDE_THE_GATE: Vec2 = Vec2::new(0.0, -3.3);
const CLEARING_THE_CORNER: Vec2 = Vec2::new(1.25, 3.0);
const BESIDE_THE_BARRICADE: Vec2 = Vec2::new(2.5, 1.43);
const PAST_THE_BARRICADE: Vec2 = Vec2::new(3.7, -0.1);
const SWINGING_WEST: Vec2 = Vec2::new(-2.5, -3.2);
const SWINGING_BACK_EAST: Vec2 = Vec2::new(1.5, -4.6);
const AROUND_THE_STUMP: Vec2 = Vec2::new(2.4, -5.3);
const HEADING_HOME: Vec2 = Vec2::new(-1.6, -2.9);
const ACROSS_THE_YARD: Vec2 = Vec2::new(5.1, -4.4);
const STOP_IN_FRONT_OF_THE_STOREHOUSE: f32 = 3.0;
const BOUNDS_MARGIN: f32 = 1.6;

#[derive(Clone, Copy)]
struct RoutePoint {
    position: Vec2,
    along: f32,
    spread: f32,
}

struct Turn {
    width: f32,
    reach: f32,
}

const TIGHT_TURN: Turn = Turn {
    width: 2.0,
    reach: 0.25,
};
const WIDE_TURN: Turn = Turn {
    width: 2.5,
    reach: 0.0,
};

pub struct CartRoutes {
    routes: Vec<Vec<RoutePoint>>,
}

impl CartRoutes {
    pub fn of(simulation: &Simulation) -> Option<Self> {
        let find = |kind: PropKind| simulation.props().iter().find(|prop| prop.kind == kind);
        let gate = ground_vec(find(PropKind::PalisadeGate)?.position);
        let barricade = ground_vec(find(PropKind::Barricade)?.position);
        let stop = in_front_of(find(PropKind::Storehouse)?, STOP_IN_FRONT_OF_THE_STOREHOUSE);
        let across = barricade + ACROSS_THE_YARD;
        let mirrored = |offset: Vec2| Vec2::new(-offset.x, offset.y);
        let through_the_gate = |lane: Vec2| {
            [
                gate + BEYOND_THE_GATE * 1.5 + lane,
                gate + BEYOND_THE_GATE + lane,
                gate + lane,
                gate + INSIDE_THE_GATE + lane,
            ]
        };
        let east_of_the_barricade = [
            barricade + CLEARING_THE_CORNER,
            barricade + BESIDE_THE_BARRICADE,
            barricade + PAST_THE_BARRICADE,
        ];
        let west_of_the_barricade =
            east_of_the_barricade.map(|point| barricade + mirrored(point - barricade));
        let turning = |turn: &Turn| {
            let heading = (stop - across).normalize();
            let aside = Vec2::new(heading.y, -heading.x);
            [
                stop + aside * turn.width * 0.5 + heading * turn.reach,
                stop + aside * turn.width - heading * 0.5,
                stop + aside * (turn.width + 0.1) - heading * 2.8,
            ]
        };
        let reversed = |points: [Vec2; 3]| [points[2], points[1], points[0]];
        let in_by_the_east: Vec<Vec2> = through_the_gate(Vec2::X * 0.3)
            .into_iter()
            .chain(east_of_the_barricade)
            .chain([across, stop])
            .chain(turning(&TIGHT_TURN))
            .collect();
        let out_by_the_west: Vec<Vec2> = [across, stop]
            .into_iter()
            .chain(turning(&TIGHT_TURN))
            .chain([barricade + AROUND_THE_STUMP, barricade + HEADING_HOME])
            .chain(reversed(west_of_the_barricade))
            .chain(reversed_gate(through_the_gate(Vec2::X * -0.3)))
            .collect();
        let in_by_the_west: Vec<Vec2> = through_the_gate(Vec2::X * -0.1)
            .into_iter()
            .chain(west_of_the_barricade)
            .chain([
                barricade + SWINGING_WEST,
                barricade + SWINGING_BACK_EAST,
                across,
                stop,
            ])
            .chain(turning(&WIDE_TURN))
            .collect();
        let out_by_the_east: Vec<Vec2> = [across, stop]
            .into_iter()
            .chain(turning(&WIDE_TURN))
            .chain(reversed(east_of_the_barricade))
            .chain(reversed_gate(through_the_gate(Vec2::X * 0.1)))
            .collect();
        let routes = [
            in_by_the_east,
            out_by_the_west,
            in_by_the_west,
            out_by_the_east,
        ]
        .iter()
        .map(|controls| sampled_route(simulation, controls))
        .collect();
        Some(Self { routes })
    }

    pub fn distance_to_center(&self, point: Vec2) -> f32 {
        self.routes
            .iter()
            .flat_map(|route| route.windows(2))
            .map(|pair| distance_to_segment(point, pair[0].position, pair[1].position))
            .fold(f32::MAX, f32::min)
    }

    pub fn packed_points(&self) -> [Vec4; MAX_RUT_POINTS] {
        let mut packed = [Vec4::ZERO; MAX_RUT_POINTS];
        for (slot, point) in packed.iter_mut().zip(self.routes.iter().flatten()) {
            *slot = point.position.extend(point.along).extend(point.spread);
        }
        packed
    }

    pub fn route_ends(&self) -> Vec4 {
        let mut ends = [0.0; MAX_RUT_PATHS];
        let mut end = 0;
        for (slot, route) in ends.iter_mut().zip(&self.routes) {
            end = (end + route.len()).min(MAX_RUT_POINTS);
            *slot = end as f32;
        }
        Vec4::from_array(ends)
    }

    pub fn bounds(&self) -> Vec4 {
        let (min, max) = self
            .routes
            .iter()
            .flatten()
            .fold((Vec2::MAX, Vec2::MIN), |(min, max), point| {
                (min.min(point.position), max.max(point.position))
            });
        (min - Vec2::splat(BOUNDS_MARGIN))
            .extend(max.x + BOUNDS_MARGIN)
            .extend(max.y + BOUNDS_MARGIN)
    }
}

fn reversed_gate(points: [Vec2; 4]) -> [Vec2; 4] {
    [points[3], points[2], points[1], points[0]]
}

fn sampled_route(simulation: &Simulation, controls: &[Vec2]) -> Vec<RoutePoint> {
    let positions: Vec<Vec2> = controls
        .windows(4)
        .flat_map(|window| {
            (0..SAMPLES_PER_STRETCH)
                .map(move |step| catmull_rom(window, step as f32 / SAMPLES_PER_STRETCH as f32))
        })
        .chain([controls[controls.len() - 2]])
        .collect();
    let mut along = 0.0;
    positions
        .iter()
        .enumerate()
        .map(|(index, &position)| {
            if index > 0 {
                along += position.distance(positions[index - 1]);
            }
            RoutePoint {
                position,
                along,
                spread: room_to_wander(simulation, position),
            }
        })
        .collect()
}

fn room_to_wander(simulation: &Simulation, center: Vec2) -> f32 {
    let clearance = simulation
        .props()
        .iter()
        .filter(|prop| prop.kind != PropKind::PalisadeGate)
        .map(|prop| prop.distance_from_edge(GroundVector::new(center.x, center.y)))
        .fold(f32::MAX, f32::min);
    (clearance - RUT_HALF_GAUGE - WHEEL_CLEARANCE).clamp(0.0, MAX_PASS_SPREAD)
}

fn in_front_of(prop: &Prop, distance: f32) -> Vec2 {
    ground_vec(prop.position) + Vec2::new(prop.yaw.sin(), prop.yaw.cos()) * distance
}

fn catmull_rom(window: &[Vec2], t: f32) -> Vec2 {
    let [before, start, end, after] = [window[0], window[1], window[2], window[3]];
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * (2.0 * start
        + (end - before) * t
        + (2.0 * before - 5.0 * start + 4.0 * end - after) * t2
        + (3.0 * start - before - 3.0 * end + after) * t3)
}

fn distance_to_segment(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let along = end - start;
    let share =
        ((point - start).dot(along) / along.length_squared().max(f32::EPSILON)).clamp(0.0, 1.0);
    point.distance(start + along * share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_cart_wheel_ever_runs_through_a_building_or_the_palisade() {
        assert!(CartRoutes::of(&Simulation::new()).is_none());
        let simulation = Simulation::at_refuge();
        let routes = CartRoutes::of(&simulation).expect("the refuge has cart routes");
        assert_eq!(routes.routes.len(), MAX_RUT_PATHS);
        assert!(routes.routes.iter().map(Vec::len).sum::<usize>() <= MAX_RUT_POINTS);
        for pair in routes.routes.iter().flat_map(|route| route.windows(2)) {
            let heading = (pair[1].position - pair[0].position).normalize();
            for step in 0..10 {
                let share = step as f32 / 10.0;
                let center = pair[0].position.lerp(pair[1].position, share);
                let spread = pair[0].spread.min(pair[1].spread);
                for side in [-1.0, 1.0] {
                    let wheel = center + heading.perp() * side * (RUT_HALF_GAUGE + spread);
                    for prop in simulation.props() {
                        if prop.kind == PropKind::PalisadeGate {
                            continue;
                        }
                        let clearance =
                            prop.distance_from_edge(GroundVector::new(wheel.x, wheel.y));
                        assert!(clearance > 0.05, "{:?} at {wheel}: {clearance}", prop.kind);
                    }
                }
            }
        }
    }
}
