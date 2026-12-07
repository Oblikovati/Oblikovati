// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `Help.CheckForUpdates` `CommandSlice` (`#4315`).
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::SearchCommandsArgs;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace};

#[test]
fn help_check_for_updates_is_searchable_and_executable_in_repl() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());

    let matches = ws.catalog().search(&SearchCommandsArgs {
        query: "Check for Updates".into(),
    });
    assert!(
        matches
            .commands
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|m| m.id == "Help.CheckForUpdates"),
        "expected Help.CheckForUpdates in catalog search"
    );

    let spec = ws
        .start_command_in_repl("Help.CheckForUpdates", ToolLaunchMode::Create)
        .unwrap();
    assert_eq!(spec.title, "Software Update");

    let edit = ws.edit_active_tool_field("channel", PanelValue::Choice("nightly".into()));
    assert!(edit.error.is_empty());

    let res = ws.submit_command_line("Nightly");
    assert!(res.error.is_empty());
    let stable = ws.submit_command_line("Stable");
    assert!(stable.error.is_empty());
    let done = ws.submit_command_line("Done");
    assert!(done.error.is_empty());

    let started = ws.submit_command_line("UPDATE");
    assert!(started.error.is_empty());
    let checked = ws.submit_command_line("Check");
    assert!(checked.error.is_empty());

    let _ = ws.submit_command_line("UPD");
    let esc = ws.escape_command_line();
    assert!(esc.error.is_empty());
}
