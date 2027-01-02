// SPDX-License-Identifier: GPL-2.0-only
//! The menus of the sketch dimensions: the measure, driven, and the selection priority (#4439).

use super::{
    call_wire,
    sketch_marks_tests::{center, mark, marked_line, push_button},
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch, pixel, press},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiConstraintDialogKind, GuiSketchConstraint};
use oblikovati_viewport::{ViewportButton, ViewportPhysicalKey};
use serde_json::{Value, json};

fn labels(rt: &Runtime) -> Vec<(String, bool)> {
    let rows = rows(rt).into_iter();
    rows.map(|row| (row.label, row.checked)).collect()
}

/// `choose` does not click, thus the popup of the window stays open without this step.
fn close_menu(rt: &mut Runtime) {
    rt.close_viewport_menu();
    for _ in 0..3 {
        frame(rt);
    }
}

fn dimensions(rt: &mut Runtime) -> Vec<Value> {
    let listed = call_wire(rt, METHOD_SKETCH_DIMENSIONS, json!({"sketchIndex": 0}));
    listed["dimensions"].as_array().cloned().unwrap_or_default()
}

/// A line from (0, 1) to (3, 5), and the Dimension tool with this line.
fn dimension_of_a_sloping_line() -> Runtime {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 1.0], [3.0, 5.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    frame(&mut rt);
    rt.start_command("Sketch.Dimension").expect("dimension");
    frame(&mut rt);
    click(&mut rt, [1.5, 3.0]);
    rt
}

#[test]
fn the_right_button_chooses_what_the_active_tool_measures() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimension_of_a_sloping_line();
    assert!(rt.build_frame_commands().dimension_tool_active);
    let free = pixel(&rt, [-2.0, -2.0]);
    right_click(&mut rt, free);
    let offered = [
        ("Aligned", true),
        ("Vertical", false),
        ("Horizontal", false),
        ("Edit Dimension", true),
    ];
    assert_eq!(labels(&rt), offered.map(|(name, on)| (name.to_owned(), on)));
    choose(&mut rt, "Vertical");
    close_menu(&mut rt);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    let rows = dimensions(&mut rt);
    assert_eq!(rows.len(), 1, "{}", rt.status_message());
    assert_eq!(rows[0]["orientation"], "vertical");
    assert!((rows[0]["value"].as_f64().unwrap() - 4.0).abs() < 1e-6);
}

/// Dimension-aligned-16: the row is the document setting, and the tool keeps its line.
#[test]
fn edit_dimension_decides_if_the_value_editor_opens() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimension_of_a_sloping_line();
    let prompt = rt.status_message().to_owned();
    let free = pixel(&rt, [-2.0, -2.0]);
    right_click(&mut rt, free);
    choose(&mut rt, "Edit Dimension");
    let settings = rt.active_sketch_settings().expect("part settings");
    assert!(!settings.edit_dimensions_when_created);
    assert_eq!(rt.status_message(), prompt);
    close_menu(&mut rt);
    right_click(&mut rt, free);
    assert!(labels(&rt).contains(&("Edit Dimension".to_owned(), false)));
    choose(&mut rt, "Edit Dimension");
    close_menu(&mut rt);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert_eq!(dimensions(&mut rt).len(), 1, "{}", rt.status_message());
}

#[test]
fn the_menu_of_a_label_makes_the_dimension_driven_and_driving_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    for driven in [true, false] {
        let label = center(mark(&rt, "label"));
        right_click(&mut rt, label);
        assert!(labels(&rt).contains(&("Driven Dimension".to_owned(), !driven)));
        choose(&mut rt, "Driven Dimension");
        assert_eq!(dimensions(&mut rt)[0]["driven"] == true, driven);
    }
    let free = pixel(&rt, [-2.0, -2.0]);
    rt.workspace.clear_selection();
    right_click(&mut rt, free);
    assert!(
        labels(&rt)
            .iter()
            .all(|(name, _)| name != "Driven Dimension")
    );
}

