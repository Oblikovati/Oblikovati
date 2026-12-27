// SPDX-License-Identifier: GPL-2.0-only
//! The state of an add-in stays between two hosts, and the add-ins get the events (#4387).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Files = Workspace<MemoryDocumentFiles>;

/// One poll of the window makes one host and drops it after the call.
fn poll(workspace: &mut Files, method: &str, args: Value) -> Value {
    let mut guids = SeqGuids::default();
    call(
        &WorkspaceHost::new(workspace, &mut guids, "test"),
        method,
        args,
    )
}

fn types(events: &[Value]) -> Vec<&str> {
    events
        .iter()
        .map(|event| event["type"].as_str().unwrap())
        .collect()
}

fn hole_command() -> Value {
    json!({"id": "Acme.Hole", "displayName": "Acme Hole", "category": "Acme", "enabled": true})
}

#[test]
fn each_registration_of_an_addin_is_there_in_the_next_host() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    poll(&mut ws, METHOD_COMMANDS_CREATE, hole_command());
    let window = json!({"window": {"id": "acme.window", "title": "Acme", "visible": true}});
    poll(&mut ws, METHOD_DOCKABLE_WINDOWS_SET, window);
    let panel = json!({"panel": {"id": "acme.task", "title": "Acme task"}});
    poll(&mut ws, METHOD_TASK_PANEL_SHOW, panel);
    let commands = poll(&mut ws, METHOD_COMMANDS_LIST, json!({}));
    assert!(commands.to_string().contains("Acme.Hole"), "{commands}");
    let windows = poll(&mut ws, METHOD_DOCKABLE_WINDOWS_LIST, json!({}));
    assert!(windows.to_string().contains("acme.window"), "{windows}");
}

#[test]
fn an_addin_command_tells_the_addins_about_its_start_and_its_end() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    poll(&mut ws, METHOD_COMMANDS_CREATE, hole_command());
    ws.take_addin_events();
    poll(&mut ws, METHOD_COMMANDS_EXECUTE, json!({"id": "Acme.Hole"}));
    let events = ws.take_addin_events();
    assert_eq!(
        events,
        [
            json!({"type": EVENT_COMMAND_STARTED, "command": "Acme.Hole"}),
            json!({"type": EVENT_COMMAND_ENDED, "command": "Acme.Hole", "failed": false}),
        ]
    );
    assert!(ws.take_addin_events().is_empty(), "each event comes once");
}

#[test]
fn the_window_starts_only_the_commands_of_the_addins() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    poll(&mut ws, METHOD_COMMANDS_CREATE, hole_command());
    assert_eq!(ws.start_addin_command("Acme.Hole"), Ok(true));
    assert_eq!(ws.start_addin_command("Create.Extrude"), Ok(false));
    let off = json!({"id": "Acme.Hole", "enabled": false});
    poll(&mut ws, METHOD_COMMANDS_SET_STATE, off);
    let refused = ws.start_addin_command("Acme.Hole").unwrap_err();
    assert!(refused.contains("Acme.Hole"), "{refused}");
    let ends = ws.take_addin_events();
    assert_eq!(ends.last().unwrap()["failed"], true, "{ends:?}");
}

#[test]
fn a_document_has_its_name_in_each_event_until_it_closes() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    let part = json!({"type": "part", "name": "Bracket"});
    let id = poll(&mut ws, METHOD_DOCUMENTS_CREATE, part)["id"].clone();
    let created = ws.take_addin_events();
    assert!(
        types(&created).contains(&EVENT_DOCUMENT_CREATED),
        "{created:?}"
    );
    assert!(
        types(&created).contains(&EVENT_DOCUMENT_ACTIVATED),
        "{created:?}"
    );
    assert!(
        created.iter().all(|event| event["document"] == "Bracket"),
        "{created:?}"
    );
    let close = json!({"id": id, "force": true});
    poll(&mut ws, METHOD_DOCUMENTS_CLOSE, close);
    let closed = ws.take_addin_events();
    let event = closed
        .iter()
        .find(|event| event["type"] == EVENT_DOCUMENT_CLOSED)
        .unwrap();
    assert_eq!((&event["document"], &event["id"]), (&json!("Bracket"), &id));
}

#[test]
fn an_addin_hears_when_its_environment_starts_and_ends() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    let fem = json!({"environment": {"id": "acme.fem", "displayName": "FEM"}});
    poll(&mut ws, METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT, fem);
    let start = json!({"id": "acme.fem"});
    poll(&mut ws, METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT, start);
    let base = json!({"environment": 0});
    poll(&mut ws, METHOD_UI_ACTIVATE_ENVIRONMENT, base);
    let events = ws.take_addin_events();
    assert_eq!(types(&events), [EVENT_ENVIRONMENT_CHANGED; 2], "{events:?}");
    assert_eq!(events[0]["id"], "acme.fem");
    assert_eq!(events[1].get("id"), None, "the exit names no environment");
}

#[test]
fn an_unknown_command_gets_a_refusal_that_names_it() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let refused = call_err(&host, METHOD_COMMANDS_EXECUTE, json!({"id": "Acme.None"}));
    assert!(refused.contains("Acme.None"), "{refused}");
}

#[test]
fn task_panel_and_client_graphics_persist_between_hosts() {
    let mut ws = Files::new(MemoryDocumentFiles::default());
    let panel = json!({"panel": {"id": "probe.panel", "title": "t", "controls": []}});
    assert_eq!(poll(&mut ws, METHOD_TASK_PANEL_SHOW, panel)["ok"], true);
    assert_eq!(
        poll(
            &mut ws,
            METHOD_TASK_PANEL_CLOSE,
            json!({"id": "probe.panel"})
        )["ok"],
        true
    );

    poll(&mut ws, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let primitive =
        json!({"kind": "triangles", "coordinates": [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]});
    let group =
        json!({"clientId": "probe.gfx", "nodes": [{"id": "tri", "primitives": [primitive]}]});
    assert_eq!(
        poll(&mut ws, METHOD_CLIENT_GRAPHICS_SET, group)["primitiveCount"],
        1
    );
    let listed = poll(&mut ws, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
    assert_eq!(listed["groups"][0]["clientId"], "probe.gfx", "{listed}");
}
