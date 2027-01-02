// SPDX-License-Identifier: GPL-2.0-only

//! The strokes at the cursor show what the next click makes (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{
    PanelValue, SketchLineStyle, SketchOverlayPalette, SketchRenderPlane, SketchRenderPrimitive,
    ToolLaunchMode,
};
use serde_json::json;

const RADIUS_CM: f64 = 0.1;
/// The green of the item below the pointer.
const HOVER_COLOR: Rgba = Rgba {
    r: 0.15,
    g: 0.9,
    b: 0.3,
    a: 1.0,
};

fn start(bench: &mut SketchBench, command: &str) {
    bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create)
        .expect("tool");
}

/// The bounds of the strokes with the preview colour, and of those with the candidate colour or the
/// colour of the entity below the cursor.
fn hover(bench: &SketchBench, at: [f64; 2]) -> [Option<[f64; 4]>; 2] {
    let strokes = bench
        .workspace
        .preview_sketch_click(Some((at, RADIUS_CM)), SketchRenderPlane::XY, &[])
        .expect("an open sketch");
    let mut palette = SketchOverlayPalette::default();
    // The default theme uses one colour for both.
    palette.candidate.g = 0.123;
    let items = strokes.sample(0.001, &palette).expect("samples").items;
    [vec![palette.preview], vec![palette.candidate, HOVER_COLOR]].map(|wanted| {
        let shown = items.iter().map(|item| &item.primitive);
        let points = shown.filter(|primitive| match primitive {
            SketchRenderPrimitive::Paths2D { color, .. }
            | SketchRenderPrimitive::Point2D { color, .. } => wanted.contains(color),
            _ => false,
        });
        bounds(points.flat_map(SketchRenderPrimitive::model_points))
    })
}

fn bounds(points: impl Iterator<Item = [f64; 3]>) -> Option<[f64; 4]> {
    points.fold(None, |found, [x, y, _]| {
        let [x0, y0, x1, y1] = found.unwrap_or([x, y, x, y]);
        Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)])
    })
}

fn assert_bounds(actual: Option<[f64; 4]>, expected: [f64; 4]) {
    let actual = actual.expect("strokes");
    let near = actual
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 0.01);
    assert!(near, "{actual:?} != {expected:?}");
}

#[test]
fn a_shape_follows_the_cursor_and_the_sketch_stays_unchanged() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Sketch.Circle");
    bench.workspace.pick_with_sketch_tool([2.0, 3.0], RADIUS_CM);
    let [shape, used] = hover(&bench, [3.0, 3.0]);
    assert_bounds(shape, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(used, None);
    assert_bounds(hover(&bench, [4.0, 3.0])[0], [0.0, 1.0, 4.0, 5.0]);
    assert!(bench.of_kind("circle").is_empty());
}

#[test]
fn a_typed_size_shows_before_the_click() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Sketch.Line");
    bench.workspace.pick_with_sketch_tool([0.0, 0.0], RADIUS_CM);
    let length = PanelValue::Expression("20 mm".into());
    bench.workspace.edit_active_tool_field("primary", length);
    let [shape, _] = hover(&bench, [9.0, 0.0]);
    assert_bounds(shape, [0.0, 0.0, 2.0, 0.0]);
}

#[test]
fn a_tool_that_needs_more_points_shows_a_guide_line() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Sketch.Circle.ThreePoint");
    assert_eq!(hover(&bench, [1.0, 1.0])[0], None);
    bench.workspace.pick_with_sketch_tool([1.0, 1.0], RADIUS_CM);
    assert_bounds(hover(&bench, [3.0, 2.0])[0], [1.0, 1.0, 3.0, 2.0]);
}

#[test]
fn the_entity_at_the_cursor_is_marked_with_and_without_a_tool() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    let line = [0.0, 0.0, 4.0, 0.0];
    assert_bounds(hover(&bench, [2.0, 0.05])[1], line);
    assert_eq!(hover(&bench, [2.0, 1.0]), [None, None]);
    start(&mut bench, "Sketch.Horizontal");
    assert_bounds(hover(&bench, [2.0, 0.05])[1], line);
}

/// Scenario symmetric:164: the end of a line that a relation has.
#[test]
fn a_picked_line_end_stays_marked() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    start(&mut bench, "Sketch.Symmetric");
    bench.workspace.pick_with_sketch_tool([4.0, 0.0], RADIUS_CM);
    assert_bounds(hover(&bench, [2.0, 3.0])[1], [4.0, 0.0, 4.0, 0.0]);
}

#[test]
fn a_fillet_shows_its_arc_and_keeps_the_first_line_marked() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    bench.add("line", json!({"points": [[0.0, 0.0], [0.0, 4.0]]}));
    start(&mut bench, "Sketch.Fillet");
    let radius = PanelValue::Expression("10 mm".into());
    bench.workspace.edit_active_tool_field("primary", radius);
    bench.workspace.pick_with_sketch_tool([3.0, 0.0], RADIUS_CM);
    let [arc, used] = hover(&bench, [0.0, 3.0]);
    assert!(arc.is_some(), "the fillet shows before the click");
    assert_bounds(used, [0.0, 0.0, 4.0, 4.0]);
    assert!(bench.of_kind("arc").is_empty());
}

/// The paths of the hover colour, each with its line style.
fn hovered_paths(bench: &SketchBench, at: [f64; 2]) -> Vec<(SketchLineStyle, Vec<[f64; 3]>)> {
    let strokes = bench
        .workspace
        .preview_sketch_click(Some((at, RADIUS_CM)), SketchRenderPlane::XY, &[])
        .expect("an open sketch");
    let items = strokes.sample(0.001, &SketchOverlayPalette::default());
    let items = items.expect("samples").items.into_iter();
    let paths = items.filter_map(|item| match &item.primitive {
        SketchRenderPrimitive::Paths2D {
            color, line_style, ..
        } if *color == HOVER_COLOR => {
            let points = item.primitive.model_points();
            Some((*line_style, points))
        }
        _ => None,
    });
    paths.collect()
}

/// `sketch/vertical-10`: the user sees the axis that the relation turns, before the click.
#[test]
fn a_direction_command_shows_the_major_axis_of_the_ellipse_below_the_cursor() {
    let mut bench = SketchBench::open();
    let shape = json!({"points": [[4.0, 1.0]], "majorRadius": "20 mm", "minorRadius": "10 mm", "axis": [1.0, 0.0]});
    bench.add("ellipse", shape);
    assert_eq!(hovered_paths(&bench, [6.0, 1.0]).len(), 1, "no axis");
    start(&mut bench, "Sketch.Vertical");
    let paths = hovered_paths(&bench, [6.0, 1.0]);
    let axis = paths
        .iter()
        .find(|(style, _)| *style == SketchLineStyle::Dash);
    let (_, ends) = axis.expect("a dashed axis");
    assert_bounds(bounds(ends.iter().copied()), [2.0, 1.0, 6.0, 1.0]);
}

/// `sketch/symmetric`: the picked line keeps its colour, also below the cursor.
#[test]
fn a_picked_entity_does_not_get_the_colour_of_the_cursor() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    start(&mut bench, "Sketch.Parallel");
    assert_eq!(hovered_paths(&bench, [2.0, 0.0]).len(), 1);
    bench.workspace.pick_with_sketch_tool([2.0, 0.0], RADIUS_CM);
    assert!(hovered_paths(&bench, [2.0, 0.0]).is_empty());
}
