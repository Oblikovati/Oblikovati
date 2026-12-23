// SPDX-License-Identifier: GPL-2.0-only
use crate::{app_command::desktop_command, compiler};
use std::path::Path;
#[test]
fn executable_starts_real_go_and_rust_addins_and_skips_a_broken_library() {
    start_addins(&[]);
}

/// The automation window runs on `WorkspaceHost`, so the add-ins must use that host (#4378).
#[test]
fn automation_window_starts_the_same_addins_on_the_workspace_host() {
    let errors = start_addins(&["--automation-listen", "127.0.0.1:0"]);
    assert!(errors.contains("0-broken.so"), "{errors}");
}

fn start_addins(flags: &[&str]) -> String {
    let directory = tempfile::tempdir().unwrap();
    let selected = directory.path().join("selected addins");
    std::fs::create_dir(&selected).unwrap();
    let compiler = compiler::WorkflowCompiler::new();
    prepare_startup_libraries(&compiler, directory.path(), &selected);
    let output = desktop_command(&directory.path().join("profile"))
        .args(["--frames", "3"])
        .args(flags)
        .env("OBK_ADDINS_DIR", &selected)
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{errors}");
    assert!(
        directory.path().join("rust-startup.opd").is_file(),
        "{errors}"
    );
    assert!(
        directory.path().join("go-startup.opd").is_file(),
        "{errors}"
    );
    errors
}
fn prepare_startup_libraries(
    compiler: &compiler::WorkflowCompiler,
    directory: &Path,
    selected: &Path,
) {
    let rust = compiler.rust_workflow(&directory.join("rust-startup.opd"), true);
    let go = compiler.go_workflow(&directory.join("go-startup.opd"), true);
    std::fs::copy(rust, selected.join("a-rust.so")).unwrap();
    std::fs::copy(go, selected.join("b-go.so")).unwrap();
    std::fs::write(selected.join("0-broken.so"), b"not a shared library").unwrap();
}
