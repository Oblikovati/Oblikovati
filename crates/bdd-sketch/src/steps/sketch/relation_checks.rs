// SPDX-License-Identifier: GPL-2.0-only
//! The relations of the sketch geometry and what the user sees of them (#4430).

use super::constraint_settings;
use super::pick::{self, Side, Target};
use super::shared::active_sketch_index;
use super::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use super::trace;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchArgs;
use std::time::Duration;

type Place = [f64; 2];

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// Joined ends are one place. The solver gives this precision, in centimeters.
const JOINED_CM: f64 = 1.0e-4; // tol:test
/// The fields of Measure show three decimals of a millimeter.
pub(super) const SHOWN_MM: f64 = 5.0e-4; // tol:test
const JOINT: &str = "Coincident constraint";
/// The frequencies of a question. The first one is the default.
const CHOICES: [&str; 4] = [
    "Always show this message",
    "Show once per operation",
    "Suppress for this session",
    "Suppress permanently",
];
/// The relations that Relax Mode can remove.
pub(super) const REMOVAL: [&str; 12] = [
    "Coincident",
    "Collinear",
    "Concentric",
    "Fix",
    "Parallel",
    "Perpendicular",
    "Horizontal",
    "Vertical",
    "Tangent",
    "Smooth(G2)",
    "Symmetric",
    "Equal",
];

/// The view shows the mark of a joint between two curves, or it shows none.
///
/// # Example
/// `relation_checks::joint_is_there(world, true)`
pub(super) fn joint_is_there(world: &BddWorld, there: bool) {
    match there {
        true => expect::label_shown(world, JOINT),
        false => expect::text_absent(world, &[JOINT]),
    }
}

/// The sketch gets exactly `count` relations whose wire kind has `kind` in its name.
///
/// # Example
/// `relation_checks::relation_count(world, "coincident", 1)`
pub(super) fn relation_count(world: &BddWorld, kind: &str, count: usize) {
    let sketch = active_sketch_index(world);
    let kinds = || {
        let relations = assertions::sketch_constraints(world, sketch).into_iter();
        relations.map(|relation| relation.kind).collect::<Vec<_>>()
    };
    let kind = &kind.to_ascii_lowercase();
    let number = |kinds: &[String]| {
        let same = |found: &&String| found.to_ascii_lowercase().contains(kind);
        kinds.iter().filter(same).count()
    };
    let settled = wait_for(SETTLE_TIME, || (number(&kinds()) == count).then_some(()));
    assert!(
        settled.is_some(),
        "relations: expected {count} of the kind {kind:?}, got {:?}",
        kinds()
    );
}

/// A question offers its four frequencies, and it always comes again without a choice.
///
/// # Example
/// `relation_checks::offers_four_choices(world)`
pub(super) fn offers_four_choices(world: &BddWorld) {
    expect::text_shown(world, &CHOICES);
    expect::radio_chosen(world, CHOICES[0]);
}

/// A question offers the three frequencies that are not the default.
///
/// # Example
/// `relation_checks::offers_other_choices(world)`
pub(super) fn offers_other_choices(world: &BddWorld) {
    expect::text_shown(world, &CHOICES[1..]);
}

/// All relations that Relax Mode can remove are checked, or none is.
///
/// # Example
/// `relation_checks::removal_choices_are(world, false)`
pub(super) fn removal_choices_are(world: &mut BddWorld, checked: bool) {
    constraint_settings::are_checked(world, &REMOVAL, checked);
}

/// The sides of the rectangle have the green color of the geometry below the pointer.
///
/// # Example
/// `relation_checks::edges_are_green(world, [Side::Top, Side::Bottom])`
pub(super) fn edges_are_green<const N: usize>(world: &mut BddWorld, sides: [Side; N]) {
    for side in sides {
        pick::target_is_green(world, Target::Edge(side));
    }
}

/// The two ends of each line, in centimeters.
fn lines(world: &BddWorld) -> Vec<[Place; 2]> {
    let rows = active_sketch_entities(world).into_iter();
    let ends = rows.filter(|row| row.kind == "line").filter_map(|row| {
        let points = entity_points_cm(&row);
        Some([*points.first()?, *points.last()?])
    });
    ends.collect()
}

/// The ends of different lines that are at one place.
fn shared_ends(lines: &[[Place; 2]]) -> usize {
    let pairs = (0..lines.len()).flat_map(|a| (a + 1..lines.len()).map(move |b| (a, b)));
    let near = |a: usize, b: usize| {
        let of_b = |at: &Place| lines[b].iter().any(|end| distance(*at, *end) < JOINED_CM);
        lines[a].iter().filter(|at| of_b(at)).count()
    };
    pairs.map(|(a, b)| near(a, b)).sum()
}

/// Two lines have ends at one place.
///
/// # Example
/// `relation_checks::ends_overlap(world)`
pub(super) fn ends_overlap(world: &BddWorld) {
    let settled = wait_for(SETTLE_TIME, || {
        (shared_ends(&lines(world)) > 0).then_some(())
    });
    assert!(
        settled.is_some(),
        "lines: expected two ends at one place, got {:?}",
        lines(world)
    );
}

/// The outline is open: fewer pairs of ends are at one place than the outline has lines.
///
/// # Example
/// `relation_checks::has_gap(world)`
pub(super) fn has_gap(world: &BddWorld) {
    let lines = lines(world);
    let joints = shared_ends(&lines);
    assert!(
        !lines.is_empty() && joints < lines.len(),
        "outline: expected a gap, got {joints} joints of the lines {lines:?}"
    );
}

