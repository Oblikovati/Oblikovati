// SPDX-License-Identifier: GPL-2.0-only

//! Each click on a spline adds a point to it until the user ends the command, and the status bar
//! shows no result of an earlier command (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{
        Runtime, active_tool, click, entities, frame, open_sketch, pixel, press,
    },
    viewport_menu_tests::right_click,
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const PROMPT: &str = "Select point to insert: a position on the spline for more control";
const TOOL: &str = "Sketch.Spline.InsertPoint";

/// An open sketch with a selected spline of this kind. Its middle is at (2, 1.5) or (2, 2).
pub(super) fn with_spline(kind: &str) -> (Runtime, u64) {
    let mut rt = open_sketch();
    let spline = json!({
        "sketchIndex": 0, "kind": kind,
        "points": [[0.0, 0.0], [1.0, 2.0], [3.0, 2.0], [4.0, 0.0]],
    });
    let made = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, spline);
    let id = made["entityId"].as_u64().expect("spline id");
    frame(&mut rt);
    rt.workspace_mut().select_sketch_entity(id, false);
    (rt, id)
}

fn point_count(rt: &mut Runtime, kind: &str) -> usize {
    let splines = entities(rt, kind);
    splines[0]["points"].as_array().expect("points").len()
}

#[test]
fn each_click_on_the_curve_adds_a_control_vertex_and_is_one_step_of_undo() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    rt.start_command("Sketch.SplineInsertVertex")
        .expect("insert");
    assert_eq!(rt.status_message(), PROMPT);
    click(&mut rt, [2.0, 1.5]);
    assert_eq!(point_count(&mut rt, "controlPointSpline"), 5);
    click(&mut rt, [0.0, 0.0]);
    assert_eq!(point_count(&mut rt, "controlPointSpline"), 6);
    assert!(rt.build_frame_commands().sketch_pick_cue.is_some());
    press(&mut rt, &[Key::Escape]);
    assert_eq!(rt.build_frame_commands().sketch_pick_cue, None);
    assert_eq!(active_tool(&rt).as_deref(), Some(TOOL));
    assert_eq!(rt.status_message(), PROMPT);
    press(&mut rt, &[Key::Escape]);
    assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
    rt.start_command("Edit.Undo").expect("undo");
    assert_eq!(point_count(&mut rt, "controlPointSpline"), 5);
    assert_eq!(rt.status_message(), "Ready");
    rt.start_command("Edit.Redo").expect("redo");
    assert_eq!(point_count(&mut rt, "controlPointSpline"), 6);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn a_click_beside_the_curve_adds_nothing_and_keeps_the_command() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    rt.start_command("Sketch.SplineInsertPoint")
        .expect("insert");
    click(&mut rt, [-3.0, -3.0]);
    assert_eq!(point_count(&mut rt, "spline"), 4);
    assert_eq!(active_tool(&rt).as_deref(), Some(TOOL));
    assert_eq!(rt.status_message(), PROMPT);
}

#[test]
fn the_menu_of_the_command_offers_ok_and_cancel_and_escape_ends_both() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    rt.start_command("Sketch.SplineInsertPoint")
        .expect("insert");
    let free = pixel(&rt, [-3.0, -3.0]);
    right_click(&mut rt, free);
    let menu = rt.viewport_menu().expect("menu of the command");
    let labels: Vec<&str> = menu
        .sectors
        .iter()
        .map(|it| it.row.label.as_str())
        .collect();
    assert_eq!(labels, ["OK", "Cancel Esc"]);
    press(&mut rt, &[Key::Escape]);
    assert!(rt.viewport_menu().is_none());
    assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
}

/// Spline-control-vertex-24a: the window still reports the menu when its row acts.
#[test]
fn cancel_in_the_menu_of_the_command_ends_the_command() {
    let _lease = crate::test_context::acquire();
    for sector in [0, 1] {
        let (mut rt, _) = with_spline("controlSpline");
        rt.start_command("Sketch.SplineInsertPoint")
            .expect("insert");
        click(&mut rt, [2.0, 1.5]);
        assert!(rt.build_frame_commands().sketch_pick_cue.is_some());
        let free = pixel(&rt, [-3.0, -3.0]);
        right_click(&mut rt, free);
        rt.frame.popup_open = true;
        let menu = rt.viewport_menu().expect("menu of the command");
        rt.handle_shell_action(&menu.sectors[sector].row.action);
        assert!(rt.viewport_menu().is_none());
        assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
    }
}

