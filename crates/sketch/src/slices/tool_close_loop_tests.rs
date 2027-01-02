// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::RecipeIdAllocator;

/// Three separate lines around a triangle; the last end is `gap` centimeters from the start.
fn triangle(gap: f64) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let corners = [[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]];
    for (side, first) in [1, 4, 7].into_iter().enumerate() {
        let [start, end, line] = [first, first + 1, first + 2].map(SketchEntityId);
        let mut to = corners[(side + 1) % 3];
        to[1] += if side == 2 { gap } else { 0.0 };
        sketch.add_point(start, corners[side]).unwrap();
        sketch.add_point(end, to).unwrap();
        sketch.add_line(line, [start, end]).unwrap();
    }
    sketch
}

/// The number of relations after Close Loop on `curves`.
fn relations(sketch: &mut Sketch2D, curves: &[u64]) -> Result<usize, String> {
    let picks = curves.iter().map(u64::to_string).collect();
    let values = [("entities".to_owned(), PanelValue::Selection(picks))].into();
    let used: Vec<u64> = (1..=20).collect();
    let mut ids = RecipeIdAllocator::restore(None, &used).unwrap();
    let sheet = ParameterSheet::new(Default::default());
    let tool = SketchToolSlice::new(SketchToolKind::CloseLoop);
    tool.edit_sketch(&values, sketch, &sheet, &mut ids, None)
        .map_err(|cause| cause.to_string())?;
    Ok(sketch.constraints().len())
}

#[test]
fn ends_at_one_place_become_corners_one_time() {
    let mut sketch = triangle(0.0);
    assert_eq!(relations(&mut sketch, &[3, 6, 9]), Ok(3));
    assert_eq!(relations(&mut sketch, &[3, 6, 9]), Ok(3));
}

#[test]
fn a_gap_and_a_curve_that_is_not_selected_stay() {
    let mut sketch = triangle(0.2);
    let before = sketch.point(SketchEntityId(8)).unwrap().position;
    assert_eq!(relations(&mut sketch, &[3, 6, 9]), Ok(2));
    assert_eq!(sketch.point(SketchEntityId(8)).unwrap().position, before);
    assert_eq!(relations(&mut triangle(0.0), &[3, 6]), Ok(1));
}

#[test]
fn a_circle_is_no_part_of_a_loop() {
    let mut sketch = triangle(0.0);
    sketch.add_point(SketchEntityId(10), [9.0, 9.0]).unwrap();
    sketch
        .add_circle(SketchEntityId(11), SketchEntityId(10), 1.0)
        .unwrap();
    let refused = relations(&mut sketch, &[3, 11]).unwrap_err();
    assert!(refused.contains("got entity 11"), "{refused}");
    assert!(sketch.constraints().is_empty());
}
