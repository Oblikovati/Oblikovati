// SPDX-License-Identifier: GPL-2.0-only
//! Undo and Redo go through Finish Sketch, and Escape stops the choice of a sketch plane (#4430).
use super::model_selection_tests::{Runtime, runtime_over_box};
use oblikovati_gui::{GuiOriginPlaneKind, GuiShellAction};

const PLANE: GuiShellAction = GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xz);

fn sketch_count(rt: &Runtime) -> usize {
    let part = rt.workspace.active_document().and_then(|it| it.as_part());
    part.expect("a part").document().sketches().sketches().len()
}

/// The box has one sketch; the test starts and leaves a second one.
fn runtime_with_finished_sketch() -> Runtime {
    let mut rt = runtime_over_box();
    rt.handle_shell_action(&PLANE);
    assert!(rt.active_sketch().is_some());
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert_eq!((rt.active_sketch(), sketch_count(&rt)), (None, 2));
    rt
}

fn undo(rt: &mut Runtime) {
    rt.handle_shell_action(&GuiShellAction::Undo);
}

fn redo(rt: &mut Runtime) {
    rt.handle_shell_action(&GuiShellAction::Redo);
}

#[test]
fn undo_opens_a_finished_sketch_before_it_removes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_finished_sketch();
    undo(&mut rt);
    assert_eq!(sketch_count(&rt), 2);
    let open = rt.active_sketch();
    assert!(open.is_some(), "{}", rt.status_message);
    undo(&mut rt);
    assert_eq!((rt.active_sketch(), sketch_count(&rt)), (None, 1));
    redo(&mut rt);
    assert_eq!((rt.active_sketch(), sketch_count(&rt)), (open, 2));
    redo(&mut rt);
    assert_eq!((rt.active_sketch(), sketch_count(&rt)), (None, 2));
}

#[test]
fn a_new_change_ends_the_redo_of_finish_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_finished_sketch();
    undo(&mut rt);
    rt.handle_shell_action(&PLANE);
    undo(&mut rt);
    assert_eq!((rt.active_sketch(), sketch_count(&rt)), (None, 2));
    redo(&mut rt);
    assert_eq!(sketch_count(&rt), 3, "Redo makes the newest sketch again");
}

#[test]
fn escape_stops_the_choice_of_a_plane() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.shell_mut().ask_for_plane();
    rt.escape_active_interaction();
    assert!(!rt.shell_mut().cancel_plane_choice(), "Escape ended it");
}
