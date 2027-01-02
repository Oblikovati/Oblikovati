// SPDX-License-Identifier: GPL-2.0-only

//! The segments of a control polygon and the handles of a spline are items that a click selects
//! (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel, press},
    spline_insert_tests::with_spline,
    viewport_menu_tests::{right_click, rows},
};
use oblikovati_api::{
    types::ORTHOGRAPHIC_PROJECTION,
    wire::{METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_ADD_ENTITY, METHOD_VIEW_SET_CAMERA},
};
use oblikovati_command_core::SketchOverlayPalette;
use oblikovati_gui::{GuiPickCueChoice, GuiShellAction, GuiSketchMoveAction, GuiViewportMenuRow};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

#[path = "spline_handle_relation_tests.rs"]
mod handle_relation;

const END: [f64; 2] = [0.0, 0.0];
const VERTEX: [f64; 2] = [1.0, 2.0];
const ON_SEGMENT: [f64; 2] = [2.0, 2.0];
const FREE: [f64; 2] = [2.0, -1.0];

fn candidates(rt: &Runtime) -> Vec<String> {
    let cue = rt.build_frame_commands().sketch_pick_cue;
    cue.map(|cue| cue.candidates).unwrap_or_default()
}

fn choose(rt: &mut Runtime, index: usize) {
    let choice = GuiPickCueChoice::Choose(index);
    rt.handle_shell_action(&GuiShellAction::SketchPickCue(choice));
    frame(rt);
}

fn menu_at(rt: &mut Runtime, at: [f64; 2]) -> Vec<GuiViewportMenuRow> {
    let at = pixel(rt, at);
    right_click(rt, at);
    rows(rt)
}

fn row<'a>(rows: &'a [GuiViewportMenuRow], label: &str) -> Option<&'a GuiViewportMenuRow> {
    rows.iter().find(|row| row.label == label)
}

fn is_checked(rows: &[GuiViewportMenuRow], label: &str) -> bool {
    row(rows, label)
        .unwrap_or_else(|| panic!("a row {label:?}"))
        .checked
}

#[test]
fn an_end_of_a_control_spline_offers_its_curve_and_its_polygon() {
    let _lease = crate::test_context::acquire();
    let (mut rt, spline) = with_spline("controlSpline");
    click(&mut rt, END);
    let curve = |number| format!("{number}. Curve (Sketch1)");
    assert_eq!(
        candidates(&rt),
        ["1. Point (Sketch1)".to_owned(), curve(2), curve(3)]
    );
    choose(&mut rt, 1);
    assert_eq!(rt.workspace().selected_sketch_entities(), [spline]);
    choose(&mut rt, 2);
    assert!(rt.workspace().selected_sketch_entities().is_empty());
    assert_eq!(rt.workspace().selected_spline_parts().len(), 1);
    let rows = menu_at(&mut rt, FREE);
    assert!(is_checked(&rows, "Construction") && is_checked(&rows, "Polygon Visibility"));
    assert!(!is_checked(&rows, "Centerline") && !is_checked(&rows, "Insert Vertex"));
    assert!(!row(&rows, "Delete").expect("a row Delete").enabled);
}

/// Scenario spline-control-vertex-36: the list tells all that is there, and the tool keeps the
/// pick that it can use.
#[test]
fn a_relation_tool_lists_the_polygon_but_does_not_take_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    rt.workspace_mut().clear_selection();
    rt.start_command("Sketch.Coincident").expect("coincident");
    click(&mut rt, END);
    let listed = candidates(&rt);
    assert_eq!(listed.len(), 3, "{listed:?}");
    choose(&mut rt, 2);
    let status = rt.status_message();
    assert!(
        status.contains("Segment 1 of the control polygon"),
        "{status}"
    );
    assert_eq!(rt.sketch_picks("entities").len(), 1);
    assert_eq!(candidates(&rt), listed);
}

#[test]
fn a_hidden_polygon_is_no_candidate_and_loses_the_selection() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    click(&mut rt, ON_SEGMENT);
    assert_eq!(rt.workspace().selected_spline_parts().len(), 1);
    rt.start_command("Sketch.SplinePolygonVisibility")
        .expect("hide");
    assert!(rt.workspace().selected_spline_parts().is_empty());
    click(&mut rt, END);
    assert_eq!(candidates(&rt).len(), 2);
}

#[test]
fn the_menu_of_a_vertex_has_no_command_for_the_curve() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    let rows = menu_at(&mut rt, VERTEX);
    assert!(is_checked(&rows, "Polygon Visibility") && !is_checked(&rows, "Center Point"));
    for label in ["Insert Vertex", "Convert to Interpolation", "Close Loop"] {
        assert_eq!(row(&rows, label), None);
    }
}

#[test]
fn an_end_of_an_interpolation_spline_offers_its_handle() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    click(&mut rt, END);
    assert_eq!(candidates(&rt)[2], "3. Spline (Sketch1)");
    choose(&mut rt, 2);
    let rows = menu_at(&mut rt, FREE);
    for label in ["Activate Handle", "Curvature", "Flat"] {
        assert!(!is_checked(&rows, label), "{label}");
    }
    assert_eq!(row(&rows, "Spline Tension"), None);
}

