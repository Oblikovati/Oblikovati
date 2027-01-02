// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: SketchEntityId = SketchEntityId(1);
const FIT: SketchSplineKind = SketchSplineKind::Fit {
    method: SPLINE_FIT_SMOOTH,
};
const ARCH: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 2.0], [3.0, 2.0], [4.0, 0.0]];
/// The comparison of two ways to calculate one position.
const SAME: f64 = 1.0e-9;

fn sketch(points: &[[f64; 2]], kind: SketchSplineKind, closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let ids: Vec<_> = (10..).take(points.len()).map(SketchEntityId).collect();
    for (id, at) in ids.iter().zip(points) {
        sketch.add_defining_point(*id, *at).unwrap();
    }
    let spline = SketchSpline2D::new(SPLINE, ids, closed, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch
}

fn curve(sketch: &Sketch2D) -> PlanarSplineDefinition {
    let authored = sketch.spline(SPLINE).unwrap();
    let resolved = spline::resolve(&sketch.read_index(), authored, f64::MAX).unwrap();
    spline_geometry(&resolved).unwrap().clone()
}

fn at(sketch: &Sketch2D, parameter: f64) -> [f64; 2] {
    let sample = evaluate_planar_spline(&curve(sketch), parameter, 0.0);
    sample.unwrap().position
}

fn distance([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> f64 {
    (ax - bx).hypot(ay - by)
}

fn inserted(sketch: &Sketch2D, pick: [f64; 2]) -> (Sketch2D, SketchSplineInsertion) {
    let plan = plan_spline_insertion(sketch, SPLINE, pick).unwrap();
    let mut after = sketch.clone();
    after
        .insert_spline_point(SPLINE, SketchEntityId(90), &plan)
        .unwrap();
    (after, plan)
}

#[test]
fn a_new_fit_point_is_on_the_curve_in_its_span() {
    let before = sketch(&ARCH, FIT, false);
    let (after, plan) = inserted(&before, at(&before, 0.5));
    assert_eq!(plan.index, 2);
    assert!(plan.moved.is_empty());
    assert!(distance(plan.position, at(&before, 0.5)) < SAME);
    assert_eq!(after.spline(SPLINE).unwrap().points().len(), 5);
}

#[test]
fn a_pick_on_a_fit_point_keeps_the_points_apart() {
    let before = sketch(&ARCH, FIT, false);
    for (pick, index) in [(ARCH[0], 1), (ARCH[3], 3)] {
        let (after, plan) = inserted(&before, pick);
        assert_eq!(plan.index, index);
        assert!(distance(plan.position, pick) > 0.01, "{plan:?}");
        curve(&after);
    }
}

#[test]
fn the_last_span_of_a_closed_fit_curve_gets_a_point() {
    let before = sketch(&ARCH, FIT, true);
    let definition = curve(&before);
    let end = flat_knots(&definition)[definition.poles.len()];
    let (_, plan) = inserted(&before, at(&before, end - 0.05));
    assert_eq!(plan.index, 4);
}

#[test]
fn one_more_vertex_keeps_a_curve_with_few_vertices() {
    for points in [&ARCH[..2], &ARCH[..3]] {
        for share in [0.2, 0.8] {
            let before = sketch(points, SketchSplineKind::Control, false);
            let (after, _) = inserted(&before, at(&before, share));
            for step in 0..=10 {
                let t = f64::from(step) / 10.0;
                assert!(distance(at(&before, t), at(&after, t)) < SAME, "{t}");
            }
        }
    }
}

#[test]
fn a_knot_in_the_middle_keeps_a_curve_with_one_span() {
    let before = sketch(&ARCH, SketchSplineKind::Control, false);
    let (after, plan) = inserted(&before, at(&before, 0.5));
    assert_eq!(plan.index, 2);
    for step in 0..=10 {
        let t = f64::from(step) / 10.0;
        assert!(distance(at(&before, t), at(&after, t)) < SAME, "{t}");
    }
}

#[test]
fn a_closed_control_polygon_gets_a_vertex_between_its_neighbors() {
    let before = sketch(&ARCH, SketchSplineKind::Control, true);
    let definition = curve(&before);
    let knots = flat_knots(&definition);
    for span in 3..7 {
        let middle = (knots[span] + knots[span + 1]) / 2.0;
        let (after, plan) = inserted(&before, at(&before, middle));
        assert_eq!(plan.index, (span - 2) % 4 + 1);
        assert_eq!(plan.moved.len(), 2);
        curve(&after);
    }
}

#[test]
fn a_held_vertex_stays() {
    let mut before = sketch(&ARCH, SketchSplineKind::Control, false);
    let ends = [SketchEntityId(11), SketchEntityId(10)];
    before.add_line(SketchEntityId(40), ends).unwrap();
    let (after, plan) = inserted(&before, at(&before, 0.5));
    assert_eq!(plan.moved.len(), 1);
    assert_eq!(after.point(ends[0]).unwrap().position, ARCH[1]);
}

#[test]
fn a_curve_that_is_not_a_spline_is_refused() {
    let mut sketch = sketch(&ARCH, FIT, false);
    let line = SketchEntityId(40);
    let ends = [SketchEntityId(10), SketchEntityId(11)];
    sketch.add_line(line, ends).unwrap();
    let refused = plan_spline_insertion(&sketch, line, [0.0; 2]).unwrap_err();
    assert!(refused.to_string().contains("owned parent spline"));
}
