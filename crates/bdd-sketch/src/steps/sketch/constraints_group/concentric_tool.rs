// SPDX-License-Identifier: GPL-2.0-only
//! The circles, arcs, and ellipses of the Concentric scenarios in the live window (#4430).

use super::{relation_flow, relation_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::steps::sketch::trace;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

type Place = [f64; 2];

pub(super) const CONCENTRIC: &str = "Concentric";
/// Each of the two curves has a mark.
pub(super) const MARKS: usize = 2;
/// Two places that differ by less than this, in centimeters, are one place.
const SAME_CM: f64 = 1.0e-5; // tol:test
const SETTLE_TIME: Duration = Duration::from_secs(3);
/// From the center of the turned ellipse of the fixtures to places on its boundary, away from the
/// ends of its axes, in centimeters. The contract gives only the center.
const ON_TURNED_ELLIPSE: [Place; 4] = [
    [0.3748, 0.7345],
    [0.8244, 0.0149],
    [-0.8244, -0.0149],
    [-0.3748, -0.7345],
];

/// A circle, an arc, or an ellipse. The contract gives no radius for an ellipse.
#[derive(Clone, Debug)]
pub(super) struct Round {
    pub(super) kind: String,
    pub(super) center: Place,
    pub(super) radius: f64,
}

impl Round {
    fn is_same(&self, other: &Self) -> bool {
        self.is_around(other.center) && (self.radius - other.radius).abs() < SAME_CM
    }

    /// The center of the curve is at `place`.
    fn is_around(&self, place: Place) -> bool {
        distance(self.center, place) < SAME_CM
    }
}

/// The round curves of the open sketch, in its order.
///
/// # Example
/// `concentric_tool::rounds(world)[0].center`
pub(super) fn rounds(world: &BddWorld) -> Vec<Round> {
    let rows = active_sketch_entities(world).into_iter();
    let round = rows.filter(|row| ["circle", "arc", "ellipse"].contains(&row.kind.as_str()));
    let shape = |row| Round {
        center: entity_points_cm(&row)[0],
        radius: row.radius,
        kind: row.kind,
    };
    round.map(shape).collect()
}

/// The round curves of the sketch at the start of the last command.
fn start_rounds(world: &BddWorld) -> Vec<Round> {
    let round = |shape: &trace::Shape| ["circle", "arc", "ellipse"].contains(&shape.kind.as_str());
    let shapes = trace::start(world).into_iter().filter(round);
    let shapes = shapes.map(|shape| Round {
        kind: shape.kind,
        center: shape.points[0],
        radius: shape.radius,
    });
    shapes.collect()
}

/// The first curve of the kind `first` moved to the center of the first curve of the kind
/// `second`, which stayed. Both have their sizes. Two circles count in the order of the sketch.
///
/// # Example
/// `concentric_tool::first_came_to_second(world, ["circle", "ellipse"])`
pub(super) fn first_came_to_second(world: &BddWorld, kinds: [&str; 2]) {
    let before = pair_of(&start_rounds(world), kinds);
    let [first, second] = &before;
    let settled = wait_for(SETTLE_TIME, || {
        let [moved, kept] = pair_of(&rounds(world), kinds);
        let keeps_size = (moved.radius - first.radius).abs() < SAME_CM;
        (moved.is_around(second.center) && kept.is_same(second) && keeps_size).then_some(())
    });
    assert!(
        settled.is_some() && !first.is_around(second.center),
        "curves: expected the first of {before:?} at the second one, got {:?}",
        rounds(world)
    );
}

fn pair_of(rounds: &[Round], [first, second]: [&str; 2]) -> [Round; 2] {
    let nth = |kind: &str, number: usize| {
        let mut same = rounds.iter().filter(|round| round.kind == kind);
        let found = same.nth(number).cloned();
        found.unwrap_or_else(|| panic!("curves: expected {kind:?} {number}, got {rounds:?}"))
    };
    [nth(first, 0), nth(second, usize::from(first == second))]
}

/// Two round curves with separate centers are in the sketch, and no relation joins them.
///
/// # Example
/// `concentric_tool::are_separate(world, ["arc", "circle"])`
pub(super) fn are_separate(world: &BddWorld, kinds: [&str; 2]) {
    let [first, second] = pair_of(&rounds(world), kinds);
    assert!(
        !first.is_around(second.center),
        "curves: expected separate centers, got {first:?} and {second:?}"
    );
    relation_flow::has(world, CONCENTRIC, 0);
}

/// The outline of the first circle and the outline of the first ellipse, at places that no menu
/// covers.
///
/// # Example
/// `concentric_tool::circle_and_ellipse(world)`
pub(super) fn circle_and_ellipse(world: &BddWorld) -> [Target; 2] {
    let circles = rounds(world).into_iter().filter(|it| it.kind == "circle");
    let radius = circles.map(|it| it.radius).next();
    let radius = radius.expect("curves: expected a circle");
    let on_circle = [[-0.6, -0.8], [0.0, -1.0], [-1.0, 0.0], [0.8, 0.6]];
    let on_circle = on_circle.map(|part| part.map(|part| part * radius));
    [
        free_place(world, "circle", on_circle),
        free_place(world, "ellipse", ON_TURNED_ELLIPSE),
    ]
}

fn free_place(world: &BddWorld, kind: &str, reaches: [Place; 4]) -> Target {
    let [x, y] = relation_tool::center_of(world, kind);
    let areas = covered_areas(world);
    let mut places = reaches.iter().map(|reach| [x + reach[0], y + reach[1]]);
    let free = places.find(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    Target::At(free.unwrap_or_else(|| panic!("{kind}: expected a place that no menu covers")))
}

/// The ellipse has its place, its size, and its direction of the start.
///
/// # Example
/// `concentric_tool::ellipse_stays(world)`
pub(super) fn ellipse_stays(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    for reach in ON_TURNED_ELLIPSE {
        relation_flow::ellipse_reaches(world, reach, true);
    }
}

/// The ends of the straight slot: the two arcs of one size with this distance between their
/// centers, in centimeters. The lower one, or the left one when the slot is level, comes first.
///
/// # Example
/// `concentric_tool::slot_caps(world, 1.0)`
pub(super) fn slot_caps(world: &BddWorld, apart: f64) -> [Target; 2] {
    let arcs: Vec<Round> = rounds(world);
    let pairs = arcs.iter().zip(arcs.iter().skip(1));
    let mut slots = pairs.filter(|(a, b)| {
        (distance(a.center, b.center) - apart).abs() < SAME_CM
            && (a.radius - b.radius).abs() < SAME_CM
    });
    let (a, b) = slots
        .next()
        .unwrap_or_else(|| panic!("slot: expected two ends {apart} cm apart, got {arcs:?}"));
    [outer_place(a, b), outer_place(b, a)].map(Target::At)
}

/// The place on `cap` that is farthest from the other end of the slot.
fn outer_place(cap: &Round, other: &Round) -> Place {
    let apart = distance(cap.center, other.center);
    [0, 1]
        .map(|axis| cap.center[axis] + (cap.center[axis] - other.center[axis]) / apart * cap.radius)
}

#[cfg(test)]
mod tests {
    use super::{Round, outer_place, pair_of};

    fn round(kind: &str, x: f64) -> Round {
        Round {
            kind: kind.into(),
            center: [x, 0.0],
            radius: 0.5,
        }
    }

    #[test]
    fn two_circles_are_a_pair_in_their_order() {
        let rounds = [
            round("circle", 1.0),
            round("arc", 2.0),
            round("circle", 3.0),
        ];
        let centers = |kinds| pair_of(&rounds, kinds).map(|it| it.center[0]);
        assert_eq!(centers(["circle", "circle"]), [1.0, 3.0]);
        assert_eq!(centers(["arc", "circle"]), [2.0, 1.0]);
    }

    #[test]
    fn the_outer_place_is_beside_the_slot() {
        assert_eq!(
            outer_place(&round("arc", 0.0), &round("arc", 2.0)),
            [-0.5, 0.0]
        );
    }
}