/// The radii of the circles and of the arcs, in millimeters.
fn radii(world: &BddWorld) -> Vec<f64> {
    let rows = active_sketch_entities(world).into_iter();
    let round = rows.filter(|row| row.radius > 0.0);
    round.map(|row| row.radius * 10.0).collect()
}

/// The circles and the arcs have the same radii as at the start of the command.
///
/// # Example
/// `relation_checks::keeps_radii(world)`
pub(super) fn keeps_radii(world: &BddWorld) {
    let wanted: Vec<f64> = trace::start_radii(world)
        .iter()
        .map(|radius| radius * 10.0)
        .collect();
    assert!(!wanted.is_empty(), "sketch: expected circles or arcs");
    let same = |found: &[f64]| {
        let mut pairs = found.iter().zip(&wanted);
        found.len() == wanted.len() && pairs.all(|(a, b)| (a - b).abs() < SHOWN_MM)
    };
    let settled = wait_for(SETTLE_TIME, || same(&radii(world)).then_some(()));
    assert!(
        settled.is_some(),
        "radii: expected {wanted:?} mm, got {:?} mm",
        radii(world)
    );
}

/// The sketch has a circle with each of these diameters, in millimeters.
///
/// # Example
/// `relation_checks::diameters_are(world, [4.095, 4.413])`
pub(super) fn diameters_are(world: &BddWorld, wanted: [f64; 2]) {
    let radii = radii(world);
    let has = |size: &f64| {
        radii
            .iter()
            .any(|radius| (radius * 2.0 - size).abs() < 2.0 * SHOWN_MM)
    };
    assert!(
        wanted.iter().all(has),
        "diameters: expected {wanted:?} mm, got the radii {radii:?} mm"
    );
}

/// The distance between the centers of the first two circles is the difference of their radii.
///
/// # Example
/// `relation_checks::radius_difference_is_center_distance(world)`
pub(super) fn radius_difference_is_center_distance(world: &BddWorld) {
    let rows = active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    let circles: Vec<(Place, f64)> = circles
        .filter_map(|row| Some((*entity_points_cm(row).first()?, row.radius)))
        .collect();
    let [(first, small), (second, large), ..] = circles[..] else {
        panic!("sketch: expected two circles, got {circles:?}");
    };
    let apart = distance(first, second) * 10.0;
    let difference = (small - large).abs() * 10.0;
    assert!(
        (apart - difference).abs() < 2.0 * SHOWN_MM,
        "circles: expected {difference} mm between the centers, got {apart} mm"
    );
}

/// The sketch has construction geometry and projected geometry.
///
/// # Example
/// `relation_checks::has_construction_and_reference(world)`
pub(super) fn has_construction_and_reference(world: &BddWorld) {
    let rows = active_sketch_entities(world);
    let kinds = [
        rows.iter().any(|row| row.construction),
        rows.iter().any(|row| row.reference),
    ];
    assert_eq!(kinds, [true; 2], "construction and projected geometry");
}

/// No relation or dimension of the sketch is redundant, thus no geometry is over-constrained.
///
/// # Example
/// `relation_checks::has_no_redundant_relation(world)`
pub(super) fn has_no_redundant_relation(world: &BddWorld) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index });
    let status = status.expect("sketch.constraintStatus");
    assert_eq!(status.redundant, 0, "redundant relations of the sketch");
}

/// Two free points are symmetric about a line of the sketch.
///
/// # Example
/// `relation_checks::points_are_symmetric(world)`
pub(super) fn points_are_symmetric(world: &BddWorld) {
    let rows = active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let points: Vec<Place> = points.flat_map(entity_points_cm).collect();
    let lines = lines(world);
    let pairs = points.iter().enumerate();
    let mut pairs = pairs.flat_map(|(index, a)| points[index + 1..].iter().map(move |b| (*a, *b)));
    assert!(
        pairs.any(|(a, b)| lines.iter().any(|axis| is_mirrored(a, b, *axis))),
        "points: expected two of {points:?} symmetric about one of the lines {lines:?} (cm)"
    );
}

/// The middle of `a` and `b` is on the axis, and the line between them is at a right angle to it.
fn is_mirrored(a: Place, b: Place, [from, to]: [Place; 2]) -> bool {
    let length = distance(from, to);
    let apart = distance(a, b);
    if length < JOINED_CM || apart < JOINED_CM {
        return false;
    }
    let along = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    let middle = [(a[0] + b[0]) / 2.0 - from[0], (a[1] + b[1]) / 2.0 - from[1]];
    let beside = middle[0] * along[1] - middle[1] * along[0];
    let across = (b[0] - a[0]) * along[0] + (b[1] - a[1]) * along[1];
    beside.abs() < JOINED_CM && across.abs() < JOINED_CM
}

#[cfg(test)]
mod tests {
    use super::{is_mirrored, shared_ends};

    #[test]
    fn points_on_two_sides_of_an_axis_are_symmetric() {
        let axis = [[0.0, 2.0], [0.0, 5.0]];
        assert!(is_mirrored([-1.0, 1.0], [1.0, 1.0], axis));
        assert!(!is_mirrored([-1.0, 1.0], [1.0, 2.0], axis));
        assert!(!is_mirrored([-1.0, 1.0], [2.0, 1.0], axis));
    }

    #[test]
    fn a_closed_triangle_has_three_joints() {
        let [a, b, c] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert_eq!(shared_ends(&[[a, b], [b, c], [c, a]]), 3);
        assert_eq!(shared_ends(&[[a, b], [b, c]]), 1);
    }
}
