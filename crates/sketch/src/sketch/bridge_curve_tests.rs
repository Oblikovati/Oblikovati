// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::SPLINE_FIT_CHORD;

// tol:test
const NEAR: f64 = 1.0e-9; // tol:test
const SOLVED: f64 = 1.0e-6; // tol:test

const BRIDGE: SketchEntityId = SketchEntityId(100);

fn with_points(places: &[[f64; 2]]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, place) in (1..).zip(places) {
        sketch
            .add_defining_point(SketchEntityId(id), *place)
            .unwrap();
    }
    sketch
}

fn sources([first, second]: [u64; 2], picks: [[f64; 2]; 2]) -> SketchBridgeSources {
    [
        (SketchEntityId(first), picks[0]),
        (SketchEntityId(second), picks[1]),
    ]
}

fn connect(sketch: &mut Sketch2D, curves: [u64; 2], picks: [[f64; 2]; 2]) -> Vec<SketchEntityId> {
    let mut next = BRIDGE.0;
    let ids = || {
        next += 1;
        Ok(SketchEntityId(next - 1))
    };
    let made = sketch.insert_bridge_curve(
        sources(curves, picks),
        false,
        (&ParameterCollection::new(Default::default()), &[]),
        ids,
    );
    let (bridge, vertices) = made.unwrap();
    assert_eq!(bridge, BRIDGE);
    vertices
}

/// The bridge has the direction and the curvature of both sources, and one relation at each join.
fn has_smooth_joins(sketch: &Sketch2D, curves: [u64; 2], picks: [[f64; 2]; 2]) {
    for (curve, pick) in curves.into_iter().zip(picks) {
        let source = pick_bridge_curve_end(sketch, SketchEntityId(curve), pick).unwrap();
        let bridge = pick_bridge_curve_end(sketch, BRIDGE, pick).unwrap();
        assert_eq!(source.endpoint, bridge.endpoint);
        // The two outward directions are opposite, thus the turn has the opposite sign too.
        for axis in 0..2 {
            let sum = source.outward_tangent[axis] + bridge.outward_tangent[axis];
            assert!(sum.abs() < SOLVED, "{source:?} {bridge:?}");
        }
        let turn = source.curvature + bridge.curvature;
        assert!(turn.abs() < SOLVED, "{source:?} {bridge:?}");
        let relation = PlanarConstraint::Smooth {
            curves: [SketchEntityId(curve), BRIDGE],
        };
        let relations = sketch.constraints().iter();
        assert_eq!(relations.filter(|row| row.relation == relation).count(), 1);
    }
}

fn separated_arcs() -> Sketch2D {
    let [lower, upper] = [[-2.0, -2.0], [2.0, 2.0]];
    let around = |[x, y]: [f64; 2]| [[x, y], [x - 1.0, y], [x + 1.0, y]];
    let mut sketch = with_points(&[around(lower), around(upper)].concat());
    for (arc, center) in [(10, 1), (11, 4)] {
        let [center, start, end] = [center, center + 1, center + 2].map(SketchEntityId);
        sketch
            .add_arc(SketchEntityId(arc), center, [start, end], false)
            .unwrap();
    }
    sketch
}

/// The splines of the fixture spline-pair-41.
fn spline_pair() -> Sketch2D {
    let mut sketch = with_points(&[
        [-4.0, 0.0],
        [-3.5, 1.0],
        [-2.5, 0.5],
        [-2.0, 1.0],
        [1.0, 1.0],
        [1.8, 0.2],
        [2.5, 1.5],
        [3.5, 1.0],
    ]);
    let fit = SketchSplineKind::Fit {
        method: SPLINE_FIT_CHORD,
    };
    for (id, first, kind) in [(10, 1, fit), (11, 5, SketchSplineKind::Control)] {
        let points = (first..first + 4).map(SketchEntityId).collect();
        let spline = SketchSpline2D::new(SketchEntityId(id), points, false, kind).unwrap();
        sketch.add_spline(spline).unwrap();
    }
    sketch
}

