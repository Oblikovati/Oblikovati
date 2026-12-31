// SPDX-License-Identifier: GPL-2.0-only
//! The curves of a drawing in a sketch: the points, the relations, and the freedom that stays (#4430).

use crate::{
    SketchToolSlice,
    sketch::{Sketch2D, SketchEntityId, SketchError},
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterCollection;

fn line([x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> String {
    format!("0\nLINE\n10\n{x0}\n20\n{y0}\n11\n{x1}\n21\n{y1}\n")
}

/// A rectangle of 20 by 10 and a circle beside it.
fn rectangle_and_circle() -> String {
    let corners = [
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];
    let sides: String = corners
        .windows(2)
        .map(|ends| line(ends[0], ends[1]))
        .collect();
    format!("{sides}0\nCIRCLE\n10\n30\n20\n5\n40\n3\n0\nEOF\n")
}

fn insert(drawing: &str, options: [bool; 2]) -> Result<Sketch2D, SketchError> {
    let mut sketch = Sketch2D::default();
    let mut ids = (1..).map(SketchEntityId);
    let mut next = || Ok(ids.next().expect("an identity"));
    let source = (drawing.as_bytes(), 0.1);
    SketchToolSlice::insert_drawing(&mut sketch, source, options, &mut next)?;
    Ok(sketch)
}

fn freedom(sketch: &Sketch2D) -> usize {
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let structure = sketch.analyze(&parameters, 1e-9).expect("an analysis");
    structure.degrees_of_freedom
}

#[test]
fn the_curves_have_the_size_of_the_drawing_unit() {
    let sketch = insert(&rectangle_and_circle(), [false; 2]).unwrap();
    assert_eq!((sketch.lines().len(), sketch.points().len()), (4, 9));
    let circle = &sketch.circles()[0];
    assert!((circle.radius - 0.3).abs() < 1e-12);
    let center = sketch.point(circle.center).unwrap().position;
    assert!((center[0] - 3.0).abs() < 1e-12 && (center[1] - 0.5).abs() < 1e-12);
    assert_eq!(freedom(&sketch), 19);
}

#[test]
fn joined_ends_are_one_point() {
    let sketch = insert(&rectangle_and_circle(), [true, false]).unwrap();
    assert_eq!(sketch.points().len(), 5);
    assert_eq!(freedom(&sketch), 11);
}

#[test]
fn related_sides_keep_their_right_angles_without_a_repeated_relation() {
    let sketch = insert(&rectangle_and_circle(), [true, true]).unwrap();
    assert_eq!(sketch.constraints().len(), 3);
    assert_eq!(
        freedom(&sketch),
        8,
        "5 for the rectangle and 3 for the circle"
    );
}

#[test]
fn a_smooth_join_of_a_line_and_an_arc_is_tangent() {
    let arc = "0\nARC\n10\n10\n20\n5\n40\n5\n50\n270\n51\n0\n0\nEOF\n";
    let smooth = format!("{}{arc}", line([0.0, 0.0], [10.0, 0.0]));
    assert_eq!(
        insert(&smooth, [true, true]).unwrap().constraints().len(),
        1
    );
    let sharp = format!("{}{arc}", line([0.0, 3.0], [10.0, 0.0]));
    assert!(
        insert(&sharp, [true, true])
            .unwrap()
            .constraints()
            .is_empty()
    );
}

#[test]
fn a_file_without_a_curve_is_refused() {
    let refused = insert("0\nEOF\n", [false; 2]).unwrap_err();
    assert!(refused.to_string().contains("at least one LINE"));
}
