// SPDX-License-Identifier: GPL-2.0-only
//! Start the real executable with its own settings folder (#4308).
//!
//! Without one, each test run replaced the recent documents of the developer who ran it.

use std::{path::Path, process::Command};

/// The desktop executable; `profile` holds its settings and must live as long as the process.
///
/// Example: `desktop_command(directory.path()).args(["--frames", "1"])`.
pub(crate) fn desktop_command(profile: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oblikovati"));
    command.env("OBK_CONFIG_DIR", profile);
    command
}

#[cfg(target_os = "linux")]
#[test]
fn an_opened_document_goes_to_the_recent_list_of_the_given_profile() {
    let directory = tempfile::tempdir().unwrap();
    let part = directory.path().join("recent part.opd");
    std::fs::write(&part, b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let profile = directory.path().join("profile");
    let mut command = desktop_command(&profile);
    let done = command.args(["--frames", "1"]).arg(&part).output().unwrap();
    let errors = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{errors}");
    let options = std::fs::read_to_string(profile.join("options.yaml")).unwrap();
    assert!(options.contains("recent part.opd"), "{options}");
}
