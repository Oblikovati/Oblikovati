// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `cargo xtask git-check`.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn validates_commit_messages_matching_commit_message_py() {
    assert_eq!(
        validate_commit_message("feat: add tool\n\nExplain why.\n\nRefs #4284\n"),
        None
    );
    assert!(validate_commit_message("").is_some());
    assert!(validate_commit_message("subject only").is_some());
    assert!(validate_commit_message("subject\nno blank line\nRefs #1").is_some());
    assert!(validate_commit_message("subject\n\nExplain why without ref.").is_some());
    assert!(validate_commit_message("subject\n\nRefs #4284\n").is_some());
    assert!(validate_commit_message("subject\n\nRefs #0\nBody text.").is_some());
}

#[test]
fn validates_keep_a_changelog_unreleased_headings() {
    validate_changelog_text(
        "# Changelog\n\n## [Unreleased]\n\n### Added\n\n### Fixed\n\n## [0.1.0]\n### Misc\n",
    )
    .unwrap();
    assert!(validate_changelog_text("# Changelog\n\n## [0.1.0]\n").is_err());
    assert!(
        validate_changelog_text("## [Unreleased]\n### Notes\n")
            .unwrap_err()
            .contains("Notes")
    );
    assert!(
        validate_changelog_text("## [Unreleased]\n### Added\n### Added\n")
            .unwrap_err()
            .contains("duplicate")
    );
}

#[test]
fn runs_git_check_end_to_end_with_fake_runner() {
    let tree = FixtureTree::new();
    tree.put(
        "CHANGELOG.md",
        "# Changelog\n\n## [Unreleased]\n\n### Added\n- Done (#4284).\n",
    );
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("abc123\n".into()),
        Ok("sha1\n".into()),
        Ok("build: add git check\n\nExplain why.\n\nRefs #4284\n".into()),
        Ok(String::new()),
    ]);
    run(tree.root(), &runner, &["--base", "origin/rust-work"]).unwrap();
    assert!(run(tree.root(), &runner, &["--bad"]).is_err());
}
