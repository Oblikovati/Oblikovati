// SPDX-License-Identifier: GPL-2.0-only
//! The command that Reinvoke Last starts (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{frame, runtime_over_box};

#[test]
fn a_pick_and_an_undo_keep_the_last_command() {
    let mut last = LastCommand::default();
    last.note("Surface.Round");
    let between = [
        "Select.PickObject",
        "Tool.Cancel",
        "View.Pan",
        "edit.undo",
        "Edit.Redo",
    ];
    for passed in between.into_iter().chain([REINVOKE]) {
        last.note(passed);
        assert_eq!(last.0.as_deref(), Some("Surface.Round"), "{passed}");
    }
    last.note("Edit.DuplicateObject");
    assert_eq!(last.0.as_deref(), Some("Edit.DuplicateObject"));
}

#[test]
fn reinvoke_last_opens_the_panel_of_the_last_command_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert_eq!(rt.start_command(REINVOKE), Err(NO_COMMAND.to_owned()));
    rt.start_command("Edit.DuplicateObject").unwrap();
    frame(&mut rt);
    let title = |rt: &DesktopRuntime<_>| {
        let spec = rt.shell.property_panel().active_spec();
        spec.map(|spec| spec.title.clone())
    };
    let opened = title(&rt);
    assert!(opened.is_some());
    rt.shell.close_property_panel();
    rt.start_command("Select.PickObject").unwrap();
    rt.start_command(REINVOKE).unwrap();
    frame(&mut rt);
    assert_eq!(title(&rt), opened);
}