#[test]
fn two_collinear_lines_get_a_straight_bridge_of_the_gap_length() {
    let mut sketch = with_points(&[[-8.2655, 0.0], [-6.3058, 0.0], [0.0, 0.0], [2.0, 0.0]]);
    let [a, b, c, d] = [1, 2, 3, 4].map(SketchEntityId);
    sketch.add_line(SketchEntityId(10), [a, b]).unwrap();
    sketch.add_line(SketchEntityId(11), [c, d]).unwrap();
    let picks = [[-6.4, 0.0], [0.1, 0.0]];
    let vertices = connect(&mut sketch, [10, 11], picks);
    assert_eq!((vertices.len(), vertices[0], vertices[3]), (4, b, c));
    let places: Vec<_> = vertices
        .iter()
        .map(|id| sketch.point(*id).unwrap().position)
        .collect();
    assert!(places.iter().all(|place| place[1].abs() < NEAR));
    assert!(places.windows(2).all(|pair| pair[0][0] < pair[1][0]));
    has_smooth_joins(&sketch, [10, 11], picks);
}

#[test]
fn a_bridge_between_arcs_keeps_the_arcs_and_their_curvature() {
    for picks in [[[-2.9, -1.9], [1.1, 2.1]], [[-1.1, -1.9], [2.9, 2.1]]] {
        let mut sketch = separated_arcs();
        let before = sketch.points().to_vec();
        let vertices = connect(&mut sketch, [10, 11], picks);
        assert_eq!(vertices.len(), 6, "four vertices cannot turn both ways");
        assert_eq!(sketch.points()[..before.len()], before);
        has_smooth_joins(&sketch, [10, 11], picks);
    }
}

#[test]
fn a_free_fit_spline_adapts_and_the_sketch_keeps_its_freedoms() {
    let mut sketch = spline_pair();
    let before = sketch.points().to_vec();
    let picks = [[-2.1, 0.9], [1.1, 0.9]];
    let vertices = connect(&mut sketch, [10, 11], picks);
    assert_eq!(vertices.len(), 4, "a bridge without a freedom of its own");
    has_smooth_joins(&sketch, [10, 11], picks);
    let moved = sketch.points().iter().zip(&before);
    let moved: Vec<u64> = moved
        .filter(|(now, old)| distance(now.position, old.position) > SOLVED)
        .map(|(now, _)| now.id.0)
        .collect();
    assert!(
        !moved.is_empty() && moved.iter().all(|id| [2, 3].contains(id)),
        "{moved:?}"
    );
}

#[test]
fn a_bridge_needs_two_different_open_curves() {
    let mut sketch = separated_arcs();
    let picks = [[-3.0, -2.0], [-1.0, -2.0]];
    let same = sketch.insert_bridge_curve(
        sources([10, 10], picks),
        false,
        (&ParameterCollection::new(Default::default()), &[]),
        || panic!("expected no new identity"),
    );
    assert!(
        same.unwrap_err()
            .to_string()
            .contains("two distinct open curves")
    );
    let point = pick_bridge_curve_end(&sketch, SketchEntityId(1), [0.0; 2]);
    assert!(
        point
            .unwrap_err()
            .to_string()
            .contains("expected an open line")
    );
}

#[test]
fn a_bridge_does_not_move_a_projected_or_a_fixed_fit_spline() {
    let picks = [[-2.1, 0.9], [1.1, 0.9]];
    let sheet = ParameterCollection::new(Default::default());
    let nearest = SketchEntityId(3);
    let mut fixed = spline_pair();
    let position = fixed.point(nearest).unwrap().position;
    let relation = PlanarConstraint::Fix {
        point: nearest,
        position,
    };
    fixed
        .add_constraint(SketchConstraintId(50), relation)
        .unwrap();
    for (mut sketch, projected) in [(spline_pair(), vec![nearest]), (fixed, Vec::new())] {
        let before = sketch.points().to_vec();
        let mut next = BRIDGE.0;
        let ids = || {
            next += 1;
            Ok(SketchEntityId(next - 1))
        };
        let context = (&sheet, projected.as_slice());
        let made = sketch.insert_bridge_curve(sources([10, 11], picks), false, context, ids);
        assert_eq!(made.unwrap().1.len(), 6);
        assert_eq!(sketch.points()[..before.len()], before);
        has_smooth_joins(&sketch, [10, 11], picks);
    }
}