#[test]
fn a_polygon_does_not_take_the_format_of_a_curve() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    let rows = menu_at(&mut rt, ON_SEGMENT);
    let action = row(&rows, "Centerline").expect("a row").action.clone();
    rt.handle_shell_action(&action);
    let status = rt.status_message();
    assert!(status.contains("always construction geometry"), "{status}");
}

/// Spline-control-vertex-24a, -25 and -26: a second command starts at the menu of the curve.
#[test]
fn the_curve_offers_insert_vertex_again_after_an_insertion() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let spline = json!({
        "sketchIndex": 0, "kind": "controlSpline",
        "points": [[0.0, 0.0], [-0.6666666667, -1.0], [-0.6666666667, -3.0], [0.0, -4.0]],
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, spline);
    frame(&mut rt);
    zoom_out(&mut rt);
    // The first insertion puts a vertex a few pixels beside the middle of the curve.
    for (middle, place) in [
        ([-0.5, -2.0], [-0.48, -1.552]),
        ([-0.5, -1.85], [-0.4, -2.8]),
    ] {
        let rows = menu_at(&mut rt, middle);
        let insert = row(&rows, "Insert Vertex").expect("a row Insert Vertex");
        rt.handle_shell_action(&insert.action);
        // The window reports the menu until its popup is gone.
        for _ in 0..6 {
            frame(&mut rt);
        }
        click(&mut rt, place);
        press(&mut rt, &[Key::Escape]);
        press(&mut rt, &[Key::Escape]);
        assert_eq!(rt.status_message(), "Ready");
    }
    let spline = &entities(&mut rt, "controlPointSpline")[0];
    assert_eq!(spline["points"].as_array().map(Vec::len), Some(6));
}

/// A view that shows more, thus 8 pixels are longer on the sketch.
fn zoom_out(rt: &mut Runtime) {
    let view = json!({
        "eye": [0, 0, 40], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(rt, METHOD_VIEW_SET_CAMERA, view);
    frame(rt);
}

/// Spline-control-vertex-31: a control vertex is an item for Move.
#[test]
fn move_takes_a_control_vertex_and_changes_the_curve() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    rt.begin_sketch_move();
    click(&mut rt, VERTEX);
    assert_eq!(candidates(&rt), ["1. Point (Sketch1)"]);
    rt.apply_sketch_move_shell_action(GuiSketchMoveAction::ChooseBase);
    click(&mut rt, [0.0, -1.0]);
    click(&mut rt, [0.0, -2.0]);
    let spline = &entities(&mut rt, "controlPointSpline")[0];
    let vertex = spline["points"][1].as_array().expect("a vertex");
    let height = vertex[1].as_f64().expect("a height");
    assert!((height - 1.0).abs() < 0.05, "{spline}");
    rt.apply_sketch_move_shell_action(GuiSketchMoveAction::Done);
    assert_eq!(rt.status_message(), "Ready");
}

fn stroke_count(rt: &mut Runtime) -> usize {
    let shown = rt.take_sketch_overlay().flatten().expect("new strokes");
    let strokes = shown.sample_display(0.01, &SketchOverlayPalette::dark_default());
    strokes.expect("strokes").items.len()
}

/// Spline-interpolation, "Selecting a separate dimension hides the planar spline handle line".
#[test]
fn a_selected_dimension_hides_the_handles_of_a_spline() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[-3.0, -2.0], [-1.0, -2.0]]});
    let line = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let size = json!({"sketchIndex": 0, "kind": "distance", "entities": [line["entityId"]],
        "expression": "20 mm", "textPoint": [-2.0, -2.5]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, size);
    rt.sync_display_from_workspace().expect("strokes");
    click(&mut rt, END);
    choose(&mut rt, 2);
    let handle = rt.workspace().selected_spline_parts();
    assert_eq!(handle.len(), 1);
    let rows = menu_at(&mut rt, FREE);
    let activate = row(&rows, "Activate Handle").expect("a row").action.clone();
    rt.handle_shell_action(&activate);
    for _ in 0..6 {
        frame(&mut rt);
    }
    let with_handle = stroke_count(&mut rt);
    let part = rt.workspace().active_document().and_then(|it| it.as_part());
    let sketches = part.expect("a part").document().sketches();
    let sketch = sketches.sketches()[0].geometry();
    let mut dimensions = sketch.dimensional_constraints();
    let size = dimensions.next().expect("a dimension").0.id.0;
    drop(dimensions);
    assert!(rt.workspace_mut().select_sketch_constraint(size, false));
    frame(&mut rt);
    assert!(rt.workspace().spline_parts_near(END, 0.1).is_empty());
    assert!(stroke_count(&mut rt) < with_handle, "no handle line");
    rt.workspace_mut().clear_selection();
    frame(&mut rt);
    assert_eq!(rt.workspace().spline_parts_near(END, 0.1), handle);
    assert_eq!(stroke_count(&mut rt), with_handle);
}
