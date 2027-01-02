// SPDX-License-Identifier: GPL-2.0-only
//! The end of an interpolation spline has the curvature that the kernel draws.

use super::super::outward_shape;
use crate::{
    kernel::planar_curve::{sample_planar_curvature, sketch::resolve_sketch_curve},
    parameter::ParameterCollection,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchSpline2D,
        SketchSplineKind,
    },
    units::UnitsOfMeasure,
};
use oblikovati_api::types::{SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET};
use oblikovati_solve::nonlinear::SolveOptions;

const METHODS: [oblikovati_api::types::SplineFitMethod; 3] =
    [SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET];
const SAME: f64 = 1.0e-8; // tol:test
const PLACES: [[f64; 2]; 7] = [
    [2.0, 0.0],
    [2.8, -0.9],
    [3.9, -0.4],
    [4.8, 0.6],
    [6.0, 0.9],
    [7.0, 0.0],
    [7.5, 1.5],
];

fn add(sketch: &mut Sketch2D, id: u64, kind: SketchSplineKind, places: &[[f64; 2]]) {
    let ids: Vec<_> = (id + 1..).take(places.len()).map(SketchEntityId).collect();
    for (point, place) in ids.iter().zip(places) {
        sketch.add_defining_point(*point, *place).unwrap();
    }
    let spline = SketchSpline2D::new(SketchEntityId(id), ids, false, kind).unwrap();
    sketch.add_spline(spline).unwrap();
}

/// The signed curvature that leaves the drawn curve at one of its ends.
fn drawn(sketch: &Sketch2D, id: SketchEntityId, at_end: bool, tangent: [f64; 2]) -> f64 {
    let curve = resolve_sketch_curve(sketch, id).unwrap();
    let stations = sample_planar_curvature(&curve, 4).unwrap();
    let station = if at_end {
        stations.last()
    } else {
        stations.first()
    };
    let [x, y] = station.unwrap().curvature;
    tangent[0] * y - tangent[1] * x
}

#[test]
fn both_ends_have_the_curvature_of_the_kernel_for_each_method_and_length() {
    for method in METHODS {
        for count in 3..=PLACES.len() {
            let mut sketch = Sketch2D::default();
            add(
                &mut sketch,
                10,
                SketchSplineKind::Fit { method },
                &PLACES[..count],
            );
            for at_end in [false, true] {
                let id = SketchEntityId(10);
                let (tangent, curvature) = outward_shape(&sketch, id, at_end).unwrap();
                let wanted = drawn(&sketch, id, at_end, tangent);
                assert!(
                    (curvature - wanted).abs() < SAME,
                    "{method:?}, {count} points, end {at_end}: expected {wanted}, got {curvature}"
                );
            }
        }
    }
}

/// The adjacent splines A and B of smooth-09.
fn arch_and_free_spline() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_CHORD,
    };
    add(
        &mut sketch,
        10,
        kind,
        &[[-4.0, 0.0], [-2.0, 2.0], [0.0, 0.0]],
    );
    add(&mut sketch, 20, kind, &[[0.0, 0.0], [2.0, 0.5], [4.0, 2.0]]);
    let points = [13, 21].map(SketchEntityId);
    let curves = [10, 20].map(SketchEntityId);
    let join = PlanarConstraint::Coincident { points };
    sketch.add_constraint(SketchConstraintId(1), join).unwrap();
    let smooth = PlanarConstraint::Smooth { curves };
    sketch
        .add_constraint(SketchConstraintId(2), smooth)
        .unwrap();
    sketch
}

/// #4430: the last fit point of B went from (4, 2) to (-15, -10).
#[test]
fn the_free_spline_stays_near_its_drawn_shape() {
    let sketch = arch_and_free_spline();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let curves = [10, 20].map(SketchEntityId);
    let solved = sketch
        .solve_preserving_smooth(&parameters, &[], curves, SolveOptions::default())
        .unwrap()
        .expect("a smooth join");
    let places = [22, 23].map(|id| solved.point(SketchEntityId(id)).unwrap().position);
    let way = |now: [f64; 2], old: [f64; 2]| (now[0] - old[0]).hypot(now[1] - old[1]);
    let ways = [way(places[0], [2.0, 0.5]), way(places[1], [4.0, 2.0])];
    // B has a length of 4.6 cm, and it turns to the other side of the tangent of A.
    assert!(
        ways.iter().all(|way| *way < 9.0),
        "expected near points, got {places:?}"
    );
    for (id, place) in [(11, [-4.0, 0.0]), (12, [-2.0, 2.0]), (13, [0.0, 0.0])] {
        let now = solved.point(SketchEntityId(id)).unwrap().position;
        assert!(
            way(now, place) < SAME,
            "expected A in its place, got {now:?}"
        );
    }
}

/// The two splines with a Fix relation on each of their points.
fn fixed_splines(mut sketch: Sketch2D) -> Sketch2D {
    let points = sketch.points().to_vec();
    // The last point of A is coincident with the first point of B, thus one Fix holds both.
    let free = points.iter().filter(|point| point.id != SketchEntityId(21));
    for (id, point) in (30..).map(SketchConstraintId).zip(free) {
        let (point, position) = (point.id, point.position);
        let hold = PlanarConstraint::Fix { point, position };
        sketch.add_constraint(id, hold).unwrap();
    }
    sketch
}

/// Smooth-11: the join is smooth, thus fixed fit points leave a place for the relation.
#[test]
fn a_smooth_join_of_fixed_splines_is_not_over_constrained() {
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let curves = [10, 20].map(SketchEntityId);
    let options = SolveOptions::default();
    let solve =
        |sketch: &Sketch2D| sketch.solve_preserving_smooth(&parameters, &[], curves, options);
    let redundant = |sketch: &Sketch2D| {
        let structure = sketch.analyze(&parameters, options.rank_tolerance);
        structure.unwrap().redundant_equations
    };
    let smooth = solve(&arch_and_free_spline()).unwrap();
    let fixed = fixed_splines(smooth.expect("a smooth join"));
    assert_eq!(redundant(&fixed), 0);
    let solved = solve(&fixed).unwrap().expect("the same smooth join");
    assert_eq!(solved.points(), fixed.points());
    // A corner between fixed splines stays a conflict.
    let corner = fixed_splines(arch_and_free_spline());
    assert_eq!(redundant(&corner), 2);
    assert!(solve(&corner).unwrap().is_none());
}
