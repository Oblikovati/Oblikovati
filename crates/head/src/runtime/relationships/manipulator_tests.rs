// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for relationship joint manipulator strokes.

use super::*;

const FRAME: JointFrame = [[1.0, 2.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];

fn is_near(a: [f64; 3], b: [f64; 3]) -> bool {
    Vec3::dist(a, b) < 1e-9
}

#[test]
fn the_arc_goes_from_zero_to_the_angle_about_the_axis() {
    let own = Manipulator {
        frame: Some(FRAME),
        motions: (true, false),
        turn: Some(-TAU / 4.0),
        slide: Some(9.0),
        ..Default::default()
    };
    let strokes = own.strokes(0.01);
    assert_eq!(strokes.len(), 3, "a ring, an angle, its text: {strokes:?}");
    let (points, ..) = &strokes[1];
    let ends = [points[1], points[points.len() - 2]];
    assert!(is_near(ends[0], [1.0 + 0.62, 2.0, 3.0]), "{ends:?}");
    assert!(is_near(ends[1], [1.0, 2.0 - 0.62, 3.0]), "{ends:?}");
    assert_eq!(strokes[2].2, "-90.000 deg");
}

#[test]
fn the_length_is_along_the_axis_in_the_size_of_the_model() {
    let own = Manipulator {
        frame: Some(FRAME),
        motions: (false, true),
        slide: Some(0.5),
        ..Default::default()
    };
    let strokes = own.strokes(0.01);
    let (points, _, text) = &strokes[strokes.len() - 2];
    assert!(is_near(Vec3::sub(points[3], points[0]), [0.0, 0.0, 0.5]));
    assert!(text.is_empty());
    assert_eq!(strokes[strokes.len() - 1].2, "5.000 mm");
}

#[test]
fn only_a_changed_text_is_the_edited_value() {
    let old = GuiConstraintDraft::default();
    let mut new = old.clone();
    new.name = "Hinge".into();
    let mut own = Manipulator::default();
    own.follow(&old, &new);
    assert_eq!(own.edited, None);
    new.joint.linear.end = Some("5 mm".into());
    own.follow(&old, &new);
    assert_eq!(own.edited, Some((false, "5 mm".into())));
}
