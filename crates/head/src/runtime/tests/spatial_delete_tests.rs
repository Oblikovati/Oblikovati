// SPDX-License-Identifier: GPL-2.0-only
//! The Delete row of a 3D sketch, and the edges of 2D sketches in it (#4430).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiPickCueChoice, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// An open 3D sketch with one line beside the box.
fn runtime_with_a_line() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let line = json!({
        "sketchIndex": 0, "kind": "line", "points": [[4.0, -1.0, 0.0], [4.0, 2.0, 0.0]]
    });
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    frame(&mut rt);
    rt
}

fn entity_count(rt: &mut Runtime) -> usize {
    let sketch = json!({"sketchIndex": 0});
    let reply = call_wire(rt, METHOD_SKETCH3_D_ENTITIES, sketch);
    reply["entities"].as_array().map_or(0, Vec::len)
}

#[test]
fn the_delete_row_of_a_line_removes_it_in_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let before = entity_count(&mut rt);
    let at = rt.view_pixel([4.0, 1.2, 0.0]).expect("pixel");
    assert_eq!(rt.select_in_spatial_sketch(at, ClickMode::Keep), Ok(true));
    let rows = rt.spatial_mark_rows();
    let delete = rows.iter().find(|row| row.label == "Delete");
    let delete = delete.expect("a Delete row").action.clone();
    assert!(delete.enabled(&rt.build_frame_commands()));
    rt.run_action(&delete).expect("delete");
    assert_eq!(rt.status_message(), "Deleted 1 sketch entity");
    assert_eq!(entity_count(&mut rt), 0);
    assert!(rt.selected_model_items().is_empty());
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, Value::Null);
    assert_eq!(entity_count(&mut rt), before);
}

#[test]
fn delete_without_a_selection_tells_what_it_expects() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let refused = rt.start_command("Sketch3D.Delete").expect_err("no item");
    assert!(refused.contains("expected a selected point"), "{refused}");
}

/// The selection color needs an outline of the edge.
#[test]
fn an_edge_of_a_2d_sketch_has_an_outline_in_the_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = super::sketch_tool_input_tests::open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [3.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let sight = [[1.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    let edges = rt.workspace.pick_visible_planar_items(sight, [0.1, 0.0]);
    let [(edge, _)] = edges.as_slice() else {
        panic!("one edge at the ray, got {edges:?}");
    };
    let outline = rt.outline_of(edge).expect("an outline");
    assert!(!outline.is_empty());
}

/// A 2D sketch with a line of 30 mm that has a dimension, and an open 3D sketch.
fn runtime_over_a_dimensioned_edge() -> Runtime {
    let mut rt = super::sketch_tool_input_tests::open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [3.0, 0.0]]});
    let line = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let length = json!({"sketchIndex": 0, "kind": "distance",
        "entities": [line["entityId"]], "expression": "30 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, length);
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    frame(&mut rt);
    rt
}

fn labels_of_menu(rt: &Runtime) -> Vec<String> {
    let rows = rt.spatial_mark_rows().into_iter();
    rows.map(|row| row.label).collect()
}

#[test]
fn a_click_on_a_2d_item_in_a_3d_sketch_selects_it_and_offers_its_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_a_dimensioned_edge();
    let end = rt.view_pixel([3.0, 0.0, 0.0]).expect("pixel");
    let picked = rt.select_in_spatial_sketch(end, ClickMode::Replace);
    assert_eq!(picked, Ok(true));
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("cue");
    assert_eq!(cue.candidates[0], "1. Point (Sketch1)");
    assert_eq!(cue.candidates[1], "2. Curve (Sketch1)");
    let labels = labels_of_menu(&rt);
    assert!(labels.contains(&"Edit Sketch".into()), "{labels:?}");
    assert!(!labels.contains(&"Edit 3D Sketch".into()), "{labels:?}");
    let rows = rt.spatial_mark_rows();
    let edit = rows.iter().find(|row| row.label == "Edit Sketch");
    rt.run_action(&edit.expect("row").action).expect("edit");
    assert!(rt.active_sketch().is_some() && rt.open_spatial_sketch().is_none());
}

#[test]
fn a_click_on_the_text_of_a_2d_dimension_in_a_3d_sketch_selects_its_label() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_a_dimensioned_edge();
    let marks = rt.frame.marks.shown.iter();
    let text = marks.copied().find(|mark| mark.dimension).expect("text");
    let [left, top, right, bottom] = text.bounds;
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0].map(|side| side as i32);
    let picked = rt.select_in_spatial_sketch(middle, ClickMode::Replace);
    assert_eq!(picked, Ok(true));
    let selected = rt.build_frame_commands().selected_sketch_dimensions;
    assert_eq!(selected, [(text.sketch, text.constraint)]);
    let labels = labels_of_menu(&rt);
    for wanted in ["Edit Sketch", "Dimension Properties"] {
        assert!(labels.contains(&wanted.into()), "{wanted}: {labels:?}");
    }
}

