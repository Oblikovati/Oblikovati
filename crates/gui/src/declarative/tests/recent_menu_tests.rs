// SPDX-License-Identifier: GPL-2.0-only
//! Clear History in the File menu (#4405).

use super::browser_rows_tests::Probe;
use crate::{
    GuiCommandState, GuiPointerButton, GuiRecentAction, GuiRecentDocument, GuiShellAction,
};

fn recent(name: &str, pinned: bool) -> GuiRecentDocument {
    GuiRecentDocument::of_file(name, 0, pinned, std::time::SystemTime::UNIX_EPOCH)
}

#[test]
fn clear_history_needs_a_file_without_a_pin() {
    let _lease = crate::test_context::acquire();
    let pinned = recent("/work/a.opd", true);
    for (files, can_clear) in [
        (Vec::new(), false),
        (vec![pinned.clone()], false),
        (vec![pinned, recent("/work/b.opd", false)], true),
    ] {
        let mut probe = Probe::new(GuiCommandState {
            recent_documents: files,
            ..Default::default()
        });
        probe.press("File", GuiPointerButton::Left);
        assert_eq!(probe.find("Clear History").enabled, can_clear);
        if can_clear {
            let actions = probe.press("Clear History", GuiPointerButton::Left);
            let clear = GuiShellAction::Recent(GuiRecentAction::ClearUnpinned);
            assert_eq!(actions, [clear]);
        }
    }
}
