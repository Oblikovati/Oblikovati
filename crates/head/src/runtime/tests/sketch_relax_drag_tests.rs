// SPDX-License-Identifier: GPL-2.0-only
//! The mouse drags the geometry of the open sketch only while Relax Mode is on (#4430).

use super::sketch_tool_input_tests::{Runtime, entities, frame, hover, open_sketch, press};
use super::sketch_window_tests::{button, hold};
use oblikovati_gui::ShellPanelKind;
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

/// A horizontal line from (-3, 0.5) to (-1, 0.5) with a fixed start.
fn horizontal_line() -> Runtime {
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    for end in [[-3.0, 0.5], [-1.0, 0.5]] {
        super::sketch_tool_input_tests::click(&mut rt, end);
    }
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    let line = entities(&mut rt, "line")[0]["id"].clone();
    let near = rt.workspace().sketch_entities_near([-3.0, 0.5], 0.1);
    let start = json!(near.first().expect("the start point").0);
    for (kind, entity) in [("horizontal", line), ("fix", start)] {
        let relation = json!({"sketchIndex": 0, "kind": kind, "entities": [entity]});
        super::call_wire(&mut rt, "sketch.addConstraint", relation);
    }
    frame(&mut rt);
    rt
}

fn relax(rt: &mut Runtime) {
    rt.open_shell_panel(ShellPanelKind::ConstraintSettings);
    let on = oblikovati_command_core::PanelValue::Toggle(true);
    rt.edit_shell_panel_field("relax_mode", on);
    rt.commit_shell_panel(false);
}

fn end(rt: &mut Runtime) -> [f64; 2] {
    let line = entities(rt, "line").remove(0);
    [0, 1].map(|axis| line["points"][1][axis].as_f64().expect("coordinate"))
}

fn is_near(place: [f64; 2], expected: [f64; 2]) {
    let away = (place[0] - expected[0]).hypot(place[1] - expected[1]);
    assert!(away < 0.05, "expected {expected:?}, got {place:?}");
}

#[test]
fn the_end_of_a_line_follows_the_mouse_and_its_relation_goes_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = horizontal_line();
    hold(&mut rt, [-1.0, 0.5], [-1.0, 2.0]);
    button(&mut rt, [-1.0, 2.0], false);
    is_near(end(&mut rt), [-1.0, 0.5]);
    relax(&mut rt);
    hold(&mut rt, [-1.0, 0.5], [-1.0, 2.0]);
    assert!(rt.held_geometry_strokes().is_some(), "the drag is visible");
    is_near(end(&mut rt), [-1.0, 0.5]);
    button(&mut rt, [-1.0, 2.0], false);
    is_near(end(&mut rt), [-1.0, 2.0]);
    let status = rt.status_message().to_owned();
    assert!(status.contains("removed horizontal"), "{status}");
}

#[test]
fn escape_ends_the_drag() {
    let _lease = crate::test_context::acquire();
    let mut rt = horizontal_line();
    relax(&mut rt);
    hold(&mut rt, [-1.0, 0.5], [-1.0, 2.0]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    hover(&mut rt, [-1.0, 2.2]);
    assert!(rt.held_geometry_strokes().is_none());
    button(&mut rt, [-1.0, 2.2], false);
    is_near(end(&mut rt), [-1.0, 0.5]);
}
