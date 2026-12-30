// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for crate-scoped and `--affected` argument parsing.

use super::args::{ScopeTarget, TestMode, parse};

#[test]
fn parses_package_affected_test_and_lint_flags() {
    let test_opts = parse(
        "test",
        &["-p", "oblikovati-sketch", "--unit", "--filter", "arc"],
    )
    .unwrap();
    assert_eq!(
        test_opts.target,
        ScopeTarget::Packages(vec!["oblikovati-sketch".into()])
    );
    assert_eq!(test_opts.test_mode, TestMode::Unit);
    assert_eq!(test_opts.filter.as_deref(), Some("arc"));

    let lint_opts = parse("lint", &["--affected", "--base", "origin/rust", "--fix"]).unwrap();
    assert_eq!(
        lint_opts.target,
        ScopeTarget::Affected {
            base: Some("origin/rust".into())
        }
    );
    assert!(lint_opts.fix);
}

#[test]
fn rejects_conflicting_missing_and_invalid_flags() {
    assert!(parse("check", &[]).is_err());
    assert!(parse("check", &["-p", "a", "--affected"]).is_err());
    assert!(parse("check", &["-p", "a", "--base", "HEAD"]).is_err());
    assert!(parse("check", &["--fix"]).is_err());
    assert!(parse("test", &["-p", "a", "--unit", "--doc"]).is_err());
    assert!(parse("test", &["-p"]).is_err());
    assert!(parse("test", &["-p", "a", "--test", "b", "--unit"]).is_err());
    assert!(parse("lint", &["-p", "a", "--test", "b"]).is_err());
}