/// A box, and one closed 3D sketch for each pair of points that has a line between them.
fn runtime_with_closed_lines(lines: &[[[f64; 3]; 2]]) -> Runtime {
    let mut rt = runtime_over_box();
    // The profile lies behind the box, and the view shows it at the edges of the box.
    let browser = rt.build_frame_commands().browser.expect("browser");
    let document = rt.active_document_number().expect("document");
    rt.run_action(&GuiShellAction::SetSketchVisibility {
        document,
        sketch: browser.sketches[0].id,
        visible: false,
    })
    .expect("hide the profile");
    for (index, points) in lines.iter().enumerate() {
        rt.start_command("Sketch3D.Start").expect("3D sketch");
        let line = json!({"sketchIndex": index, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
        rt.start_command("Sketch3D.Finish").expect("finish");
    }
    frame(&mut rt);
    rt
}

fn click(rt: &mut Runtime, at: [f64; 3]) -> [i32; 2] {
    let pixel = rt.view_pixel(at).expect("pixel");
    click_at(rt, [at[0], at[1]]);
    // A click that follows an other click can wait for one more frame.
    frame(rt);
    pixel
}

fn candidates(rt: &Runtime) -> Vec<String> {
    let cue = rt.build_frame_commands().sketch_pick_cue;
    cue.expect("cue").candidates
}

#[test]
fn a_click_on_a_closed_curve_over_an_edge_offers_the_solid_behind_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[[[1.0, -0.5, 0.5], [1.0, 0.5, 0.5]]]);
    let at = click(&mut rt, [1.0, 0.0, 0.5]);
    let shown = candidates(&rt);
    assert_eq!(shown[..3], ["1. Curve (3D Sketch1)", "2. Edge", "3. Face"]);
    assert_eq!(shown.len(), 4, "the feature of the body: {shown:?}");
    assert!(rt.selected_model_items()[0].starts_with("entity:"));
    rt.note_cursor(at);
    rt.refresh_spatial_hover();
    let strokes = rt.frame.sketches.hover.strokes().len();
    assert_eq!(strokes, 2, "the green face and the blue edge");
    rt.select_in_spatial_sketch(at, ClickMode::Replace)
        .expect("the second click");
    rt.refresh_spatial_hover();
    assert!(rt.frame.sketches.hover.strokes().is_empty(), "accepted");
    let choose = |index| GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(index));
    rt.run_action(&choose(1)).expect("the edge");
    assert!(rt.selected_model_items()[0].starts_with("edge:"));
    rt.run_action(&choose(3)).expect("the feature");
    assert!(rt.selected_model_items()[0].starts_with("feature:"));
}

#[test]
fn include_geometry_shows_the_edge_below_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[]);
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    rt.start_command("Sketch3D.IncludeGeometry").expect("tool");
    frame(&mut rt);
    let at = rt.view_pixel([1.0, 0.0, 0.5]).expect("pixel");
    rt.note_cursor(at);
    assert!(rt.refresh_spatial_hover());
    assert_eq!(rt.frame.sketches.hover.strokes().len(), 1);
}

#[test]
fn a_crowded_corner_offers_the_newest_point_before_the_edge_and_the_ending_curves() {
    let _lease = crate::test_context::acquire();
    let corner = [2.0, 0.0, 0.5];
    let mut rt = runtime_with_closed_lines(&[
        [corner, [1.0, 0.0, 0.5]],
        [corner, [2.0, 0.5, 0.5]],
        [corner, [3.0, -0.5, 0.5]],
    ]);
    click(&mut rt, corner);
    let shown = candidates(&rt);
    let wanted = [
        "1. Point (3D Sketch3)",
        "2. Edge",
        "3. Curve (3D Sketch1)",
        "4. Curve (3D Sketch2)",
        "5. Curve (3D Sketch3)",
        "6. Face",
    ];
    assert_eq!(shown[..6], wanted);
}

#[test]
fn a_click_on_a_corner_of_a_solid_selects_the_vertex() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[]);
    click(&mut rt, [2.0, 0.0, 0.5]);
    assert_eq!(candidates(&rt)[..2], ["1. Vertex", "2. Edge"]);
    assert_eq!(rt.selected_model_items(), ["2,0,0.5"]);
    click(&mut rt, [1.0, 0.0, 0.5]);
    assert_eq!(candidates(&rt)[..2], ["1. Edge", "2. Face"]);
}

