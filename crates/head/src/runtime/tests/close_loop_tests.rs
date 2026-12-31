// SPDX-License-Identifier: GPL-2.0-only
//! Close Loop of selected sketch curves: its instructions and its selection (#4430).

use super::{
    sketch_tool_input_tests::{Runtime, frame, pixel},
    spline_insert_tests::with_spline,
    viewport_menu_tests::right_click,
};
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
use oblikovati_gui::GuiShellAction;

const COMMAND: &str = "Sketch.CloseLoop";

/// The instructions are open, and the command that takes the clicks.
fn state(rt: &Runtime) -> (bool, Option<String>) {
    let notice = rt.build_frame_commands().close_loop_notice;
    (notice, rt.active_sketch_tool())
}

fn asked() -> Runtime {
    let (mut rt, _) = with_spline("controlSpline");
    rt.start_command(COMMAND).expect("the instructions");
    frame(&mut rt);
    rt
}

fn answer(rt: &mut Runtime, accepted: bool) {
    rt.handle_shell_action(&GuiShellAction::AnswerCloseLoop(accepted));
    frame(rt);
}

#[test]
fn the_instructions_come_before_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = asked();
    assert_eq!(state(&rt), (true, None));
    answer(&mut rt, true);
    assert_eq!(state(&rt), (false, Some(COMMAND.into())));
    let status = rt.status_message();
    assert!(status.contains("Select sketch geometry"), "{status:?}");
    assert_eq!(rt.sketch_picks("entities").len(), 1);
}

/// A gap stays, thus there is nothing to undo.
#[test]
fn a_loop_without_ends_that_touch_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = asked();
    answer(&mut rt, true);
    let step = |rt: &Runtime| rt.workspace().active_document().unwrap().generation();
    let before = step(&rt);
    rt.commit_panel_tool(false);
    frame(&mut rt);
    assert_eq!(state(&rt), (false, None));
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(step(&rt), before);
}

#[test]
fn ok_in_the_menu_accepts_the_selected_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = asked();
    answer(&mut rt, true);
    let free = pixel(&rt, [1.5, -2.0]);
    right_click(&mut rt, free);
    let sectors = rt.viewport_menu().expect("the menu of Close Loop").sectors;
    let labels: Vec<_> = sectors.iter().map(|it| it.row.label.as_str()).collect();
    assert_eq!(labels, ["OK", "Cancel (ESC)"]);
    rt.handle_shell_action(&sectors[0].row.action);
    frame(&mut rt);
    assert_eq!(state(&rt), (false, None));
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn cancel_starts_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = asked();
    answer(&mut rt, false);
    assert_eq!(state(&rt), (false, None));
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn a_suppressed_message_starts_the_selection_at_once() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_spline("controlSpline");
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
        prompt: ApplicationPrompt::CloseLoop,
        frequency: PromptFrequency::SuppressForSession,
    });
    rt.start_command(COMMAND).expect("the selection");
    assert_eq!(state(&rt), (false, Some(COMMAND.into())));
}

#[test]
fn the_instructions_end_with_their_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = asked();
    let part = serde_json::json!({"type": "part"});
    super::call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    frame(&mut rt);
    assert_eq!(state(&rt), (false, None));
    assert!(rt.start_command(COMMAND).is_err());
}

#[path = "sketch_doctor_tests.rs"]
mod sketch_doctor_tests;
