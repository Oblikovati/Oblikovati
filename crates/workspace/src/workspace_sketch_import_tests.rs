// SPDX-License-Identifier: GPL-2.0-only
//! Points, lines, and a spline from the same positions, and the unit of a drawing (#4430).

use super::{PointImportForm, add_positions, centimeters};
use oblikovati_sketch::{Sketch2D, SketchEntityId};

fn imported(form: PointImportForm) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let mut ids = (1..).map(SketchEntityId);
    let mut next = || Ok(ids.next().expect("an identity"));
    let places = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5]];
    add_positions(&mut sketch, &places, form, &mut next).expect("the import");
    sketch
}

#[test]
fn each_form_has_one_point_for_each_position() {
    let count = |form| {
        let sketch = imported(form);
        let curves = [sketch.lines().len(), sketch.splines().len()];
        (sketch.points().len(), curves)
    };
    assert_eq!(count(PointImportForm::Points), (3, [0, 0]));
    assert_eq!(count(PointImportForm::Lines), (3, [2, 0]));
    assert_eq!(count(PointImportForm::Spline), (3, [0, 1]));
}

#[test]
fn only_a_length_is_a_drawing_unit() {
    assert_eq!(centimeters("in").unwrap(), 2.54);
    let refused = centimeters("deg").unwrap_err().to_string();
    assert!(refused.contains("deg"), "{refused}");
}
