// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn line_crossed_by_lower_semicircle_plans_two_cuts() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let line = SketchEntityId(3);
    let center = SketchEntityId(4);
    let a0 = SketchEntityId(5);
    let a1 = SketchEntityId(6);
    let arc = SketchEntityId(7);
    sketch.add_defining_point(p0, [-2.0, 0.0]).unwrap();
    sketch.add_defining_point(p1, [2.0, 0.0]).unwrap();
    sketch.add_line(line, [p0, p1]).unwrap();
    sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
    sketch.add_defining_point(a0, [-1.0, 0.0]).unwrap();
    sketch.add_defining_point(a1, [1.0, 0.0]).unwrap();
    sketch.add_arc(arc, center, [a0, a1], true).unwrap();

    let plan = plan_sketch_split(&sketch, line, [0.0, 0.0], default_split_options())
        .unwrap()
        .expect("expected split plan");
    assert_eq!(plan.markers.len(), 2);
    assert!((plan.markers[0][0] + 1.0).abs() < 1e-6);
    assert!((plan.markers[1][0] - 1.0).abs() < 1e-6);
}

#[test]
fn line_with_fixed_interior_point_snaps_cut_to_point() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let line = SketchEntityId(3);
    let target = SketchEntityId(4);
    sketch.add_defining_point(p0, [-0.29835, 0.0]).unwrap();
    sketch.add_defining_point(p1, [0.29835, 0.0]).unwrap();
    sketch.add_line(line, [p0, p1]).unwrap();
    sketch.add_point(target, [-0.03605, 0.0]).unwrap();

    let plan = plan_sketch_split(&sketch, line, [-0.0360, 0.0], default_split_options())
        .unwrap()
        .expect("expected point-snapped line split");
    assert_eq!(plan.markers.len(), 1);
    assert!((plan.markers[0][0] + 0.03605).abs() < 1e-6);

    let far_pick = plan_sketch_split(&sketch, line, [0.20, 0.0], default_split_options())
        .unwrap()
        .expect("expected split at coincident point even when picked away from point");
    assert_eq!(far_pick.markers.len(), 1);
    assert!((far_pick.markers[0][0] + 0.03605).abs() < 1e-6);
}

#[test]
fn circle_with_diameter_line_splits_into_two_semicircles_and_isolated_circle_is_none() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    sketch
        .add_defining_point(center, [1.4568, -0.4085])
        .unwrap();
    sketch.add_circle(circle, center, 0.25533).unwrap();
    assert!(
        plan_sketch_split(&sketch, circle, [1.4568, -0.15317], default_split_options())
            .unwrap()
            .is_none()
    );
    let l0 = SketchEntityId(3);
    let l1 = SketchEntityId(4);
    let line = SketchEntityId(5);
    sketch.add_defining_point(l0, [1.0, -0.4085]).unwrap();
    sketch.add_defining_point(l1, [2.0, -0.4085]).unwrap();
    sketch.add_line(line, [l0, l1]).unwrap();
    let plan = plan_sketch_split(&sketch, circle, [1.4568, -0.15317], default_split_options())
        .unwrap()
        .expect("expected circle split");
    assert_eq!(plan.markers.len(), 2);
    assert!(matches!(plan.edit, SketchSplitEdit::SplitCircle { .. }));
}

#[test]
fn isolated_semicircle_produces_no_split_plan() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let start = SketchEntityId(2);
    let end = SketchEntityId(3);
    let arc = SketchEntityId(4);
    sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
    sketch.add_defining_point(start, [1.0, 0.0]).unwrap();
    sketch.add_defining_point(end, [-1.0, 0.0]).unwrap();
    sketch.add_arc(arc, center, [start, end], true).unwrap();
    assert!(
        plan_sketch_split(&sketch, arc, [0.0, 1.0], default_split_options())
            .unwrap()
            .is_none()
    );
}
