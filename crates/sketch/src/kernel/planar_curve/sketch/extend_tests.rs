// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn line_extends_successively_to_two_vertical_boundaries() {
    let mut sketch = Sketch2D::default();
    let ids: Vec<_> = (1..=9).map(SketchEntityId).collect();
    sketch.add_defining_point(ids[0], [0.0, 0.0]).unwrap();
    sketch.add_defining_point(ids[1], [0.8511, 0.0]).unwrap();
    sketch.add_line(ids[2], [ids[0], ids[1]]).unwrap();
    sketch.add_defining_point(ids[3], [1.2767, -0.5]).unwrap();
    sketch.add_defining_point(ids[4], [1.2767, 0.5]).unwrap();
    sketch.add_line(ids[5], [ids[3], ids[4]]).unwrap();
    sketch.add_defining_point(ids[6], [1.7022, -0.5]).unwrap();
    sketch.add_defining_point(ids[7], [1.7022, 0.5]).unwrap();
    sketch.add_line(ids[8], [ids[6], ids[7]]).unwrap();

    let first = plan_sketch_extend(&sketch, ids[2], [0.75, 0.0], default_extend_options())
        .unwrap()
        .expect("expected first extension");
    assert!(matches!(
        first,
        SketchExtendEdit::ExtendLine {
            line,
            end: SketchLineEnd::Last,
            position
        } if line == ids[2] && (position[0] - 1.2767).abs() < 1e-6 && position[1].abs() < 1e-6
    ));
    let mut next = 20;
    sketch
        .apply_extend_edit(&first, &mut || {
            next += 1;
            Ok(SketchEntityId(next))
        })
        .unwrap();
    let second = plan_sketch_extend(&sketch, ids[2], [1.1, 0.0], default_extend_options())
        .unwrap()
        .expect("expected second extension");
    assert!(matches!(
        second,
        SketchExtendEdit::ExtendLine {
            line,
            end: SketchLineEnd::Last,
            position
        } if line == ids[2] && (position[0] - 1.7022).abs() < 1e-6 && position[1].abs() < 1e-6
    ));
}

#[test]
fn isolated_line_and_closed_circle_produce_no_extend_edit() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let line = SketchEntityId(3);
    let center = SketchEntityId(4);
    let circle = SketchEntityId(5);
    sketch.add_defining_point(p0, [-10.0, 0.0]).unwrap();
    sketch.add_defining_point(p1, [10.0, 0.0]).unwrap();
    sketch.add_line(line, [p0, p1]).unwrap();
    assert!(
        plan_sketch_extend(&sketch, line, [9.0, 0.0], default_extend_options())
            .unwrap()
            .is_none()
    );
    sketch.add_defining_point(center, [0.0, 5.0]).unwrap();
    sketch.add_circle(circle, center, 1.0).unwrap();
    assert!(
        plan_sketch_extend(&sketch, circle, [1.0, 5.0], default_extend_options())
            .unwrap()
            .is_none()
    );
}

#[test]
fn clockwise_arc_extends_forward_to_boundary_circle() {
    let mut sketch = Sketch2D::default();
    let r = 0.475055_f64;
    let a = (-188.83_f64).to_radians();
    let target = (-218.15_f64).to_radians();
    let dir = (-259.075_f64).to_radians();
    let cx = 0.5 * dir.cos();
    let cy = 0.5 * dir.sin();
    let tx = r * target.cos();
    let ty = r * target.sin();
    let boundary_r = (tx - cx).hypot(ty - cy);

    let arc_center = SketchEntityId(1);
    let arc_start = SketchEntityId(2);
    let arc_end = SketchEntityId(3);
    let arc = SketchEntityId(4);
    let circle_center = SketchEntityId(5);
    let circle = SketchEntityId(6);
    sketch.add_defining_point(arc_center, [0.0, 0.0]).unwrap();
    sketch.add_defining_point(arc_start, [r, 0.0]).unwrap();
    sketch
        .add_defining_point(arc_end, [r * a.cos(), r * a.sin()])
        .unwrap();
    sketch
        .add_arc(arc, arc_center, [arc_start, arc_end], false)
        .unwrap();
    sketch.add_defining_point(circle_center, [cx, cy]).unwrap();
    sketch
        .add_circle(circle, circle_center, boundary_r)
        .unwrap();

    let pick_angle = (-180.0_f64).to_radians();
    let edit = plan_sketch_extend(
        &sketch,
        arc,
        [r * pick_angle.cos(), r * pick_angle.sin()],
        default_extend_options(),
    )
    .unwrap()
    .expect("expected arc extend");
    match edit {
        SketchExtendEdit::ExtendArc {
            arc: id,
            replace_start,
            position,
        } => {
            assert_eq!(id, arc);
            assert!(!replace_start);
            assert!((position[0] - tx).abs() < 1e-5);
            assert!((position[1] - ty).abs() < 1e-5);
        }
        other => panic!("unexpected edit {other:?}"),
    }
}
