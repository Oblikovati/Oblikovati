// SPDX-License-Identifier: GPL-2.0-only
//! Geometry checks of the curves that the saved-document audit steps make (#4405).

use super::super::{
    assertions::assert_feature_healthy,
    geometry_probe::{
        Point3, SAME_POINT_CM, cubic_point, distance, edge_samples, feature_body, gaps, largest,
        nearest_on_surface,
    },
    shared::create_cv_curve,
};
use crate::world::BddWorld;

/// Number of places at which a curve is compared with its expected shape.
const SAMPLES: usize = 13;

/// Control vertices in cm of the curve that the free curve is aligned to.
const REFERENCE_CVS: [Point3; 4] = [
    [10.0, 0.0, 0.0],
    [13.0, 1.0, 0.0],
    [16.0, 1.0, 0.0],
    [20.0, 0.0, 0.0],
];

/// Points at equal angles on an arc about the origin in the XY plane, from the X axis.
///
/// # Example
/// `let quarter = arc_points(1.5, 90.0, 5);`
pub(super) fn arc_points(radius: f64, sweep_deg: f64, count: usize) -> Vec<Point3> {
    let step = sweep_deg.to_radians() / (count - 1) as f64;
    let at = |i: usize| (step * i as f64).sin_cos();
    (0..count)
        .map(|i| [radius * at(i).1, radius * at(i).0, 0.0])
        .collect()
}

/// The curve `name` is an arc of `radius` cm about the origin that starts on the X axis.
///
/// # Example
/// `assert_arc(world, "AuditKpArc15", 1.5, 200.0);`
pub(super) fn assert_arc(world: &BddWorld, name: &str, radius: f64, sweep_deg: f64) {
    let places = edge_samples(world, name, 0, SAMPLES);
    let off = |p: &Point3| (p[0].hypot(p[1]) - radius).abs().max(p[2].abs());
    let gap = largest(&places.iter().map(off).collect::<Vec<_>>());
    assert!(gap <= SAME_POINT_CM, "{name}: {gap} cm off radius {radius}");
    // The middle place tells a sweep from its complement, which has the same ends.
    let wanted = arc_points(radius, sweep_deg, 3);
    let read = [places[0], places[SAMPLES / 2], places[SAMPLES - 1]];
    assert_same_places(name, &read, &wanted);
}

/// The curve `name` is one full circle of `radius` cm about the origin in the XY plane. The
/// kernel selects the place on the circle where the curve starts.
///
/// # Example
/// `assert_circle(world, "AuditKpCircle10", 1.0);`
pub(super) fn assert_circle(world: &BddWorld, name: &str, radius: f64) {
    let places = edge_samples(world, name, 0, 5);
    let [x, y, _] = places[0];
    let wanted = [[x, y], [-y, x], [-x, -y], [y, -x], [x, y]].map(|[x, y]| [x, y, 0.0]);
    let off = (x.hypot(y) - radius).abs();
    assert!(off <= SAME_POINT_CM, "{name}: {off} cm off radius {radius}");
    assert_same_places(name, &places, &wanted);
}

fn assert_same_places(name: &str, read: &[Point3], wanted: &[Point3]) {
    assert!(
        largest(&gaps(read, wanted)) <= SAME_POINT_CM,
        "{name}: expected the points {wanted:?}, got {read:?}"
    );
}

/// The curve `name` is the straight line between two points, with an even parameter.
///
/// # Example
/// `assert_line(world, "LineA", [0.0; 3], [2.0, 0.0, 0.0]);`
pub(super) fn assert_line(world: &BddWorld, name: &str, start: Point3, end: Point3) {
    let middle = std::array::from_fn(|axis| (start[axis] + end[axis]) / 2.0);
    let read = edge_samples(world, name, 0, 3);
    assert_same_places(name, &read, &[start, middle, end]);
}

/// Make the second free curve, which the alignment must not change.
///
/// # Example
/// `create_reference_curve(world);`
pub(super) fn create_reference_curve(world: &mut BddWorld) {
    create_cv_curve(world, "FreeCrvRef", &REFERENCE_CVS);
}

