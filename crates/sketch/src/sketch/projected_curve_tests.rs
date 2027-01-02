// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const CENTER: SketchEntityId = SketchEntityId(1);
const CURVE: SketchEntityId = SketchEntityId(5);

fn with_center() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_defining_point(CENTER, [0.0, 0.0]).unwrap();
    sketch
}

#[test]
fn a_circle_becomes_an_ellipse_with_the_same_identity_and_center() {
    let mut sketch = with_center();
    sketch.add_circle(CURVE, CENTER, 2.0).unwrap();
    assert!(
        sketch
            .turn_circle_to_ellipse(CURVE, [1.0, 0.0], [0.0, 1.0])
            .is_err()
    );
    assert!(sketch.circle(CURVE).is_ok(), "an error changes nothing");
    let axis = [0.0, 1.0];
    sketch
        .turn_circle_to_ellipse(CURVE, axis, [2.0, 1.0])
        .unwrap();
    assert!(sketch.circle(CURVE).is_err());
    let ellipse = *sketch.ellipse(CURVE).unwrap();
    assert_eq!((ellipse.center(), ellipse.major_axis()), (CENTER, axis));
    sketch.set_ellipse_frame(CURVE, axis, [5.0, 3.0]).unwrap();
    assert_eq!(sketch.ellipse(CURVE).unwrap().radii(), [5.0, 3.0]);
}

#[test]
fn an_arc_direction_reports_a_change_one_time() {
    let mut sketch = with_center();
    let ends = [2, 3].map(SketchEntityId);
    sketch.add_defining_point(ends[0], [1.0, 0.0]).unwrap();
    sketch.add_defining_point(ends[1], [0.0, 1.0]).unwrap();
    sketch.add_arc(CURVE, CENTER, ends, true).unwrap();
    assert_eq!(sketch.set_arc_direction(CURVE, false), Ok(true));
    assert_eq!(sketch.set_arc_direction(CURVE, false), Ok(false));
}

#[test]
fn only_a_point_without_a_use_is_loose() {
    let mut sketch = with_center();
    sketch.add_circle(CURVE, CENTER, 2.0).unwrap();
    let loose = SketchEntityId(2);
    sketch.add_defining_point(loose, [1.0, 0.0]).unwrap();
    sketch
        .delete_loose_points([CENTER, loose].into_iter())
        .unwrap();
    assert!(sketch.point(CENTER).is_ok());
    assert!(sketch.point(loose).is_err());
}
