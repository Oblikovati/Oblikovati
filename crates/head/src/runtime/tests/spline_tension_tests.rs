// SPDX-License-Identifier: GPL-2.0-only
//! The Spline Tension window of a selected interpolation spline (#4430).

use super::{
    sketch_tool_input_tests::{Runtime, frame},
    spline_insert_tests::with_spline,
};
use oblikovati_gui::{GuiShellAction, GuiTensionChange as Change};

/// A sketch whose window for its selected spline is open.
fn with_window() -> Runtime {
    let (mut rt, _) = with_spline("spline");
    rt.start_command("Sketch.SplineTension")
        .expect("the window");
    rt
}

fn change(rt: &mut Runtime, change: Change) {
    rt.handle_shell_action(&GuiShellAction::SplineTension(change));
    frame(rt);
}

/// The accepted tension of the spline, and the tension that the open window starts with.
fn tensions(rt: &Runtime) -> [Option<u8>; 2] {
    let shown = rt.build_frame_commands().spline_tension;
    [rt.workspace().selected_spline_tension(), shown]
}

#[test]
fn a_preview_leaves_the_spline_and_cancel_closes_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    assert_eq!(tensions(&rt), [Some(0), Some(0)]);
    frame(&mut rt);
    rt.take_sketch_preview();
    change(&mut rt, Change::Preview(60));
    assert!(rt.take_sketch_preview().is_some(), "a second curve");
    assert_eq!(tensions(&rt), [Some(0), Some(0)]);
    change(&mut rt, Change::Cancel);
    assert_eq!(tensions(&rt), [Some(0), None]);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn an_accepted_tension_is_one_step_of_undo() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    change(&mut rt, Change::Preview(60));
    change(&mut rt, Change::Accept(50));
    assert_eq!(tensions(&rt), [Some(50), None]);
    rt.start_command("Edit.Undo").expect("undo");
    let spline = selected_after(&mut rt);
    assert_eq!(spline, Some(0));
    rt.start_command("Edit.Redo").expect("redo");
    assert_eq!(selected_after(&mut rt), Some(50));
}

/// The tension of the only spline; Undo can drop the selection.
fn selected_after(rt: &mut Runtime) -> Option<u8> {
    let splines = super::sketch_tool_input_tests::entities(rt, "spline");
    let id = splines[0]["id"].as_u64().expect("an id");
    rt.workspace_mut().select_sketch_entity(id, false);
    rt.workspace().selected_spline_tension()
}

/// A window of an earlier spline must not come back for the next one.
#[test]
fn the_window_ends_when_its_spline_is_not_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    rt.workspace_mut().clear_selection();
    frame(&mut rt);
    assert_eq!(selected_after(&mut rt), Some(0));
    assert_eq!(tensions(&rt), [Some(0), None]);
}

#[test]
fn the_window_needs_a_selected_interpolation_spline() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    let refused = rt.start_command("Sketch.SplineTension");
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(rt.build_frame_commands().spline_tension, None);
}
