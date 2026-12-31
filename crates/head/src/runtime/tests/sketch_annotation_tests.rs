// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels and marks stand at their pixels, and a label changes its value (#4308).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch, pixel},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiDimensionLabel, GuiDimensionValue, GuiShellAction};
use serde_json::json;

/// An open sketch with a horizontal line of 40 mm that has a horizontal relation and a dimension.
pub(super) fn dimensioned_line() -> Runtime {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 1.0], [4.0, 1.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    let rows = super::sketch_tool_input_tests::entities(&mut rt, "line");
    let line = &rows[0]["id"];
    let level = json!({"sketchIndex": 0, "kind": "horizontal", "entities": [line]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, level);
    let width = json!({"sketchIndex": 0, "kind": "distance", "entities": [line],
        "expression": "40 mm", "textPoint": [2.0, 2.0]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, width);
    frame(&mut rt);
    rt
}

fn label(rt: &Runtime) -> GuiDimensionLabel {
    let labels = rt.build_frame_commands().dimension_labels;
    assert_eq!(labels.len(), 1);
    labels.into_iter().next().unwrap()
}

fn is_near(actual: [i32; 2], expected: [i32; 2]) -> bool {
    [0, 1]
        .iter()
        .all(|&axis| (actual[axis] - expected[axis]).abs() <= 1)
}

#[test]
fn a_label_stands_at_its_text_point_and_edits_the_value() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    let shown = label(&rt);
    assert_eq!(
        (shown.text.as_str(), shown.unit.as_deref()),
        ("40", Some("mm"))
    );
    assert!(is_near(shown.pixel, pixel(&rt, [2.0, 2.0])), "{shown:?}");
    assert!(shown.placed, "the request gave the text point");
    let edit = shown.edit.expect("the open sketch has an editor");
    let value = GuiDimensionValue {
        sketch: edit.sketch,
        constraint: edit.constraint,
        expression: "25 mm".into(),
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(value.clone()));
    assert_eq!(label(&rt).text, "25");

    let negative = GuiDimensionValue {
        expression: "-5 mm".into(),
        ..value.clone()
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(negative));
    let refusal = rt.status_message();
    assert!(refusal.contains("nonnegative"), "{refusal}");
    assert_eq!(label(&rt).text, "25", "a refused value changes nothing");

    let missing = GuiDimensionValue {
        constraint: 9999,
        ..value
    };
    rt.handle_shell_action(&GuiShellAction::EditDimensionValue(missing));
    assert!(
        rt.status_message().contains("9999"),
        "{}",
        rt.status_message()
    );
    assert_eq!(label(&rt).text, "25");
}

#[test]
fn the_show_constraints_command_changes_the_marks() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    let marks = |rt: &Runtime| {
        let commands = rt.build_frame_commands();
        let texts = commands.constraint_glyphs.into_iter().map(|mark| mark.text);
        (commands.sketch_constraints_shown, texts.collect::<Vec<_>>())
    };
    let new = vec!["H".to_owned()];
    assert_eq!(marks(&rt), (false, new), "only the new relation");
    rt.start_command("Sketch.ShowConstraints").expect("marks");
    assert_eq!(marks(&rt), (true, vec!["Fix".to_owned(), "H".to_owned()]));
    rt.start_command("Sketch.ShowConstraints").expect("marks");
    assert_eq!(marks(&rt), (false, Vec::new()));
}

#[test]
fn a_selected_line_shows_its_marks_when_the_option_is_on() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    let mut options = rt.workspace().sketch_options().clone();
    options.show_constraints_for_selected_objects = true;
    rt.handle_shell_action(&GuiShellAction::SetSketchOptions(options));
    rt.handle_shell_action(&GuiShellAction::SetSketchConstraintMarks(false));
    frame(&mut rt);
    assert!(rt.build_frame_commands().constraint_glyphs.is_empty());
    click(&mut rt, [3.0, 1.0]);
    assert_eq!(rt.build_frame_commands().constraint_glyphs.len(), 1);
}

#[test]
fn freedom_marks_have_unit_directions_in_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_line();
    let command = "Sketch.ShowDegreesOfFreedom";
    rt.start_command(command).expect("freedom marks");
    let commands = rt.build_frame_commands();
    assert!(commands.degrees_of_freedom_shown && !commands.freedom_marks.is_empty());
    for [x, y] in commands.freedom_marks.iter().flat_map(|mark| &mark.axes) {
        assert!((x.hypot(*y) - 1.0).abs() < 1.0e-5);
    }
    frame(&mut rt);
}

/// The line of an angle is an arc around the corner, and its ends are at the two sides.
#[test]
fn the_line_of_an_angle_is_an_arc_around_the_corner() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    // Sides that are along the axes would get relations that already set the angle.
    for end in [[4.0, 1.0], [1.0, 4.0]] {
        let side = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], end]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, side);
    }
    let rows = super::sketch_tool_input_tests::entities(&mut rt, "line");
    let sides = [&rows[0]["id"], &rows[1]["id"]];
    let angle = json!({"sketchIndex": 0, "kind": "angle", "entities": sides,
        "expression": "60 deg", "textPoint": [1.5, 1.5]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, angle);
    frame(&mut rt);
    let shown = label(&rt);
    let corner = pixel(&rt, [0.0, 0.0]);
    let reach = |at: [i32; 2]| f64::from(at[0] - corner[0]).hypot(f64::from(at[1] - corner[1]));
    let radius = reach(shown.pixel);
    assert!(shown.bend.len() > 10, "{shown:?}");
    let parts: Vec<_> = shown.segments().flatten().collect();
    // Each point is rounded to a pixel.
    assert!(
        parts.iter().all(|at| (reach(*at) - radius).abs() < 2.0),
        "{shown:?}"
    );
}
