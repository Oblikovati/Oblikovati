// SPDX-License-Identifier: GPL-2.0-only
//! What an add-in shows from its own threads goes away with the add-in (#4389, #4411).
use super::*;
use serde_json::{Value, json};
use std::time::Instant;

type Runtime = NativeAddInRuntime<NativeWakeCount>;
const FIRST: &str = "rust-fixture";
const SECOND: &str = "second-fixture";

fn start_two_addins(owner: &mut DocumentRuntimeOwner) -> Runtime {
    let compiler = fixture_compiler::FixtureCompiler::new();
    let mut runtime = controls::new_runtime();
    for (name, extra) in [("own-first", None), ("own-second", Some("second_id"))] {
        let mut flags = vec!["lifecycle", "automation", "own_thread"];
        flags.extend(extra);
        let (major, minor) = (oblikovati_api::API_MAJOR, oblikovati_api::API_MINOR);
        let library = compiler.rust_library(name, &flags, major, minor);
        unsafe { runtime.start_load(&library) }.unwrap();
        let NativeCompletion::Loaded(id) = owner.wait(&mut runtime).unwrap() else {
            panic!("expected a load");
        };
        unsafe { runtime.start_activate(&id) }.unwrap();
        owner.wait(&mut runtime).unwrap();
    }
    runtime
}

/// Let `addin` call the desktop from a thread that the host did not start.
fn call_from_own_thread(
    runtime: &mut Runtime,
    owner: &mut DocumentRuntimeOwner,
    addin: &str,
    (method, request): (&str, &Value),
) {
    let line = format!("{method} {request}");
    unsafe { runtime.start_notify(addin, line.as_bytes()) }.unwrap();
    owner.wait(runtime).unwrap();
    let limit = Instant::now() + Duration::from_secs(20);
    loop {
        unsafe { runtime.start_automation(addin, "take_reply", b"") }.unwrap();
        let NativeCompletion::Automation(reply) = owner.wait(runtime).unwrap() else {
            panic!("expected an automation reply");
        };
        if !reply.is_empty() {
            assert!(reply.starts_with(b"[0,"), "{method}: {reply:?}");
            return;
        }
        assert!(Instant::now() < limit, "{method}: no reply of {addin}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn ask(owner: &mut DocumentRuntimeOwner, method: &str, request: &Value) -> Value {
    let host = WorkspaceHost::new(&mut owner.workspace, &mut owner.guids, "alpha");
    let reply = host.call(method, request.to_string().as_bytes()).unwrap();
    serde_json::from_slice(&reply).unwrap()
}

fn new_part(owner: &mut DocumentRuntimeOwner, name: &str) -> Value {
    let part = json!({"type": "part", "name": name});
    ask(owner, "documents.create", &part);
    json!(owner.workspace.active_document_id().unwrap().raw())
}

/// The names under `key` in each row of `rows`.
fn names(owner: &mut DocumentRuntimeOwner, method: &str, [rows, key]: [&str; 2]) -> Vec<Value> {
    let listed = ask(owner, method, &json!({}));
    let rows = listed[rows].as_array().cloned().unwrap_or_default();
    rows.iter().map(|row| row[key].clone()).collect()
}

fn groups(owner: &mut DocumentRuntimeOwner) -> Vec<Value> {
    names(owner, "clientGraphics.list", ["groups", "clientId"])
}

fn show_from_own_threads(runtime: &mut Runtime, owner: &mut DocumentRuntimeOwner) -> Value {
    let group = |name: &str| json!({"clientId": name, "nodes": []});
    let set = "clientGraphics.set";
    let behind = new_part(owner, "Behind");
    call_from_own_thread(runtime, owner, FIRST, (set, &group("fea")));
    new_part(owner, "Front");
    call_from_own_thread(runtime, owner, FIRST, (set, &group("fea")));
    call_from_own_thread(runtime, owner, SECOND, (set, &group("cam")));
    let window = json!({"window": {"id": "results", "title": "Results", "visible": true}});
    call_from_own_thread(runtime, owner, FIRST, ("dockableWindows.set", &window));
    behind
}

#[test]
fn a_stopped_addin_leaves_nothing_that_its_own_threads_showed() {
    if isolation::case(
        "OBK_RUNTIME_CASE",
        "native_runtime::own_threads::a_stopped_addin_leaves_nothing_that_its_own_threads_showed",
    ) {
        return;
    }
    let mut owner = DocumentRuntimeOwner::new();
    let mut runtime = start_two_addins(&mut owner);
    let behind = show_from_own_threads(&mut runtime, &mut owner);
    assert_eq!(groups(&mut owner), ["cam", "fea"]);
    let windows = ["windows", "id"];
    assert_eq!(
        names(&mut owner, "dockableWindows.list", windows),
        ["results"]
    );

    unsafe { runtime.start_deactivate(FIRST) }.unwrap();
    owner.wait(&mut runtime).unwrap();
    let left = runtime.take_left_graphics();
    owner.workspace.forget_client_graphics(&left);
    assert_eq!(groups(&mut owner), ["cam"], "the other add-in still runs");
    assert!(names(&mut owner, "dockableWindows.list", windows).is_empty());
    ask(&mut owner, "documents.activate", &json!({"id": behind}));
    assert!(
        groups(&mut owner).is_empty(),
        "the document behind is clean"
    );
    assert!(runtime.take_left_graphics().is_empty());

    unsafe { runtime.start_shutdown() }.unwrap();
    let end = owner.wait(&mut runtime).unwrap();
    assert_eq!(end, NativeCompletion::Shutdown);
}
