// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::{
    shell_actions::scene_delete::tests::{Runtime, bodies, box_and_line},
    tests::part_panel_picks_tests::{click_at, frame},
};
use oblikovati_gui::GuiCommandState;

fn run(rt: &mut Runtime, command: &str) -> String {
    rt.start_command(command).unwrap();
    frame(rt);
    rt.status_message().to_owned()
}

fn state(rt: &mut Runtime) -> GuiCommandState {
    frame(rt);
    rt.build_frame_commands()
}

/// The box and a picked line.
fn picked_line() -> Runtime {
    let mut rt = box_and_line();
    click_at(&mut rt, [1.0, -0.5]);
    rt
}

#[test]
fn a_copy_without_a_pick_keeps_the_clipboard() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_line();
    assert!(state(&mut rt).can_copy);
    assert_eq!(run(&mut rt, PASTE), EMPTY);
    assert_eq!(run(&mut rt, COPY), "1 objects copied");
    rt.clear_picked_items().unwrap();
    assert!(!state(&mut rt).can_copy);
    assert_eq!(run(&mut rt, COPY), NOTHING);
    assert_eq!(run(&mut rt, PASTE), "1 objects pasted");
    assert_eq!(bodies(&mut rt), 3);
    assert_eq!(rt.picked_items().unwrap().len(), 1, "the pasted line");
}

#[test]
fn a_cut_is_one_undo_step_and_the_clipboard_keeps_the_object() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_line();
    run(&mut rt, CUT);
    assert_eq!(bodies(&mut rt), 1);
    assert_eq!(state(&mut rt).undo_label.as_deref(), Some("Cut"));
    run(&mut rt, "edit.undo");
    assert_eq!(bodies(&mut rt), 2);
    run(&mut rt, PASTE);
    assert_eq!(bodies(&mut rt), 3);
}

#[test]
fn a_solid_stays_out_of_the_clipboard() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    click_at(&mut rt, [0.0, 0.0]);
    assert_eq!(run(&mut rt, CUT), NOTHING);
    assert_eq!(bodies(&mut rt), 2);
}

#[test]
fn the_duplicate_tool_starts_with_the_picked_objects() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked_line();
    run(&mut rt, OBJECT_TOOLS[0]);
    assert_eq!(rt.selected_items("objects").len(), 1);
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::Ok);
    assert_eq!(bodies(&mut rt), 3);
}
