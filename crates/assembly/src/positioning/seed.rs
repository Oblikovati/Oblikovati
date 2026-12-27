// SPDX-License-Identifier: GPL-2.0-only
//! Start placements for the solver. A face that looks exactly the wrong way is a stationary point
//! of the equations, thus the solver cannot leave it alone. The first seed is the present
//! placement; the second turns each component by the least angle; the others also disturb it.
//! A seed is only a start: the solver certifies each result, thus a seed cannot give a wrong one.

use super::{
    equation::Equation,
    pose::RigidMotion,
    primitive::Primitive,
    relation::Relation,
    state::Placements,
    vector::{Vec3, cross, dot, minus, scaled, signed_angle, turned, unit, unit_beside},
};
use std::{collections::BTreeMap, f64::consts::PI};

/// The angles of the disturbed seeds in radians, from a small one to almost a half turn.
const DISTURBANCES: [f64; 6] = [0.1, 0.4, 0.9, 1.6, 2.3, 3.0];

/// The number of start placements that [`seed`] can give.
pub(crate) const SEEDS: usize = 2 + DISTURBANCES.len();

/// The start placement number `index`; the same input gives the same seed on each run.
pub(crate) fn seed(
    index: usize,
    relations: &[&Relation],
    placements: &Placements,
    free: &[u64],
) -> Placements {
    let mut start = placements.clone();
    if index == 0 {
        return start;
    }
    Alignment::new(free).run(relations, &mut start);
    if let Some(&angle) = index.checked_sub(2).and_then(|at| DISTURBANCES.get(at)) {
        disturb_bodies(&mut start, free, index, angle);
    }
    start
}

fn disturb_bodies(start: &mut Placements, free: &[u64], index: usize, angle: f64) {
    for (order, body) in free.iter().enumerate() {
        let part = |i: usize| ((1 + i + order + index) as f64).sin();
        let axis = unit([part(0), part(2), part(5)]).unwrap_or([0.0, 0.0, 1.0]);
        turn(start, *body, axis, angle);
    }
}

fn turn(placements: &mut Placements, body: u64, axis: Vec3, angle: f64) {
    let pose = *placements.pose(body);
    let motion = RigidMotion {
        pivot: [pose[3], pose[7], pose[11]],
        axis,
        angle,
        shift: [0.0; 3],
    };
    placements.set(body, motion.applied_to(&pose));
}

/// What the alignment knows about a component that can move.
#[derive(Clone, Copy, Debug)]
enum Orientation {
    Free,
    /// The component can turn about this direction only.
    About(Vec3),
    Held,
}

struct Alignment(BTreeMap<u64, Orientation>);

impl Alignment {
    fn new(free: &[u64]) -> Self {
        Self(free.iter().map(|body| (*body, Orientation::Free)).collect())
    }

    /// Go through the relations from the fixed components outward. Each relation orients the side
    /// that is not yet held, about the direction that an earlier relation left.
    fn run(&mut self, relations: &[&Relation], placements: &mut Placements) {
        let mut waiting = relations.to_vec();
        while !waiting.is_empty() {
            let before = waiting.len();
            waiting.retain(|relation| !self.orient(relation, placements));
            if waiting.len() == before {
                return;
            }
        }
    }

    fn is_open(&self, body: u64) -> bool {
        matches!(self.0.get(&body), Some(Orientation::Free))
    }

    /// Orient one side of the relation. The result is false while both sides are still free.
    fn orient(&mut self, relation: &Relation, placements: &mut Placements) -> bool {
        let [a, b] = [relation.a.body, relation.b.body];
        let moves_b = match (self.is_open(a), self.is_open(b)) {
            (true, true) => return false,
            (true, false) => false,
            (false, true) => true,
            (false, false) => self.0.contains_key(&b),
        };
        let body = if moves_b { b } else { a };
        let first = first_orientation_target(relation, placements, body, moves_b);
        self.turn_to(body, first, placements);
        true
    }

    fn turn_to(&mut self, body: u64, wanted: Option<(Vec3, Vec3)>, placements: &mut Placements) {
        let state = self.0.get(&body).copied().unwrap_or(Orientation::Held);
        let next = match (state, wanted) {
            (Orientation::Free, Some((from, to))) => turn_free(placements, body, from, to),
            (Orientation::Free, None) => Orientation::About([0.0, 0.0, 1.0]),
            (Orientation::About(axis), Some((from, to))) => {
                let [Some(f), Some(t)] = [unit_beside(from, axis), unit_beside(to, axis)] else {
                    return;
                };
                turn(placements, body, axis, signed_angle(f, t, axis));
                Orientation::Held
            }
            (state, _) => state,
        };
        self.0.insert(body, next);
    }
}

fn turn_free(placements: &mut Placements, body: u64, from: Vec3, to: Vec3) -> Orientation {
    let axis = unit(cross(from, to)).unwrap_or_else(|| super::vector::any_across(from));
    turn(placements, body, axis, signed_angle(from, to, axis));
    Orientation::About(to)
}

fn first_orientation_target(
    relation: &Relation,
    placements: &Placements,
    body: u64,
    moves_b: bool,
) -> Option<(Vec3, Vec3)> {
    let anchor = if moves_b { &relation.b } else { &relation.a };
    let from = anchor.primitive.placed(placements.pose(body)).along;
    let [first, second] = directions(relation, placements);
    relation.rows.iter().find_map(|row| {
        let wanted = if moves_b {
            target(*row, &first, second.along)
        } else {
            target(*row, &second, first.along).map(|to| reflected(relation, placements, to))
        };
        wanted.map(|to| (from, to))
    })
}

impl Alignment {}

/// The two sides as the equations see them, thus with the mirror image of a symmetry.
fn directions(relation: &Relation, placements: &Placements) -> [Primitive; 2] {
    let mut a = relation
        .a
        .primitive
        .placed(placements.pose(relation.a.body));
    a.along = reflected(relation, placements, a.along);
    a.across = reflected(relation, placements, a.across);
    let b = relation
        .b
        .primitive
        .placed(placements.pose(relation.b.body));
    [a, b]
}

fn reflected(relation: &Relation, placements: &Placements, along: Vec3) -> Vec3 {
    let Some(plane) = relation.third.filter(|_| relation.mirrored) else {
        return along;
    };
    let normal = plane.primitive.placed(placements.pose(plane.body)).along;
    minus(along, scaled(normal, 2.0 * dot(along, normal)))
}

/// The direction nearest to `now` that satisfies the equation against `held`.
fn target(row: Equation, held: &Primitive, now: Vec3) -> Option<Vec3> {
    match row {
        Equation::SameDirection { sense } => Some(scaled(held.along, sense)),
        Equation::Parallel => {
            let sense = if dot(held.along, now) < 0.0 {
                -1.0
            } else {
                1.0
            };
            Some(scaled(held.along, sense))
        }
        Equation::Square => Some(unit_beside(now, held.along).unwrap_or(held.across)),
        Equation::Opening { angle } => {
            let axis = unit(cross(held.along, now)).unwrap_or(held.across);
            Some(turned(held.along, axis, angle.clamp(0.0, PI)))
        }
        _ => None,
    }
}
