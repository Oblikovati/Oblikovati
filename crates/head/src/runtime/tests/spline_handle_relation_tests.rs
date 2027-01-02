// SPDX-License-Identifier: GPL-2.0-only
//! Horizontal and Vertical give the handle of a spline its direction (#4430).

use super::super::{
    call_wire,
    parameter_editor_tests::document,
    sketch_tool_input_tests::{Runtime, click, frame},
    spline_insert_tests::with_spline,
};
use oblikovati_api::wire::*;
use serde_json::json;

/// The handle at the start (0, 0) of the spline ends at (-0.8, -0.6).
fn with_handle() -> Runtime {
    let (mut rt, spline) = with_spline("spline");
    rt.workspace_mut().clear_selection();
    let handle = json!({
        "sketchIndex": 0, "spline": spline, "fitPointIndex": 0,
        "tangent": [-0.8, -0.6], "weight": 1.0, "active": true,
    });
    call_wire(&mut rt, METHOD_SKETCH_SET_SPLINE_HANDLE, handle);
    frame(&mut rt);
    rt
}

fn relate(rt: &mut Runtime, command: &str) {
    rt.start_command(command).expect("a relation tool");
    click(rt, [-0.4, -0.3]);
    rt.finish_sketch_tool(false);
    frame(rt);
}

fn marks(rt: &Runtime) -> Vec<String> {
    let glyphs = rt.build_frame_commands().constraint_glyphs.into_iter();
    glyphs
        .map(|glyph| glyph.text)
        .filter(|text| text != "Fix")
        .collect()
}

fn relations(rt: &mut Runtime) -> Vec<String> {
    let listed = call_wire(rt, METHOD_SKETCH_CONSTRAINTS, json!({"sketchIndex": 0}));
    let rows = listed["constraints"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let kinds = rows.iter().filter_map(|row| row["kind"].as_str());
    kinds.map(str::to_owned).collect()
}

#[test]
fn one_click_on_the_handle_makes_the_relation_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    for (command, mark) in [("Sketch.Horizontal", "H"), ("Sketch.Vertical", "V")] {
        let mut rt = with_handle();
        let before = relations(&mut rt);
        relate(&mut rt, command);
        assert_eq!(relations(&mut rt).len(), before.len() + 1, "{command}");
        assert_eq!(marks(&rt), [mark], "{command}");
        rt.start_command("Edit.Undo").expect("undo");
        assert_eq!(relations(&mut rt), before, "{command}");
    }
}

#[test]
fn the_relation_of_a_handle_stays_in_the_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_handle();
    relate(&mut rt, "Sketch.Horizontal");
    let saved = relations(&mut rt);
    let name = json!({"newFullDocumentName": "/handle.opd"});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, name);
    let close = json!({"id": document(&rt), "force": true});
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, close);
    rt.open_initial_paths(&["/handle.opd".into()])
        .expect("open");
    assert_eq!(relations(&mut rt), saved);
    assert!(saved.iter().any(|kind| kind.contains("horizontal")));
}
