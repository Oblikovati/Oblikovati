// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `cargo xtask affected` CLI flag parsing and Git diff collection.

use super::*;
use crate::process::tests::FakeRunner;

#[test]
fn parses_cli_flags_and_collects_git_diff_and_untracked_files() {
    assert_eq!(
        parse_affected_args(&["--base", "origin/rust", "--json"]).unwrap(),
        (Some("origin/rust".into()), true)
    );
    assert!(parse_affected_args(&["--base"]).is_err());
    assert!(parse_affected_args(&["--unknown"]).is_err());

    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("origin/rust-work\n".into()),
        Ok("deadbeef\n".into()),
        Ok("crates/sketch/src/lib.rs\n".into()),
        Ok("README.md\n".into()),
        Ok("crates/sketch/src/new_file.rs\n".into()),
    ]);
    let (base, files) = collect_changed_files(Path::new("."), &runner, None).unwrap();
    assert_eq!(base, "origin/rust-work");
    assert_eq!(
        files,
        [
            "README.md",
            "crates/sketch/src/lib.rs",
            "crates/sketch/src/new_file.rs"
        ]
    );
}
