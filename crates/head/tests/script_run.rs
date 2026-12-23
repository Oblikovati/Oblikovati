// SPDX-License-Identifier: GPL-2.0-only
//! `scripts.run` with the real worker process on a desktop without a window.
use oblikovati_head::runtime::DesktopRuntime;
use oblikovati_script::{IsolatedLuaEngine, WORKER_ARGUMENT};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

fn desktop() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let worker = Path::new(env!("CARGO_BIN_EXE_oblikovati"));
    desktop.set_script_engine(IsolatedLuaEngine::new(worker, vec![WORKER_ARGUMENT.into()]));
    desktop
}

fn call(desktop: &mut Desktop, method: &str, args: &Value) -> Result<Value, String> {
    let request = args.to_string();
    let no_window = &mut || Err("no window".to_owned());
    desktop
        .dispatch_wire(method, request.as_bytes(), no_window)
        .map(|reply| serde_json::from_slice(&reply).unwrap())
        .map_err(|cause| cause.to_string())
}

fn run(desktop: &mut Desktop, args: &Value) -> Value {
    call(desktop, "scripts.run", args).unwrap()
}

fn error_of(reply: &Value) -> &str {
    reply["error"].as_str().unwrap_or_default()
}

#[test]
fn a_program_changes_the_live_desktop_and_returns_its_output() {
    let mut desktop = desktop();
    let source = r#"
        oblikovati.call("documents.create", {type = "part", name = "Scripted"})
        for _ = 1, 100000 do end -- the worker counts instructions in large steps
        print("documents", #oblikovati.call("documents.list", {}).documents)
    "#;
    let reply = run(&mut desktop, &json!({"source": source}));
    assert_eq!(error_of(&reply), "", "{reply}");
    assert_eq!(reply["output"], "documents\t1\n");
    assert!(reply["ops"].as_u64().unwrap() > 0, "{reply}");
    let listed = call(&mut desktop, "documents.list", &json!({})).unwrap();
    assert_eq!(listed["documents"].as_array().unwrap().len(), 1, "{listed}");
}

#[test]
fn a_program_that_fails_gives_its_output_and_the_reason() {
    let mut desktop = desktop();
    let reply = run(
        &mut desktop,
        &json!({"source": "print('before') error('boom-value')"}),
    );
    assert_eq!(reply["output"], "before\n");
    assert!(error_of(&reply).contains("boom-value"), "{reply}");
    let endless =
        json!({"source": "while true do oblikovati.call('documents.list', {}) end", "wallMs": 300});
    let reply = run(&mut desktop, &endless);
    assert!(error_of(&reply).contains("300 ms"), "{reply}");
}

#[test]
fn an_empty_program_and_nested_runs_are_refused() {
    let mut desktop = desktop();
    let refused = call(&mut desktop, "scripts.run", &json!({"source": "  "})).unwrap_err();
    assert!(refused.contains("expected a Lua program"), "{refused}");
    let nested = json!({"source": "oblikovati.call('scripts.run', {source = 'print(1)'})"});
    let reply = run(&mut desktop, &nested);
    assert!(
        error_of(&reply).contains("cannot start a program"),
        "{reply}"
    );
    let pick = json!({"source": "oblikovati.call('interaction.beginPick', {pickId = 'a'})"});
    let reply = run(&mut desktop, &pick);
    assert!(
        error_of(&reply).contains("before the user answers"),
        "{reply}"
    );
}

#[test]
fn a_missing_worker_is_an_error_of_the_call() {
    let mut desktop = desktop();
    desktop.set_script_engine(IsolatedLuaEngine::new(
        Path::new("/absent/worker"),
        Vec::new(),
    ));
    let refused = call(&mut desktop, "scripts.run", &json!({"source": "print(1)"})).unwrap_err();
    assert!(refused.contains("/absent/worker"), "{refused}");
}
