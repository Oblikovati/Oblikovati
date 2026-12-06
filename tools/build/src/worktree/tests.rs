// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `cargo xtask worktree`.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn parses_porcelain_worktrees_and_validates_branch_slugs() {
    let raw = "worktree /repo\nHEAD 1234567890abcdef\nbranch refs/heads/rust-work\n\n\
               worktree /repo/.slim/worktrees/feat-x\nHEAD fedcba0987654321\nbranch refs/heads/feat/x\n";
    let entries = parse_porcelain(raw);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].branch.as_deref(), Some("rust-work"));
    assert_eq!(entries[1].branch.as_deref(), Some("feat/x"));
    assert_eq!(branch_slug("arch/m50-t13").unwrap(), "arch-m50-t13");
    assert!(branch_slug("../escape").is_err());
    assert!(branch_slug("-flag").is_err());
}

#[test]
fn creates_lists_and_cleans_only_clean_merged_worktrees() {
    let tree = FixtureTree::new();
    let wt_dir = tree.root().join(".slim/worktrees/done");
    std::fs::create_dir_all(wt_dir.join("target")).unwrap();
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok(format!("{}\n", tree.root().join(".git").display())),
        Err("not found".into()),
        Ok(String::new()),
    ]);
    run(
        tree.root(),
        &runner,
        &["new", "arch/m50-t13", "--base", "origin/rust-work"],
    )
    .unwrap();
    let calls = runner.calls.borrow();
    assert!(calls[2].contains(&"-b".into()) && calls[2].contains(&"origin/rust-work".into()));
    assert_eq!(
        std::fs::read_to_string(tree.root().join(".slim/.gitignore")).unwrap(),
        "*\n"
    );
    drop(calls);

    let porcelain = format!(
        "worktree {}\nHEAD 11111111\nbranch refs/heads/rust-work\n\nworktree {}\nHEAD 22222222\nbranch refs/heads/done\n",
        tree.root().display(),
        wt_dir.display()
    );
    let clean_runner = FakeRunner::default();
    clean_runner.replies.borrow_mut().extend([
        Ok(porcelain.clone()),
        Ok("origin/rust-work\n".into()),
        Ok(String::new()),
        Ok(String::new()),
        Ok(String::new()),
        Ok(String::new()),
        Ok(String::new()),
    ]);
    run(tree.root(), &clean_runner, &["clean"]).unwrap();
    assert!(!wt_dir.join("target").exists());
    assert!(run(tree.root(), &clean_runner, &["unknown"]).is_err());

    let list_runner = FakeRunner::default();
    list_runner.replies.borrow_mut().push_back(Ok(porcelain));
    run(tree.root(), &list_runner, &["list"]).unwrap();
}