#[test]
fn the_list_of_a_selected_face_offers_the_items_beside_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[]);
    let pixels = rt.view_pixel([1.0, 0.0, 0.5]).expect("pixel");
    let inside = rt.view_pixel([1.0, 1.0, 0.5]).expect("pixel");
    let beside = 16.0 / f64::from(pixels[1] - inside[1]);
    click(&mut rt, [1.0, beside, 0.5]);
    assert_eq!(candidates(&rt), ["1. Face"]);
    let open = GuiShellAction::SketchPickCue(GuiPickCueChoice::ShowList(true));
    rt.run_action(&open).expect("list");
    let shown = candidates(&rt);
    assert_eq!(
        (shown[0].as_str(), shown[2].as_str()),
        ("1. Face", "3. Edge")
    );
    assert!(
        rt.build_frame_commands()
            .sketch_pick_cue
            .expect("cue")
            .list_open
    );
}

#[test]
fn an_open_3d_sketch_names_the_sketch_of_each_item_and_the_edge() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[[[1.0, -0.5, 0.5], [1.0, 0.5, 0.5]]]);
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    frame(&mut rt);
    click(&mut rt, [1.0, -0.5, 0.5]);
    let wanted = ["1. Point (3D Sketch1)", "2. Curve (3D Sketch1)"];
    assert_eq!(candidates(&rt), wanted);
    let crossing = rt.view_pixel([1.0, 0.0, 0.5]).expect("pixel");
    let picked = rt.select_in_spatial_sketch(crossing, ClickMode::Replace);
    assert_eq!(picked, Ok(true));
    assert_eq!(candidates(&rt), ["1. Curve (3D Sketch1)", "2. Edge"]);
    let empty = rt.view_pixel([1.5, -0.4, 0.5]).expect("pixel");
    assert_eq!(
        rt.select_in_spatial_sketch(empty, ClickMode::Replace),
        Ok(false)
    );
}

/// Without the plane of the model, a sketch on a work plane has no pick (#4430).
#[test]
fn a_point_of_a_2d_sketch_on_a_work_plane_has_a_pick() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/yz"], "offset": "50 mm"});
    let index = call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane)["index"].clone();
    let created = call_wire(
        &mut rt,
        METHOD_SKETCH_CREATE,
        json!({"workPlaneIndex": index}),
    );
    let point =
        json!({"sketchIndex": created["sketchIndex"], "kind": "point", "points": [[2.0, 3.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, point);
    let frame = json!({"sketchIndex": created["sketchIndex"]});
    let frame = call_wire(&mut rt, METHOD_SKETCH_GET_COORDINATE_FRAME, frame);
    let part = |name: &str, axis: usize| frame[name][axis].as_f64().expect("a number");
    let at = [0, 1, 2]
        .map(|axis| part("origin", axis) + part("xAxis", axis) * 2.0 + part("yAxis", axis) * 3.0);
    let sight = [[at[0] + 9.0, at[1], at[2]], [-1.0, 0.0, 0.0]];
    let found = rt.workspace.pick_visible_planar_items(sight, [0.1, 0.0]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].1.starts_with("Point (Sketch2"), "{found:?}");
}

/// The green outline of the pointer covered the color of the selection below an open menu (#4430).
#[test]
fn the_menu_of_a_selected_curve_shows_no_outline_of_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let at = rt.view_pixel([4.0, 1.5, 0.0]).expect("pixel");
    rt.note_cursor(at);
    rt.refresh_spatial_hover();
    let strokes = |rt: &Runtime| rt.frame.sketches.hover.strokes().len();
    assert_eq!(strokes(&rt), 1, "the line below the pointer");
    rt.frame.popup_open = true;
    assert!(!rt.refresh_spatial_hover(), "the menu of a different item");
    rt.select_in_spatial_sketch(at, ClickMode::Replace)
        .expect("select the line");
    assert!(rt.refresh_spatial_hover());
    assert_eq!(strokes(&rt), 0, "the menu of the line");
    rt.frame.popup_open = false;
    rt.refresh_spatial_hover();
    assert_eq!(strokes(&rt), 1, "the menu is closed");
}

/// The corner took the click from the open panel of Flatten, which needs vertices (#4430).
#[test]
fn an_open_panel_gets_the_click_on_a_corner() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_closed_lines(&[]);
    rt.start_command("Freeform.Flatten").expect("a panel");
    let corner = rt.view_pixel([2.0, 0.0, 0.5]).expect("pixel");
    let picked = rt.select_in_spatial_sketch(corner, ClickMode::Replace);
    assert_eq!(picked, Ok(false));
    assert!(rt.selected_model_items().is_empty());
}
