// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `oblikovati-build archguard` CLI contract and live workspace check.

use std::{path::Path, process::Command};

#[test]
fn archguard_binary_passes_on_live_repository() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_oblikovati-build"))
        .arg("archguard")
        .current_dir(&repo_root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "archguard failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn archguard_binary_fails_closed_on_unknown_crate_workspace() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("architecture")).unwrap();
    std::fs::write(
        dir.path().join("architecture/allowed-not-applicable.toml"),
        "entries = []\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "// SPDX-License-Identifier: GPL-2.0-only\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"oblikovati-rogue\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"GPL-2.0-only\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"oblikovati-rogue\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_oblikovati-build"))
        .arg("archguard")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("missing from archguard fail-closed allowlist"),
        "{stderr}"
    );
}
