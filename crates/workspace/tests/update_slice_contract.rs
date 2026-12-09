// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `Help.CheckForUpdates` `CommandSlice` (`#4315`).
#![allow(unused_crate_dependencies)]

use oblikovati_api::{
    client::Client,
    types::{UPDATE_CHANNEL_NIGHTLY, UPDATE_CHANNEL_STABLE, UPDATE_PHASE_IDLE},
    wire::{
        METHOD_APPLICATION_APPLY_UPDATE, METHOD_APPLICATION_CHECK_UPDATES,
        METHOD_APPLICATION_DOWNLOAD_UPDATE, METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        METHOD_APPLICATION_UPDATE_STATUS, SearchCommandsArgs, SetUpdateChannelArgs,
    },
};
use oblikovati_command_core::{CommandSlice, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{CheckForUpdatesSlice, MemoryDocumentFiles, Workspace, WorkspaceHost};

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

struct TestGuids;
impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        Ok("00000000-0000-4000-8000-000000000001".parse().unwrap())
    }
}

#[test]
fn update_slice_and_workspace_host_expose_all_five_v0170_wire_endpoints() {
    let endpoints = CheckForUpdatesSlice
        .wire_handler()
        .into_option()
        .expect("wire endpoints");
    let methods: Vec<&str> = endpoints.iter().map(|e| e.method).collect();
    assert_eq!(
        methods,
        vec![
            METHOD_APPLICATION_UPDATE_STATUS,
            METHOD_APPLICATION_CHECK_UPDATES,
            METHOD_APPLICATION_DOWNLOAD_UPDATE,
            METHOD_APPLICATION_APPLY_UPDATE,
            METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        ]
    );
    let supported = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for method in &methods {
        assert!(supported.iter().any(|m| m == method), "missing {method}");
    }

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.0017000.1.0");
    let client = Client::new(&host);

    let initial = client.application().update_status().unwrap();
    assert_eq!(initial.status.current_version, "0.0017000.1.0");
    assert_eq!(initial.status.channel, UPDATE_CHANNEL_STABLE);
    assert_eq!(initial.status.phase, UPDATE_PHASE_IDLE);

    let nightly = client
        .application()
        .set_update_channel(&SetUpdateChannelArgs {
            channel: UPDATE_CHANNEL_NIGHTLY,
        })
        .unwrap();
    assert_eq!(nightly.status.channel, UPDATE_CHANNEL_NIGHTLY);
    assert!(client.application().check_updates().is_err());
    assert!(client.application().download_update().is_err());
    assert!(
        client
            .application()
            .apply_update(&oblikovati_api::wire::ApplyUpdateArgs::default())
            .is_err()
    );
}