/// The curve `name` is the single-span cubic with the control vertices `cvs`.
///
/// # Example
/// `assert_cubic(world, "LineA", &FILLET_LINE_A);`
pub(super) fn assert_cubic(world: &BddWorld, name: &str, cvs: &[Point3; 4]) {
    let read = edge_samples(world, name, 0, SAMPLES);
    let step = 1.0 / (SAMPLES - 1) as f64;
    let wanted: Vec<_> = (0..SAMPLES)
        .map(|i| cubic_point(cvs, step * i as f64))
        .collect();
    assert_same_places(name, &read, &wanted);
}

/// The second free curve has the shape that it had when it was made.
///
/// # Example
/// `assert_reference_unchanged(world);`
pub(super) fn assert_reference_unchanged(world: &BddWorld) {
    assert_cubic(world, "FreeCrvRef", &REFERENCE_CVS);
}

/// The end of the first free curve moved to the start of the second free curve.
///
/// # Example
/// `assert_end_on_reference(world);`
pub(super) fn assert_end_on_reference(world: &BddWorld) {
    assert_feature_healthy(world, "FreeCrvAligned");
    let places = edge_samples(world, "FreeCrvAligned", 0, 2);
    assert_same_places("FreeCrvAligned", &places[1..], &REFERENCE_CVS[..1]);
}

/// The projected curve lies on the patch, straight below the source curve.
///
/// # Example
/// `assert_projected_below_source(world);`
pub(super) fn assert_projected_below_source(world: &BddWorld) {
    let projected = edge_samples(world, "ProjectedFreeCurve", 0, SAMPLES);
    let source = edge_samples(world, "ProjSourceCurve", 0, SAMPLES);
    let (gap, _) = nearest_on_surface(world, "ProjPatch", &projected);
    assert!(
        gap <= SAME_POINT_CM,
        "projected curve {gap} cm off the patch"
    );
    let ends = |places: &[Point3]| [places[0], places[SAMPLES - 1]].map(|p| [p[0], p[1], 0.0]);
    assert_same_places("ProjectedFreeCurve", &ends(&projected), &ends(&source));
}

/// Signs of X and Y of the middle of the curve `name`, thus its quadrant.
///
/// # Example
/// `let picked = quadrant(world, "CurveFilletQuad");`
pub(super) fn quadrant(world: &BddWorld, name: &str) -> [bool; 2] {
    let middle = edge_samples(world, name, 0, 3)[1];
    assert!(
        middle[0].abs() > SAME_POINT_CM && middle[1].abs() > SAME_POINT_CM,
        "{name}: expected the middle inside a quadrant, got {middle:?}"
    );
    [middle[0] > 0.0, middle[1] > 0.0]
}

/// All edges of the body of `name` stay in, and reach, the box from `low` to `high`.
///
/// # Example
/// `assert_edge_box(world, "SetA", [0.0; 3], [10.0, 10.0, 0.0]);`
pub(super) fn assert_edge_box(world: &BddWorld, name: &str, low: Point3, high: Point3) {
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let places: Vec<_> = (0..count)
        .flat_map(|index| edge_samples(world, name, index, SAMPLES))
        .collect();
    let bound = |pick: fn(f64, f64) -> f64, from: f64| -> Point3 {
        std::array::from_fn(|axis| places.iter().map(|p| p[axis]).fold(from, pick))
    };
    let read = [
        bound(f64::min, f64::INFINITY),
        bound(f64::max, f64::NEG_INFINITY),
    ];
    assert!(
        distance(read[0], low) <= SAME_POINT_CM && distance(read[1], high) <= SAME_POINT_CM,
        "{name}: expected edges in the box {low:?}..{high:?}, got {read:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_points_go_from_the_x_axis_to_the_sweep_angle() {
        let half = arc_points(2.0, 180.0, 3);
        let wanted = [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [-2.0, 0.0, 0.0]];
        assert!(largest(&gaps(&half, &wanted)) < 1e-12, "{half:?}");
    }

    #[test]
    #[should_panic(expected = "expected the points")]
    fn a_moved_point_is_refused() {
        assert_same_places("Line1", &[[0.0, 0.0, 0.0]], &[[0.0, 0.0, 0.1]]);
    }
}
