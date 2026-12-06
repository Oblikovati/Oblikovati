// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn next_id(counter: &mut u64) -> impl FnMut() -> Result<SketchEntityId, RecipeIdError> + '_ {
    move || {
        *counter += 1;
        Ok(SketchEntityId(*counter))
    }
}

#[test]
fn split_line_with_two_cuts_creates_three_collinear_segments() {
    let mut sketch = Sketch2D::default();
    let start = SketchEntityId(1);
    let end = SketchEntityId(2);
    let line = SketchEntityId(3);
    sketch.add_defining_point(start, [-2.0, 0.0]).unwrap();
    sketch.add_defining_point(end, [2.0, 0.0]).unwrap();
    sketch.add_line(line, [start, end]).unwrap();
    let mut ids = 10;
    let report = sketch
        .apply_split_edit(
            &SketchSplitEdit::SplitLine {
                line,
                cuts: vec![[-1.0, 0.0], [1.0, 0.0]],
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert_eq!(sketch.lines().len(), 3);
    assert_eq!(report.created_curves.len(), 2);
    assert_eq!(report.junction_points.len(), 2);
    assert_eq!(sketch.lines()[0].endpoints[1], report.junction_points[0]);
    assert_eq!(
        sketch.lines()[1].endpoints,
        [report.junction_points[0], report.junction_points[1]]
    );
    assert_eq!(
        sketch.lines()[2].endpoints,
        [report.junction_points[1], end]
    );
}

#[test]
fn split_circle_replaces_circle_with_two_semicircles() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    sketch
        .add_defining_point(center, [1.4568, -0.4085])
        .unwrap();
    sketch.add_circle(circle, center, 0.25533).unwrap();
    let mut ids = 10;
    let report = sketch
        .apply_split_edit(
            &SketchSplitEdit::SplitCircle {
                circle,
                cuts: [[1.4568 + 0.25533, -0.4085], [1.4568 - 0.25533, -0.4085]],
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert!(sketch.circles().is_empty());
    assert_eq!(sketch.arcs().len(), 2);
    assert_eq!(report.retired_curves, [circle]);
    assert_eq!(report.created_curves.len(), 2);
    assert_eq!(sketch.arcs()[0].center, center);
    assert_eq!(sketch.arcs()[1].center, center);
}

#[test]
fn split_arc_creates_sub_arcs_sharing_center() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let start = SketchEntityId(2);
    let end = SketchEntityId(3);
    let arc = SketchEntityId(4);
    sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
    sketch.add_defining_point(start, [1.0, 0.0]).unwrap();
    sketch.add_defining_point(end, [-1.0, 0.0]).unwrap();
    sketch.add_arc(arc, center, [start, end], true).unwrap();
    let mut ids = 10;
    let report = sketch
        .apply_split_edit(
            &SketchSplitEdit::SplitArc {
                arc,
                cuts: vec![[0.0, 1.0]],
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert_eq!(sketch.arcs().len(), 2);
    assert_eq!(report.created_curves.len(), 1);
    assert_eq!(sketch.arcs()[0].end, report.junction_points[0]);
    assert_eq!(sketch.arcs()[1].start, report.junction_points[0]);
    assert_eq!(sketch.arcs()[1].end, end);
}
