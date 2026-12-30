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
    let edges = rt.workspace.pick_visible_planar_curves(sight, [0.1, 0.0]);
    let [(edge, _)] = edges.as_slice() else {
        panic!("one edge at the ray, got {edges:?}");
    };
    let outline = rt.outline_of(edge).expect("an outline");
    assert!(!outline.is_empty());
}
