// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-cli` including real Lua -> `WorkspaceHost` parity (T09 #4272).

use oblikovati_cli::{NativeScriptSources, run_script_with_files, run_with_files};
use oblikovati_script::IsolatedLuaEngine;
use oblikovati_storage::{MemoryDocumentFiles, NativeDocumentFiles};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn cli_document_commands_round_trip_part_assembly_and_drawing_packages() {
    let files = MemoryDocumentFiles::new();
    let mut out = Vec::new();

    for (kind, path) in [
        ("part", "/proj/block.opd"),
        ("assembly", "/proj/asm.opd"),
        ("drawing", "/proj/dwg.opd"),
    ] {
        out.clear();
        run_with_files(
            &args(&["new", kind, path, "--seed"]),
            files.clone(),
            &mut out,
        )
        .unwrap();
        assert!(String::from_utf8(out.clone()).unwrap().contains("created"));

        out.clear();
        run_with_files(&args(&["info", path]), files.clone(), &mut out).unwrap();
        assert!(!out.is_empty());

        out.clear();
        run_with_files(&args(&["info", path, "--json"]), files.clone(), &mut out).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(parsed["schema_version"].as_u64(), Some(3));

        out.clear();
        run_with_files(&args(&["open", path]), files.clone(), &mut out).unwrap();
        assert!(String::from_utf8(out.clone()).unwrap().contains("opened"));
    }

    out.clear();
    run_with_files(
        &args(&["save-as", "/proj/block.opd", "/proj/block_copy.opd"]),
        files.clone(),
        &mut out,
    )
    .unwrap();
    assert!(
        files
            .snapshot(&PathBuf::from("/proj/block_copy.opd"))
            .is_some()
    );

    out.clear();
    run_with_files(&args(&["version"]), files.clone(), &mut out).unwrap();
    assert!(
        String::from_utf8(out.clone())
            .unwrap()
            .contains("oblikovati-cli")
    );

    out.clear();
    run_with_files(&args(&["help"]), files.clone(), &mut out).unwrap();
    assert!(String::from_utf8(out.clone()).unwrap().contains("usage:"));

    // Error paths return clean human diagnostics.
    assert!(run_with_files(&args(&[]), files.clone(), &mut out).is_err());
    assert!(run_with_files(&args(&["import"]), files.clone(), &mut out).is_err());
    assert!(run_with_files(&args(&["bogus"]), files.clone(), &mut out).is_err());
    assert!(
        run_with_files(
            &args(&["new", "invalid", "/x.opd"]),
            files.clone(),
            &mut out
        )
        .is_err()
    );
    assert!(run_with_files(&args(&["version", "extra"]), files, &mut out).is_err());
}

#[test]
fn cli_lua_script_executes_identical_workspace_host_modeling_methods_without_injected_owner_errors()
{
    let dir = tempfile::tempdir().unwrap();
    let script_path = dir.path().join("model.lua");
    let save_path = dir.path().join("built.opd");

    let lua = r#"
local p = oblikovati.documents.new({ kind = "part", name = "LuaBracket" })
local ext = oblikovati.features.add({ kind = "extrude", distance_cm = 2.0 })
local rev = oblikovati.features.add({ kind = "revolve", radius_cm = 0.6, height_cm = 2.0 })
local loft = oblikovati.features.add({ kind = "KIND_LOFT", width_cm = 1.5, depth_cm = 1.5, height_cm = 1.5 })
local fil = oblikovati.features.add({ kind = "fillet", radius_cm = 0.1 })
local got = oblikovati.features.get({ id = loft.id })
assert(got.kind == "Loft", "expected Loft")
oblikovati.features.edit({ id = ext.id, distance_cm = 3.0 })
local bodies = oblikovati.body.list({})
assert(#bodies.bodies >= 3, "expected >= 3 bodies")
local found = oblikovati.ui.search({ query = "Extrude" })
assert(#found.commands >= 1, "expected ui.search Extrude")
oblikovati.commands.execute({ id = "Create.Extrude" })
local repl = oblikovati.commandLine.submit({ line = "E" })
assert(repl.error == nil or repl.error == "", "expected clean commandLine.submit")
print("LUA_PARITY_OK:" .. tostring(#bodies.bodies))
"#;
    std::fs::write(&script_path, lua).unwrap();

    // Run through the real compiled `oblikovati-cli` binary (also exercises worker_stdio!).
    let bin = env!("CARGO_BIN_EXE_oblikovati-cli");
    let output = Command::new(bin)
        .args([
            "script",
            "run",
            script_path.to_str().unwrap(),
            "--save",
            save_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "cli lua script failed: stdout={stdout} stderr={stderr}"
    );
    assert!(stdout.contains("LUA_PARITY_OK:"), "stdout={stdout}");
    assert!(save_path.exists());

    // Also exercise `run_script_with_files` directly in-process for library coverage.
    let engine = IsolatedLuaEngine::new(
        Path::new(bin),
        vec![oblikovati_script::WORKER_ARGUMENT.into()],
    );
    let mut buf = Vec::new();
    run_script_with_files(
        &args(&[
            "run",
            script_path.to_str().unwrap(),
            "--doc",
            save_path.to_str().unwrap(),
        ]),
        NativeDocumentFiles,
        &mut buf,
        &mut NativeScriptSources,
        &engine,
    )
    .unwrap();
    assert!(String::from_utf8(buf).unwrap().contains("LUA_PARITY_OK:"));
}