#[test]
fn a_driven_dimension_of_a_fixed_line_stays_driven_with_a_notice() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let label = center(mark(&rt, "label"));
    right_click(&mut rt, label);
    choose(&mut rt, "Driven Dimension");
    let listed = call_wire(&mut rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let mut rows = listed["entities"].as_array().expect("entities").iter();
    let line = rows.find(|row| row["kind"] == "line").expect("line")["id"].clone();
    let ground = json!({"sketchIndex": 0, "kind": "ground", "entities": [line]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, ground);
    frame(&mut rt);
    let label = center(mark(&rt, "label"));
    right_click(&mut rt, label);
    choose(&mut rt, "Driven Dimension");
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::DimensionStaysDriven),
        "{}",
        rt.status_message()
    );
    assert_eq!(dimensions(&mut rt)[0]["driven"], true);
}

/// The dimension of the line, with a second line through the center of its label.
fn label_on_a_line() -> (Runtime, [i32; 2]) {
    let mut rt = marked_line();
    let label = center(mark(&rt, "label"));
    let [zero, one] = [0.0, 1.0].map(|y| f64::from(pixel(&rt, [0.0, y])[1]));
    let y = (f64::from(label[1]) - zero) / (one - zero);
    let across = json!({"sketchIndex": 0, "kind": "line", "points": [[0.5, y], [3.5, y]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, across);
    frame(&mut rt);
    (rt, label)
}

fn press_and_release(rt: &mut Runtime, position: [i32; 2]) {
    push_button(rt, ViewportButton::Left, position, true);
    push_button(rt, ViewportButton::Left, position, false);
}

#[test]
fn the_priority_decides_what_a_click_selects_first() {
    let _lease = crate::test_context::acquire();
    let (mut rt, place) = label_on_a_line();
    press_and_release(&mut rt, place);
    assert_eq!(rt.workspace().selected_sketch_entities().len(), 1);
    assert!(rt.workspace().selected_sketch_dimensions().is_empty());

    rt.start_command("Sketch.SelectionPriority").expect("menu");
    frame(&mut rt);
    let offered = [
        ("Sketch Priority", true),
        ("Annotation Priority", false),
        ("Select Face and Edges", false),
    ];
    assert_eq!(labels(&rt), offered.map(|(name, on)| (name.to_owned(), on)));
    choose(&mut rt, "Annotation Priority");
    close_menu(&mut rt);
    press_and_release(&mut rt, place);
    assert_eq!(rt.workspace().selected_sketch_dimensions().len(), 1);
    assert!(rt.workspace().selected_sketch_entities().is_empty());
}

/// Geometry-format-01: the click at the end of a line then selects the line and not its point.
#[test]
fn select_face_and_edges_takes_the_curve_before_its_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let place = pixel(&rt, [4.0, 1.0]);
    press_and_release(&mut rt, place);
    let point = rt.workspace().selected_sketch_entities();
    rt.start_command("Sketch.SelectionPriority").expect("menu");
    frame(&mut rt);
    choose(&mut rt, "Select Face and Edges");
    close_menu(&mut rt);
    press_and_release(&mut rt, place);
    let curve = rt.workspace().selected_sketch_entities();
    assert_eq!((point.len(), curve.len()), (1, 1));
    assert_ne!(point, curve);
}

#[test]
fn the_priority_menu_needs_an_open_sketch_and_the_cursor_shows_the_constraint() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let shown = |rt: &Runtime| rt.build_frame_commands().active_sketch_constraint;
    assert_eq!(shown(&rt), None);
    rt.start_command("Sketch.Vertical").expect("tool");
    assert_eq!(shown(&rt), Some(GuiSketchConstraint::Vertical));
    let refused = rt.start_command("Sketch.SelectionPriority");
    assert!(refused.unwrap_err().contains("without an active tool"));
}
