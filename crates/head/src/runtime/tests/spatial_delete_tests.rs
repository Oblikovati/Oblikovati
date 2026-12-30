// SPDX-License-Identifier: GPL-2.0-only
//! The Delete row of a 3D sketch, and the edges of 2D sketches in it (#4430).

use super::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::*;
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
    super::part_panel_picks_tests::frame(&mut rt);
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
