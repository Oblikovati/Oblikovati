// SPDX-License-Identifier: GPL-2.0-only
//! A click beside the geometry places a dimension and opens its value editor (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, frame, hover, open_sketch},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiDimensionLabelRole, GuiDimensionValue, GuiShellAction};
use serde_json::{Value, json};

fn sloping_line() -> Runtime {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [3.0, 1.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    frame(&mut rt);
    rt
}

fn place(rt: &mut Runtime) -> Value {
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(rt);
    click(rt, [1.5, 0.5]);
    click(rt, [1.0, 2.0]);
    let listed = call_wire(rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    assert_eq!(listed["dimensions"].as_array().map(Vec::len), Some(1));
    listed["dimensions"][0].clone()
}

fn editor_is_open(rt: &mut Runtime) -> bool {
    for _ in 0..3 {
        frame(rt);
    }
    let mut shown = rt.frame.accessible_widgets.iter();
    shown.any(|widget| widget.label.starts_with("Edit Dimension"))
}

#[test]
fn a_click_beside_the_line_places_the_text_and_opens_the_value() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    let made = place(&mut rt);
    let at = made["textPoint"].as_array().expect("place of the text");
    let near = |axis: usize, want: f64| (at[axis].as_f64().unwrap() - want).abs() < 0.05;
    assert!(near(0, 1.0) && near(1, 2.0), "{made}");
    assert_eq!(made["expression"], "31.6227766 mm", "in document units");
    assert!(editor_is_open(&mut rt));
    assert_eq!(rt.active_sketch_tool().as_deref(), Some("Sketch.Dimension"));
}

/// The user could not see what the tool measures before the click that places the text.
#[test]
fn the_label_follows_the_cursor_until_the_click_places_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    let previews = |rt: &mut Runtime| {
        let labels = rt.build_frame_commands().dimension_labels.into_iter();
        let previews = labels.filter(|label| label.role == GuiDimensionLabelRole::Preview);
        previews.map(|label| label.text).collect::<Vec<_>>()
    };
    hover(&mut rt, [1.0, 2.0]);
    assert!(previews(&mut rt).is_empty(), "nothing is selected");
    click(&mut rt, [1.5, 0.5]);
    hover(&mut rt, [1.0, 2.0]);
    assert_eq!(previews(&mut rt), ["31.623"]);
    hover(&mut rt, [1.5, -2.0]);
    assert_eq!(previews(&mut rt), ["30"], "below the line: horizontal");
    click(&mut rt, [1.5, -2.0]);
    assert!(previews(&mut rt).is_empty(), "the dimension is placed");
}

#[test]
fn the_document_setting_keeps_the_value_editor_closed() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    let mut settings = rt.active_sketch_settings().expect("part settings");
    settings.edit_dimensions_when_created = false;
    let document = rt.workspace().active_document_id().expect("part").raw();
    let request = SetSketchSettingsArgs { document, settings };
    let request = serde_json::to_value(&request).expect("request");
    call_wire(&mut rt, METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request);
    place(&mut rt);
    assert!(!editor_is_open(&mut rt));
}

/// Return in the editor kept the size and made one more step, thus Undo seemed to do nothing.
#[test]
fn a_value_that_stays_the_same_is_no_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    place(&mut rt);
    let label = rt.newest_dimension().expect("dimension");
    let value = GuiDimensionValue {
        sketch: label.sketch,
        constraint: label.constraint,
        expression: label.expression.clone(),
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(value));
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    let left = call_wire(&mut rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    let left = left["dimensions"].as_array().map_or(0, Vec::len);
    assert_eq!(left, 0);
}
