// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::SPLINE_FIT_CHORD;

#[test]
fn collinear_lines_plan_straight_bridge_of_exact_gap_length() {
    let mut sketch = Sketch2D::default();
    let [p1, p2, p3, p4, l1, l2] = [1, 2, 3, 4, 5, 6].map(SketchEntityId);
    sketch.add_point(p1, [-8.2655, 0.0]).unwrap();
    sketch.add_point(p2, [-6.3058, 0.0]).unwrap();
    sketch.add_point(p3, [0.0, 0.0]).unwrap();
    sketch.add_point(p4, [2.0, 0.0]).unwrap();
    sketch.add_line(l1, [p1, p2]).unwrap();
    sketch.add_line(l2, [p3, p4]).unwrap();

    let e1 = pick_bridge_curve_end(&sketch, l1, [-6.4, 0.0]).unwrap();
    let e2 = pick_bridge_curve_end(&sketch, l2, [0.1, 0.0]).unwrap();
    assert_eq!(e1.endpoint, p2);
    assert_eq!(e2.endpoint, p3);
    let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
    assert!(plan.fit_adjustments.is_empty());
    for pt in plan.control_points {
        assert!(pt[1].abs() < 1e-12);
    }
    assert!((plan.control_points[3][0] - plan.control_points[0][0] - 6.3058).abs() < 1e-12);
}

#[test]
fn separated_arcs_pick_requested_side_and_produce_curved_bridge() {
    let mut sketch = Sketch2D::default();
    let [c1, a1, b1, arc1] = [1, 2, 3, 4].map(SketchEntityId);
    let [c2, a2, b2, arc2] = [5, 6, 7, 8].map(SketchEntityId);
    sketch.add_point(c1, [-2.0, -2.0]).unwrap();
    sketch.add_point(a1, [-3.0, -2.0]).unwrap();
    sketch.add_point(b1, [-1.0, -2.0]).unwrap();
    sketch.add_arc(arc1, c1, [a1, b1], false).unwrap();
    sketch.add_point(c2, [2.0, 2.0]).unwrap();
    sketch.add_point(a2, [1.0, 2.0]).unwrap();
    sketch.add_point(b2, [3.0, 2.0]).unwrap();
    sketch.add_arc(arc2, c2, [a2, b2], false).unwrap();

    let e1 = pick_bridge_curve_end(&sketch, arc1, [-2.9, -1.9]).unwrap();
    let e2 = pick_bridge_curve_end(&sketch, arc2, [1.1, 2.1]).unwrap();
    assert_eq!(e1.endpoint, a1);
    assert_eq!(e2.endpoint, a2);
    assert!((e1.outward_tangent[1] + 1.0).abs() < 1e-9);
    assert!((e2.outward_tangent[1] + 1.0).abs() < 1e-9);
    let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
    assert!(plan.control_points[1][1] < plan.control_points[0][1]);
}

#[test]
fn fit_spline_bridge_relaxes_unconstrained_fit_spline() {
    let mut sketch = Sketch2D::default();
    let fit_pts = [1, 2, 3, 4].map(SketchEntityId);
    for (id, pos) in fit_pts
        .into_iter()
        .zip([[-4.0, 0.0], [-3.5, 1.0], [-2.5, 0.5], [-2.0, 1.0]])
    {
        sketch.add_point(id, pos).unwrap();
    }
    let fit = SketchEntityId(10);
    sketch
        .add_spline(
            SketchSpline2D::new(
                fit,
                fit_pts.to_vec(),
                false,
                SketchSplineKind::Fit {
                    method: SPLINE_FIT_CHORD,
                },
            )
            .unwrap(),
        )
        .unwrap();
    let ctrl_pts = [5, 6, 7, 8].map(SketchEntityId);
    for (id, pos) in ctrl_pts
        .into_iter()
        .zip([[1.0, 1.0], [1.8, 0.2], [2.5, 1.5], [3.5, 1.0]])
    {
        sketch.add_point(id, pos).unwrap();
    }
    let ctrl = SketchEntityId(11);
    sketch
        .add_spline(
            SketchSpline2D::new(ctrl, ctrl_pts.to_vec(), false, SketchSplineKind::Control).unwrap(),
        )
        .unwrap();

    let e1 = pick_bridge_curve_end(&sketch, fit, [-2.1, 0.9]).unwrap();
    let e2 = pick_bridge_curve_end(&sketch, ctrl, [1.1, 0.9]).unwrap();
    let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
    assert_eq!(plan.fit_adjustments.len(), 1);
    assert_eq!(plan.fit_adjustments[0].0, fit_pts[2]);
}
