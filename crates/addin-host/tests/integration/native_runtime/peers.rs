// SPDX-License-Identifier: GPL-2.0-only
//! `addins.callAutomation` from one add-in to another (#4415).
use super::*;
use serde_json::{Value, json};
use std::time::Instant;

type Runtime = NativeAddInRuntime<NativeWakeCount>;
const FIRST: &str = "rust-fixture";
const SECOND: &str = "second-fixture";

fn completed(runtime: &mut Runtime) -> NativeCompletion {
    runtime.wait(&controls::RuntimeEcho).unwrap()
}

/// Ask `target` and decode its own reply.
fn ask(runtime: &mut Runtime, target: &str, method: &str, args: &Value) -> Value {
    let payload = args.to_string();
    unsafe { runtime.start_automation(target, method, payload.as_bytes()) }.unwrap();
    let NativeCompletion::Automation(reply) = completed(runtime) else {
        panic!("expected an automation reply");
    };
    serde_json::from_slice(&reply).unwrap_or(Value::Null)
}

fn call_of(id: &str, method: &str, args: &Value) -> Value {
    json!({"id": id, "method": method, "args": args})
}

fn start_two_addins() -> (fixture_compiler::FixtureCompiler, Runtime) {
    let compiler = fixture_compiler::FixtureCompiler::new();
    let mut runtime = controls::new_runtime();
    for (name, extra) in [("first", None), ("second", Some("second_id"))] {
        let mut flags = vec!["lifecycle", "automation", "peer", "check_affinity"];
        flags.extend(extra);
        let (major, minor) = (oblikovati_api::API_MAJOR, oblikovati_api::API_MINOR);
        let library = compiler.rust_library(name, &flags, major, minor);
        unsafe { runtime.start_load(&library) }.unwrap();
        let NativeCompletion::Loaded(id) = completed(&mut runtime) else {
            panic!("expected a load");
        };
        unsafe { runtime.start_activate(&id) }.unwrap();
        completed(&mut runtime);
    }
    (compiler, runtime)
}

fn finish(mut runtime: Runtime) {
    unsafe { runtime.start_shutdown() }.unwrap();
    assert_eq!(completed(&mut runtime), NativeCompletion::Shutdown);
    assert_eq!(runtime.last_buffer_counts().outstanding, 0);
}

#[test]
fn an_addin_calls_another_addin_from_inside_its_own_export() {
    if isolation::case(
        "OBK_RUNTIME_CASE",
        "native_runtime::peers::an_addin_calls_another_addin_from_inside_its_own_export",
    ) {
        return;
    }
    let (_files, mut runtime) = start_two_addins();
    let question = call_of(SECOND, "echo", &json!({"mass": 4}));
    let reply = ask(&mut runtime, FIRST, "peer", &question);
    assert_eq!(reply, json!([0, {"result": {"mass": 4}}]));

    let circle = call_of(SECOND, "peer", &call_of(FIRST, "echo", &json!(1)));
    let reply = ask(&mut runtime, FIRST, "peer", &circle).to_string();
    assert!(reply.contains("no circular call"), "{reply}");
    let reply = ask(
        &mut runtime,
        FIRST,
        "peer",
        &call_of("absent", "echo", &json!(1)),
    );
    assert!(reply.to_string().contains("absent"), "{reply}");

    unsafe { runtime.start_deactivate(SECOND) }.unwrap();
    completed(&mut runtime);
    let reply = ask(&mut runtime, FIRST, "peer", &question).to_string();
    assert!(reply.contains("expected an active add-in"), "{reply}");
    finish(runtime);
}

#[test]
fn an_addin_calls_another_addin_from_its_own_thread() {
    if isolation::case(
        "OBK_RUNTIME_CASE",
        "native_runtime::peers::an_addin_calls_another_addin_from_its_own_thread",
    ) {
        return;
    }
    let (_files, mut runtime) = start_two_addins();
    let question = call_of(SECOND, "echo", &json!([7])).to_string();
    unsafe { runtime.start_notify(FIRST, question.as_bytes()) }.unwrap();
    completed(&mut runtime);
    let limit = Instant::now() + Duration::from_secs(20);
    let mut reply = Value::Null;
    while reply.is_null() {
        assert!(Instant::now() < limit, "the second add-in did not answer");
        std::thread::sleep(Duration::from_millis(5));
        reply = ask(&mut runtime, FIRST, "peer_reply", &json!({}));
    }
    assert_eq!(reply, json!([0, {"result": [7]}]));
    finish(runtime);
}
