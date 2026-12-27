// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn command_interface_rejects_ambiguous_input_and_prints_versions() {
    let tree = FixtureTree::new();
    let runner = FakeRunner::default();
    assert!(dispatch(&[], tree.root(), &runner).is_err());
    assert!(dispatch(&["preflight", "skip"], tree.root(), &runner).is_err());
    dispatch(&["matrix"], tree.root(), &runner).unwrap();
    tree.put("release.toml", include_str!("../../../release.toml"));
    dispatch(&["version", "stable"], tree.root(), &runner).unwrap();
    assert!(dispatch(&["version", "invalid"], tree.root(), &runner).is_err());
    assert!(dispatch(&["preflight", "publish"], tree.root(), &runner).is_err());
}

#[test]
fn ci_native_source_delegates_linux_bdd_harness_to_ubuntu_ci_jobs() {
    let source = include_str!("lib.rs");
    let (_, body) = source
        .split_once("fn run_native_sequence")
        .expect("run_native_sequence definition");
    assert!(
        !body.contains("gate_behavior_ledger"),
        "ci-native runs on Windows and macOS where Linux-only O_NOATIME/O_NOFOLLOW tools/bdd tests fail"
    );
}

#[test]
fn ci_native_runs_full_test_sequence_for_all_six_targets() {
    let tree = FixtureTree::new();
    let runner = FakeRunner::default();
    assert!(dispatch(&["ci-native", "unknown-target"], tree.root(), &runner).is_err());

    let source = include_str!("lib.rs");
    let (_, ci_native_section) = source
        .split_once("fn ci_native")
        .expect("ci_native definition");
    let (ci_native_body, _) = ci_native_section
        .split_once("fn native")
        .expect("native definition");
    assert!(
        ci_native_body.contains("run_native_sequence(root, runner, true)"),
        "ci_native must run full sharded test sequence for all 6 supported targets"
    );
    for target in [
        "aarch64-pc-windows-msvc",
        "x86_64-apple-darwin",
        "aarch64-unknown-linux-gnu",
    ] {
        assert!(
            !ci_native_body.contains(target),
            "ci_native must not skip tests for {target}"
        );
    }
}
