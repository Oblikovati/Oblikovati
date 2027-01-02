// SPDX-License-Identifier: GPL-2.0-only
//! A click beside the geometry places a dimension and opens its value editor (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, frame, hover, open_sketch, pixel},
    viewport_menu_tests::right_click,
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiDimensionLabelRole, GuiDimensionValue, GuiShellAction};
use serde_json::{Value, json};

fn sloping_line() -> Runtime {
    sloping_line_and_id().0
}

fn sloping_line_and_id() -> (Runtime, Value) {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [3.0, 1.0]]});
    let id = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"].clone();
    frame(&mut rt);
    (rt, id)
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

/// The text of the preview took the right click, and it was not there in each second frame.
#[test]
fn the_label_at_the_pointer_stays_and_leaves_the_mouse_to_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    click(&mut rt, [1.5, 0.5]);
    hover(&mut rt, [1.0, 2.0]);
    for _ in 0..4 {
        frame(&mut rt);
        let labels = rt.build_frame_commands().dimension_labels;
        assert_eq!(labels.len(), 1, "the preview is in each frame");
    }
    let place = pixel(&rt, [1.0, 2.0]);
    right_click(&mut rt, place);
    let menu = rt.viewport_menu().expect("the menu of the measures");
    assert!(menu.rows.iter().any(|row| row.label == "Horizontal"));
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

fn sizes(rt: &mut Runtime) -> usize {
    let left = call_wire(rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    left["dimensions"].as_array().map_or(0, Vec::len)
}

/// The placement and the accepted value are two steps, also when the value stays the same.
#[test]
fn an_accepted_value_is_its_own_undo_step() {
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
    assert_eq!(sizes(&mut rt), 1);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(sizes(&mut rt), 0);
}

/// The tool took the click as a pick of nothing, thus only the text opened the value.
#[test]
fn a_click_on_the_dimension_line_opens_its_value() {
    let _lease = crate::test_context::acquire();
    let (mut rt, line) = sloping_line_and_id();
    let made = json!({"sketchIndex": 0, "kind": "distance", "entities": [line],
        "orientation": "horizontal", "expression": "30 mm", "textPoint": [1.5, -2.0]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, made);
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    let [on_line, on_curve] = [[0.4, -2.0], [1.5, 0.5]].map(|at| pixel(&rt, at));
    assert!(rt.click_is_for_dimension_line(on_line));
    assert!(!rt.click_is_for_dimension_line(on_curve));
    click(&mut rt, [1.5, 0.5]);
    assert!(!rt.click_is_for_dimension_line(on_line), "places the text");
}

/// Ellipse-18: the warning window has the reason, and the tool still asks for geometry.
#[test]
fn a_refused_size_keeps_the_prompt_of_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    rt.start_command("Sketch.Dimension").expect("dimension");
    let prompt = rt.status_message.clone();
    assert!(prompt.starts_with("Select an entity"), "{prompt}");
    place(&mut rt);
    let label = rt.newest_dimension().expect("dimension");
    let value = GuiDimensionValue {
        sketch: label.sketch,
        constraint: label.constraint,
        expression: "no_such_parameter".into(),
    };
    let before = label.expression.clone();
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(value));
    assert_eq!(rt.status_message, prompt);
    let kept = &rt.newest_dimension().expect("dimension").expression;
    assert_eq!(*kept, before);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(sizes(&mut rt), 0, "a refused size is not an undo step");
}

