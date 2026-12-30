// SPDX-License-Identifier: GPL-2.0-only
//! Apply and Remove of Automatic Dimensions and Constraints in the window (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, active_tool, frame, open_sketch},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use serde_json::json;

const TOOL: &str = "Sketch.AutoDimension";

/// A horizontal line of 3 cm, away from the origin, and the open panel.
fn panel_with_line() -> Runtime {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[1.0, 1.0], [4.0, 1.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    frame(&mut rt);
    rt.start_command(TOOL).expect("Auto Dimension");
    frame(&mut rt);
    rt
}

fn size_count(rt: &mut Runtime) -> usize {
    let listed = call_wire(rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    listed["dimensions"].as_array().map_or(0, Vec::len)
}

fn shown_number(rt: &Runtime) -> String {
    let spec = rt.shell.property_panel().active_spec().expect("a panel");
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let text = controls.find_map(|control| match control {
        PanelControlSpec::Note { text, .. } => Some(text.clone()),
        _ => None,
    });
    text.expect("the number of dimensions")
}

fn undo(rt: &mut Runtime) {
    rt.start_command("Edit.Undo").expect("undo");
    frame(rt);
}

#[test]
fn remove_deletes_the_made_dimension_and_undo_restores_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = panel_with_line();
    // The new line is horizontal already.
    assert_eq!(shown_number(&rt), "3 Dimensions Required");
    rt.finish_sketch_tool(true);
    assert_eq!(
        (size_count(&mut rt), active_tool(&rt).as_deref()),
        (1, Some(TOOL))
    );
    assert_eq!(shown_number(&rt), "2 Dimensions Required");
    rt.apply_panel_field_change("remove", PanelValue::Toggle(true));
    assert_eq!(size_count(&mut rt), 0);
    assert_eq!(shown_number(&rt), "3 Dimensions Required");
    undo(&mut rt);
    assert_eq!(shown_number(&rt), "2 Dimensions Required");
    undo(&mut rt);
    assert_eq!(shown_number(&rt), "3 Dimensions Required");
    assert_eq!(size_count(&mut rt), 0);
}

#[test]
fn remove_keeps_a_dimension_of_the_user() {
    let _lease = crate::test_context::acquire();
    let mut rt = panel_with_line();
    let lines = super::sketch_tool_input_tests::entities(&mut rt, "line");
    let size = json!({"sketchIndex": 0, "kind": "distance", "entities": [lines[0]["id"]],
        "expression": "30 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, size);
    frame(&mut rt);
    rt.finish_sketch_tool(true);
    rt.apply_panel_field_change("remove", PanelValue::Toggle(true));
    assert_eq!(size_count(&mut rt), 1);
}

#[test]
fn apply_keeps_the_switches_and_a_new_start_sets_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = panel_with_line();
    let is_on = |rt: &Runtime| {
        let kept = rt.kept_sizes();
        kept.contains(&("dimensions".into(), PanelValue::Toggle(true)))
    };
    rt.apply_panel_field_change("dimensions", PanelValue::Toggle(false));
    rt.finish_sketch_tool(true);
    assert!(!is_on(&rt));
    assert_eq!(size_count(&mut rt), 0);
    rt.start_command(TOOL).expect("Auto Dimension");
    assert!(is_on(&rt));
}
