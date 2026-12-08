// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn next_id(counter: &mut u64) -> impl FnMut() -> Result<SketchEntityId, RecipeIdError> + '_ {
    move || {
        *counter += 1;
        Ok(SketchEntityId(*counter))
    }
}

#[test]
fn circle_to_arc_replaces_circle_and_retains_center() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    sketch.add_defining_point(center, [0., 0.]).unwrap();
    sketch.add_circle(circle, center, 0.41875).unwrap();
    let mut ids = 10;
    let report = sketch
        .apply_trim_edit(
            &SketchTrimEdit::CircleToArc {
                circle,
                start: [-0.41875, 0.],
                end: [0.41875, 0.],
                counter_clockwise: true,
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert!(sketch.circles().is_empty());
    assert_eq!(sketch.arcs().len(), 1);
    assert_eq!(sketch.arcs()[0].center, center);
    assert_eq!(report.retired_curves, [circle]);
    assert_eq!(report.created_curves, [sketch.arcs()[0].id]);
}

#[test]
fn shorten_line_rewires_end_and_prunes_orphan_defining_point() {
    let mut sketch = Sketch2D::default();
    let start = SketchEntityId(1);
    let end = SketchEntityId(2);
    let line = SketchEntityId(3);
    sketch.add_defining_point(start, [0., 0.]).unwrap();
    sketch.add_defining_point(end, [1.7022, 0.]).unwrap();
    sketch.add_line(line, [start, end]).unwrap();
    let mut ids = 10;
    sketch
        .apply_trim_edit(
            &SketchTrimEdit::ShortenLine {
                line,
                end: SketchLineEnd::Last,
                position: [1.2767, 0.],
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert_eq!(sketch.lines().len(), 1);
    assert!(sketch.point(end).is_err());
    let new_end = sketch.lines()[0].endpoints[1];
    assert_eq!(sketch.point(new_end).unwrap().position, [1.2767, 0.]);
}

#[test]
fn split_remove_line_creates_second_segment() {
    let mut sketch = Sketch2D::default();
    let start = SketchEntityId(1);
    let end = SketchEntityId(2);
    let line = SketchEntityId(3);
    sketch.add_defining_point(start, [0., 0.]).unwrap();
    sketch.add_defining_point(end, [3., 0.]).unwrap();
    sketch.add_line(line, [start, end]).unwrap();
    let mut ids = 10;
    let report = sketch
        .apply_trim_edit(
            &SketchTrimEdit::SplitRemoveLine {
                line,
                gap: [[1., 0.], [2., 0.]],
            },
            &mut next_id(&mut ids),
        )
        .unwrap();
    assert_eq!(sketch.lines().len(), 2);
    assert_eq!(report.created_curves.len(), 1);
}