/// Slot-arc-22: no triangle has these sides, thus the warning window comes and the size stays.
#[test]
fn a_size_without_a_solution_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let mut corner = |at: [f64; 2]| {
        let point = json!({"sketchIndex": 0, "kind": "point", "points": [at]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, point)["entityId"].clone()
    };
    let corners = [[0.0, 0.0], [3.0, 0.0], [1.5, 1.0]].map(&mut corner);
    for (ends, size) in [([1, 2], "20 mm"), ([2, 0], "20 mm"), ([0, 1], "30 mm")] {
        let ends = ends.map(|index: usize| corners[index].clone());
        let side = json!({"sketchIndex": 0, "kind": "distance", "entities": ends,
            "expression": size});
        call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, side);
    }
    frame(&mut rt);
    let mut resize = |size: &str| {
        let label = rt.newest_dimension().expect("dimension");
        let value = GuiDimensionValue {
            sketch: label.sketch,
            constraint: label.constraint,
            expression: size.into(),
        };
        let refused = rt.edit_dimension_value(&value).err();
        (
            refused,
            rt.newest_dimension().expect("dimension").expression.clone(),
        )
    };
    let (refused, kept) = resize("50 mm");
    assert!(refused.is_some_and(|cause| cause.contains("= 50 mm: ")));
    assert_eq!(kept, "30 mm");
    assert_eq!(resize("35 mm"), (None, "35 mm".to_owned()));
}

/// Ellipse-13 and 15: the place of the text chooses the radius, and the value editor opens.
#[test]
fn the_place_of_the_text_chooses_the_radius_of_an_ellipse() {
    let _lease = crate::test_context::acquire();
    for (text, kind) in [
        ([0.0, 2.5], "ellipseRadius"),
        ([3.0, 0.0], "ellipseMinorRadius"),
    ] {
        let mut rt = open_sketch();
        let ellipse = json!({"sketchIndex": 0, "kind": "ellipse", "points": [[0.0, 0.0]],
            "axis": [1, 0], "majorRadius": "20 mm", "minorRadius": "10 mm"});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, ellipse);
        frame(&mut rt);
        rt.start_command("Sketch.Dimension").expect("dimension");
        frame(&mut rt);
        click(&mut rt, [2.0 * 0.7_f64.cos(), 0.7_f64.sin()]);
        click(&mut rt, text);
        let listed = call_wire(&mut rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
        assert_eq!(
            listed["dimensions"][0]["kind"], kind,
            "{}",
            rt.status_message
        );
        assert!(editor_is_open(&mut rt), "{kind}: {}", rt.status_message);
    }
}

#[test]
fn escape_after_refused_dimension_edit_keeps_tool_at_geometry_prompt_then_exits() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    place(&mut rt);
    let label = rt.newest_dimension().expect("dimension");
    let bad = GuiDimensionValue {
        sketch: label.sketch,
        constraint: label.constraint,
        expression: "/".into(),
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(bad));
    rt.escape_active_interaction();
    assert_eq!(rt.active_sketch_tool().as_deref(), Some("Sketch.Dimension"));
    assert!(
        rt.status_message.contains("Select an entity"),
        "{}",
        rt.status_message
    );
    rt.escape_active_interaction();
    assert_eq!(rt.active_sketch_tool(), None);
    assert_eq!(rt.status_message, "Ready");
}

#[test]
fn escape_after_accepted_dimension_edit_keeps_tool_at_geometry_prompt_then_exits() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    place(&mut rt);
    let label = rt.newest_dimension().expect("dimension");
    let accepted = GuiDimensionValue {
        sketch: label.sketch,
        constraint: label.constraint,
        expression: "25 mm".into(),
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(accepted));
    rt.escape_active_interaction();
    assert_eq!(rt.active_sketch_tool().as_deref(), Some("Sketch.Dimension"));
    assert!(
        rt.status_message.contains("Select an entity"),
        "{}",
        rt.status_message
    );
    rt.escape_active_interaction();
    assert_eq!(rt.active_sketch_tool(), None);
    assert_eq!(rt.status_message, "Ready");
}

#[test]
fn endpoint_of_line_plus_non_parallel_line_shows_angular_preview() {
    let _lease = crate::test_context::acquire();
    let mut rt = sloping_line();
    let horiz = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 3.0], [4.0, 3.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, horiz);
    frame(&mut rt);
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    click(&mut rt, [0.0, 0.0]);
    click(&mut rt, [1.0, 3.0]);
    let labels = rt.build_frame_commands().dimension_labels;
    let preview = labels
        .iter()
        .find(|label| label.role == GuiDimensionLabelRole::Preview);
    assert_eq!(
        preview.and_then(|label| label.unit.as_deref()),
        Some("\u{00B0}"),
        "{labels:?}"
    );
}
