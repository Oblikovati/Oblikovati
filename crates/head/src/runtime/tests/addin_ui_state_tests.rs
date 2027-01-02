// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4387: desktop host preserves add-in UI state across wire calls and frames
//! (parallel environments, add-in commands, task panels, and client graphics).

use super::{call_wire, dummy_capture};
use crate::runtime::{
    DesktopRuntime,
    wire_server::{WireRequest, dispatch_wire_request},
};
use oblikovati_api::wire::*;
use oblikovati_viewport::ViewportGraphicShape;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap()
}

fn step_labels(rt: &mut Runtime) -> Vec<String> {
    let output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
    output
        .accessible_widgets
        .into_iter()
        .map(|widget| widget.label)
        .collect()
}

fn wire_request(rt: &mut Runtime, id: u64, method: &str, params: Value) -> Value {
    let req = WireRequest {
        id,
        method: method.into(),
        params,
    };
    let mut cap = dummy_capture;
    let reply = dispatch_wire_request(rt, &req, &mut cap);
    assert!(
        reply.error.is_none(),
        "wire {method} failed: {:?}",
        reply.error
    );
    reply.ok.unwrap_or(Value::Null)
}

fn probe_triangle_group() -> Value {
    let primitive =
        json!({"kind": "triangles", "coordinates": [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]});
    let node = json!({"id": "tri", "primitives": [primitive]});
    json!({"clientId": "probe.gfx", "nodes": [node]})
}

#[test]
fn parallel_environment_persists_across_wire_calls_and_frames() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    let reg = json!({"environment": {"id": "probe.env", "displayName": "Probe"}});
    assert_eq!(
        call_wire(&mut rt, METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT, reg)["ok"],
        true
    );
    step_labels(&mut rt);
    let act = json!({"id": "probe.env"});
    assert_eq!(
        call_wire(&mut rt, METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT, act)["ok"],
        true
    );
    step_labels(&mut rt);

    let listed = call_wire(&mut rt, METHOD_UI_LIST_ENVIRONMENTS, json!({}));
    let envs = listed["environments"].as_array().unwrap();
    assert!(
        envs.iter()
            .any(|e| e["name"] == "Probe" && e["active"] == true),
        "expected active Probe environment in {listed}"
    );
    let events = rt.workspace_mut().take_addin_events();
    assert!(
        events
            .iter()
            .any(|e| e["type"] == EVENT_ENVIRONMENT_CHANGED && e["id"] == "probe.env"),
        "expected environment.changed event in {events:?}"
    );
}

#[test]
fn addin_command_executes_across_wire_calls_and_frames() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    let create = json!({"id": "probe.cmd", "displayName": "Probe cmd"});
    assert_eq!(
        call_wire(&mut rt, METHOD_COMMANDS_CREATE, create)["ok"],
        true
    );
    step_labels(&mut rt);
    rt.workspace_mut().take_addin_events();

    let exec = json!({"id": "probe.cmd"});
    assert_eq!(
        call_wire(&mut rt, METHOD_COMMANDS_EXECUTE, exec)["ok"],
        true
    );
    let events = rt.workspace_mut().take_addin_events();
    assert_eq!(
        events,
        [
            json!({"type": EVENT_COMMAND_STARTED, "command": "probe.cmd"}),
            json!({"type": EVENT_COMMAND_ENDED, "command": "probe.cmd", "failed": false}),
        ]
    );
    step_labels(&mut rt);
    rt.start_command("probe.cmd").unwrap();
}

#[test]
fn task_panel_shows_renders_and_closes_across_wire_calls_and_frames() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    let show = json!({"panel": {"id": "probe.panel", "title": "t", "controls": []}});
    assert_eq!(call_wire(&mut rt, METHOD_TASK_PANEL_SHOW, show)["ok"], true);
    assert!(
        step_labels(&mut rt).iter().any(|label| label == "t"),
        "expected task panel title in frame widgets"
    );

    let close = json!({"id": "probe.panel"});
    assert_eq!(
        call_wire(&mut rt, METHOD_TASK_PANEL_CLOSE, close)["ok"],
        true
    );
    assert!(
        !step_labels(&mut rt).iter().any(|label| label == "t"),
        "closed task panel must disappear on the next frame"
    );
}

#[test]
fn client_graphics_persist_in_list_and_viewport_across_wire_calls_and_frames() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    step_labels(&mut rt);
    assert_eq!(rt.take_client_graphics(), Some(Vec::new()));

    let set = call_wire(&mut rt, METHOD_CLIENT_GRAPHICS_SET, probe_triangle_group());
    assert_eq!(
        (&set["clientId"], &set["primitiveCount"]),
        (&json!("probe.gfx"), &json!(1))
    );
    step_labels(&mut rt);

    let listed = call_wire(&mut rt, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
    let groups = listed["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1, "{listed}");
    assert_eq!(groups[0]["clientId"], "probe.gfx");

    let shown = rt
        .take_client_graphics()
        .expect("viewport receives graphics");
    assert_eq!(shown.len(), 1);
    assert!(matches!(&shown[0].shape, ViewportGraphicShape::Triangles(t) if t.len() == 1));
    step_labels(&mut rt);
    assert_eq!(rt.take_client_graphics(), None);
}

#[test]
fn all_four_addin_sequences_persist_over_wire_requests() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime();
    wire_request(&mut rt, 1, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let env = json!({"environment": {"id": "probe.env", "displayName": "Probe"}});
    wire_request(&mut rt, 2, METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT, env);
    wire_request(
        &mut rt,
        3,
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
        json!({"id": "probe.env"}),
    );
    let cmd = json!({"id": "probe.cmd", "displayName": "Probe cmd"});
    wire_request(&mut rt, 4, METHOD_COMMANDS_CREATE, cmd);
    wire_request(
        &mut rt,
        5,
        METHOD_COMMANDS_EXECUTE,
        json!({"id": "probe.cmd"}),
    );
    let panel = json!({"panel": {"id": "probe.panel", "title": "t", "controls": []}});
    wire_request(&mut rt, 6, METHOD_TASK_PANEL_SHOW, panel);
    step_labels(&mut rt);
    wire_request(
        &mut rt,
        7,
        METHOD_TASK_PANEL_CLOSE,
        json!({"id": "probe.panel"}),
    );
    wire_request(
        &mut rt,
        8,
        METHOD_CLIENT_GRAPHICS_SET,
        probe_triangle_group(),
    );
    let listed = wire_request(&mut rt, 9, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
    assert_eq!(listed["groups"][0]["clientId"], "probe.gfx");
    assert!(rt.take_client_graphics().is_some_and(|g| g.len() == 1));
}
