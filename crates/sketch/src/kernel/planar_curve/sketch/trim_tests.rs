// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn crossed_circle_trims_upper_half_to_lower_arc() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    let p0 = SketchEntityId(3);
    let p1 = SketchEntityId(4);
    let line = SketchEntityId(5);
    sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
    sketch.add_circle(circle, center, 0.41875).unwrap();
    sketch.add_defining_point(p0, [-0.6, 0.0]).unwrap();
    sketch.add_defining_point(p1, [0.6, 0.0]).unwrap();
    sketch.add_line(line, [p0, p1]).unwrap();
    let edit = plan_sketch_trim(&sketch, circle, [0.0, 0.41875], default_trim_options())
        .unwrap()
        .expect("expected circle trim");
    match edit {
        SketchTrimEdit::CircleToArc {
            circle: id,
            start,
            end,
            counter_clockwise,
        } => {
            assert_eq!(id, circle);
            assert!(counter_clockwise);
            assert!((start[0] + 0.41875).abs() < 1e-6);
            assert!(start[1].abs() < 1e-6);
            assert!((end[0] - 0.41875).abs() < 1e-6);
            assert!(end[1].abs() < 1e-6);
        }
        other => panic!("unexpected edit {other:?}"),
    }
}

#[test]
fn controlled_line_trims_right_portion_between_boundaries() {
    let mut sketch = Sketch2D::default();
    let ids: Vec<_> = (1..=9).map(SketchEntityId).collect();
    sketch.add_defining_point(ids[0], [0.0, 0.0]).unwrap();
    sketch.add_defining_point(ids[1], [1.7022, 0.0]).unwrap();
    sketch.add_line(ids[2], [ids[0], ids[1]]).unwrap();
    sketch.add_defining_point(ids[3], [1.2767, -0.5]).unwrap();
    sketch.add_defining_point(ids[4], [1.2767, 0.5]).unwrap();
    sketch.add_line(ids[5], [ids[3], ids[4]]).unwrap();
    sketch.add_defining_point(ids[6], [1.7022, -0.5]).unwrap();
    sketch.add_defining_point(ids[7], [1.7022, 0.5]).unwrap();
    sketch.add_line(ids[8], [ids[6], ids[7]]).unwrap();
    let edit = plan_sketch_trim(&sketch, ids[2], [1.5, 0.0], default_trim_options())
        .unwrap()
        .expect("expected line trim");
    match edit {
        SketchTrimEdit::ShortenLine {
            line,
            end,
            position,
        } => {
            assert_eq!(line, ids[2]);
            assert_eq!(end, SketchLineEnd::Last);
            assert!((position[0] - 1.2767).abs() < 1e-6);
            assert!(position[1].abs() < 1e-6);
        }
        other => panic!("unexpected edit {other:?}"),
    }
}