/// Spline-interpolation-32.
#[test]
fn the_first_escape_ends_insert_point_of_an_interpolation_spline() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    rt.start_command("Sketch.SplineInsertPoint")
        .expect("insert");
    click(&mut rt, [1.0, 2.0]);
    assert_eq!(point_count(&mut rt, "spline"), 5);
    press(&mut rt, &[Key::Escape]);
    assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
}

#[test]
fn escape_in_the_menu_after_an_insertion_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    rt.start_command("Sketch.SplineInsertPoint")
        .expect("insert");
    click(&mut rt, [2.0, 1.5]);
    let free = pixel(&rt, [-3.0, -3.0]);
    right_click(&mut rt, free);
    press(&mut rt, &[Key::Escape]);
    assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
}

#[test]
fn escape_from_the_sketch_menu_takes_away_the_last_result() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    rt.start_command("Sketch.SplineToggleClose").expect("close");
    assert_ne!(rt.status_message(), "Ready");
    let free = pixel(&rt, [-3.0, -3.0]);
    right_click(&mut rt, free);
    press(&mut rt, &[Key::Escape]);
    assert!(rt.viewport_menu().is_none());
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn a_reset_handle_has_the_curvature_mode() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("spline");
    let near = rt.workspace().sketch_entities_near([1.0, 2.0], 0.2);
    let point = near.into_iter().find(|(_, kind)| kind.0 == "point");
    let point = point.expect("a fit point").0;
    rt.workspace_mut().select_sketch_entity(point, false);
    for command in ["Sketch.SplineToggleHandle", "Sketch.SplineHandleFlat"] {
        rt.start_command(command).expect(command);
    }
    rt.start_command("Sketch.SplineResetHandle").expect("reset");
    let checked = rt.sketch_item_rows().into_iter().filter(|row| row.checked);
    let checked: Vec<String> = checked.map(|row| row.label).collect();
    assert_eq!(checked, ["Activate Handle", "Curvature"]);
}

/// Spline-interpolation-02 and spline-control-vertex-02.
#[test]
fn enter_after_one_point_tells_the_cause_and_asks_for_the_first_point_again() {
    let _lease = crate::test_context::acquire();
    for command in ["Sketch.Spline", "Sketch.Spline.ControlVertex"] {
        let mut rt = open_sketch();
        rt.start_command(command).expect("spline tool");
        click(&mut rt, [0.0, 0.0]);
        press(&mut rt, &[Key::Enter]);
        let notice = rt.frame.sheet_notice.as_ref().expect("message");
        assert_eq!((notice.title, notice.answer), ("Create Spline", "Cancel"));
        assert!(notice.text.contains("at least two points"));
        assert_eq!(rt.status_message(), "Select first point", "{command}");
        rt.handle_shell_action(&GuiShellAction::CloseSheetNotice);
        assert_eq!(rt.status_message(), "Select first point", "{command}");
        assert!(rt.sketch_picks("points").is_empty(), "{command}");
        assert_eq!(active_tool(&rt).as_deref(), Some(command));
    }
}

/// Spline-interpolation-05.
#[test]
fn enter_keeps_the_spline_and_the_tool_asks_for_another_one() {
    let _lease = crate::test_context::acquire();
    for (command, kind) in [
        ("Sketch.Spline", "spline"),
        ("Sketch.Spline.ControlVertex", "controlPointSpline"),
    ] {
        let mut rt = open_sketch();
        rt.start_command(command).expect("spline tool");
        for at in [[0.0, 0.0], [2.0, 1.0], [4.0, 0.0]] {
            click(&mut rt, at);
        }
        press(&mut rt, &[Key::Enter]);
        assert_eq!(point_count(&mut rt, kind), 3, "{command}");
        assert_eq!(rt.status_message(), "Select first point", "{command}");
        press(&mut rt, &[Key::Enter]);
        assert_eq!(rt.status_message(), "Select first point", "{command}");
        assert_eq!(active_tool(&rt).as_deref(), Some(command));
    }
}

/// Escape answers the message only, and the tool goes on.
#[test]
fn escape_closes_the_message_of_a_short_spline_and_not_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Spline").expect("spline tool");
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[Key::Enter]);
    press(&mut rt, &[Key::Escape]);
    assert!(rt.frame.sheet_notice.is_none());
    assert_eq!(active_tool(&rt).as_deref(), Some("Sketch.Spline"));
    // The window reports the message until its popup is gone.
    for _ in 0..5 {
        frame(&mut rt);
    }
    assert!(!rt.frame.popup_open);
    press(&mut rt, &[Key::Escape]);
    assert_eq!((active_tool(&rt), rt.status_message()), (None, "Ready"));
}
