// SPDX-License-Identifier: GPL-2.0-only
//! The geometry that the scenarios of Symmetric name, found in the live sketch (#4430).

use super::relation_flow;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::world::BddWorld;

type Place = [f64; 2];

pub(super) const SYMMETRIC: &str = "Symmetric";
/// A symmetric pair shows a mark on each element and one on the axis.
pub(super) const MARKS: usize = 3;
/// Two places nearer than this, in centimeters, are one place.
const SAME_CM: f64 = 1.0e-5; // tol:test

/// The isolated points P and Q in centimeters. P is on the side of positive Y in each fixture. The
/// projected origin is not one of them.
///
/// # Example
/// `let [p, q] = symmetric_tool::point_places(world);`
pub(super) fn point_places(world: &BddWorld) -> [Place; 2] {
    let rows = active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let mut places: Vec<Place> = points.flat_map(entity_points_cm).collect();
    places.retain(|at| distance(*at, [0.0; 2]) > SAME_CM);
    places.sort_by(|a, b| b[0].total_cmp(&a[0]));
    let [p, q] = places[..] else {
        panic!("sketch: expected the isolated points P and Q, got {places:?} (cm)");
    };
    [p, q]
}

/// P, Q and the axis, in the order of the clicks.
///
/// # Example
/// `relation_flow::relate(world, SYMMETRIC, &symmetric_tool::points_and_axis(world))`
pub(super) fn points_and_axis(world: &BddWorld) -> [Target; 3] {
    let [p, q] = point_places(world).map(Target::At);
    [p, q, line_tool::curve(world, 0)]
}

/// Give each of P and Q its own Fix relation.
///
/// # Example
/// `symmetric_tool::fix_points(world)`
pub(super) fn fix_points(world: &mut BddWorld) {
    for point in point_places(world) {
        relation_flow::relate_and_leave(world, "Fix", &[Target::At(point)]);
    }
}

/// The places `a` and `b` are on two sides of the line `axis`, at the same distance from it.
///
/// # Example
/// `symmetric_tool::are_mirrored(world, [p, q], 0)`
pub(super) fn are_mirrored(world: &BddWorld, [a, b]: [Place; 2], axis: usize) {
    let [from, to] = line_tool::ends(world, axis);
    let mirrored = mirror(a, [from, to]);
    assert!(
        distance(mirrored, b) < SAME_CM && distance(a, b) > SAME_CM,
        "symmetry: expected {b:?} opposite to {a:?} about the axis {from:?} to {to:?} (cm)"
    );
}

/// The lines `pair` are symmetric about the line `axis`: each end is on the other line mirrored.
///
/// # Example
/// `symmetric_tool::lines_are_mirrored(world, [0, 1], 2)`
pub(super) fn lines_are_mirrored(world: &BddWorld, [first, second]: [usize; 2], axis: usize) {
    let axis = line_tool::ends(world, axis);
    let ends = line_tool::ends(world, first).map(|end| mirror(end, axis));
    let [from, to] = line_tool::ends(world, second);
    let length = distance(from, to);
    let beside = |at: Place| {
        ((to[0] - from[0]) * (at[1] - from[1]) - (to[1] - from[1]) * (at[0] - from[0])) / length
    };
    assert!(
        ends.iter().all(|end| beside(*end).abs() < SAME_CM),
        "symmetry: expected line {first} mirrored to {ends:?} on the line {from:?} to {to:?} (cm)"
    );
}

fn mirror(at: Place, [from, to]: [Place; 2]) -> Place {
    let along = [to[0] - from[0], to[1] - from[1]];
    let square = along[0] * along[0] + along[1] * along[1];
    let part = ((at[0] - from[0]) * along[0] + (at[1] - from[1]) * along[1]) / square;
    [0, 1].map(|axis| 2.0 * (from[axis] + part * along[axis]) - at[axis])
}

/// The view shows the two places on different sides of the level line `axis`.
///
/// # Example
/// `symmetric_tool::are_on_two_sides(world, [p, q], 0)`
pub(super) fn are_on_two_sides(world: &BddWorld, places: [Place; 2], axis: usize) {
    let height = pick::pixels_at(world, &line_tool::ends(world, axis))[0][1];
    let [a, b] = places.map(|at| pick::pixel_at(world, at)[1]);
    assert!(
        (a - height).signum() * (b - height).signum() == -1,
        "view: expected the heights {a} and {b} on two sides of the axis at {height} (pixels)"
    );
}

#[cfg(test)]
mod tests {
    use super::mirror;

    #[test]
    fn a_place_goes_to_the_other_side_of_the_axis() {
        let axis = [[1.0, 2.0], [1.0, 4.0]];
        assert_eq!(mirror([5.0, 5.0], axis), [-3.0, 5.0]);
        assert_eq!(mirror([1.0, 9.0], axis), [1.0, 9.0]);
    }
}
