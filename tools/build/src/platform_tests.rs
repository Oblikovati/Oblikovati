// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[test]
fn legacy_matrix_is_complete_and_rust_artifacts_are_isolated() {
    let names = artifact_names("0.000200.1.0-nightly.26101012").unwrap();
    assert_eq!(names.len(), 17);
    assert_eq!(
        names.iter().filter(|name| name.contains("-cli-")).count(),
        6
    );
    assert!(names.iter().all(|name| name.starts_with("oblikovati")));
    for ext in [".deb", ".rpm", ".AppImage", ".msi", ".dmg", ".pkg"] {
        assert!(
            names.iter().any(|name| name.ends_with(ext)),
            "missing {ext} installer in {names:?}"
        );
    }
    assert!(
        names
            .iter()
            .any(|name| name.ends_with("macos-universal.zip"))
    );
    for entry in PLATFORMS {
        assert_eq!(platform(entry.target).unwrap().suffix, entry.suffix);
        assert!(
            entry.head,
            "platform {:?}: expected desktop head packaging enabled",
            entry.target
        );
    }
    assert!(platform("unknown").is_err());
    for version in ["../../escape", "$(id)", "1.2.3", "1.2.3.4\n", "1.2.3.4-rc"] {
        assert!(artifact_names(version).is_err());
    }
}

#[test]
fn macos_platforms_decline_the_retired_sonoma_runner() {
    for entry in PLATFORMS
        .iter()
        .filter(|entry| entry.target.ends_with("apple-darwin"))
    {
        assert_ne!(
            entry.runner, "macos-14",
            "macOS platform {:?}: expected a supported GitHub runner after 2026-11-02",
            entry
        );
    }
}
#[test]
fn universal_package_declines_the_retired_sonoma_runner() {
    let workflow = include_str!("../../../.github/workflows/build.yml");
    assert!(
        !workflow.contains("runs-on: macos-14"),
        "universal package workflow: expected a supported GitHub runner after 2026-11-02"
    );
}

#[test]
fn rust_ci_runs_for_the_working_branch() {
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(workflow.contains("branches: [rust, rust-work]"));
    assert!(workflow.contains("cargo xtask ci-native"));
    assert!(workflow.contains("cargo xtask wasm-tools --check-only"));
    assert!(workflow.contains("cargo xtask wasm-check"));
    assert!(workflow.contains("cargo xtask gate-shard"));
    assert!(workflow.contains("cargo xtask gate-merge"));
    assert!(workflow.contains("cargo xtask ci-matrix"));
    let entries = ci_matrix();
    assert_eq!(entries.len(), PLATFORMS.len() - 1 + LINUX_NATIVE_SHARDS);
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.target == "x86_64-unknown-linux-gnu")
            .count(),
        LINUX_NATIVE_SHARDS
    );
}

#[test]
fn rust_ci_only_supersedes_runs_for_the_same_branch_or_pull_request() {
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(
        workflow
            .contains("group: rust-ci-${{ inputs.revision != '' && github.run_id || github.ref }}")
    );
    assert!(workflow.contains("cancel-in-progress: ${{ inputs.revision == '' }}"));
    let package = include_str!("../../../.github/workflows/build.yml");
    assert!(package.contains("revision: ${{ inputs.revision }}"));
}

#[test]
fn linux_validation_uses_the_compatible_ubuntu_release() {
    for entry in PLATFORMS
        .iter()
        .filter(|entry| entry.target.contains("linux"))
    {
        assert!(entry.runner.starts_with("ubuntu-24.04"));
    }
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(workflow.contains("runs-on: ubuntu-24.04"));
}

#[test]
fn development_package_accepts_the_working_branch() {
    let workflow = include_str!("../../../.github/workflows/build.yml");
    assert!(workflow.contains("cargo xtask release preflight \"$MODE\" --revision \"$REVISION\""));
    assert!(workflow.contains("cargo xtask release package \"$TARGET\" \"$VERSION\""));
    assert!(workflow.contains("cargo xtask release mac-bundle \"$VERSION\""));
    assert!(!workflow.contains("xvfb-run"));
}

#[test]
fn windows_ci_disables_kache_caps_build_jobs_and_bounds_nextest_timeouts() {
    let setup = include_str!("../../../.github/actions/setup/action.yml");
    assert!(setup.contains("BUILD_CACHE=off"));
    assert!(setup.contains("if: runner.os != 'Windows'"));
    let ci = include_str!("../../../.github/workflows/ci.yml");
    assert!(ci.contains("Reclaim unused Windows runner disk space"));
    assert!(ci.contains("export CARGO_BUILD_JOBS=2"));
    let nextest = include_str!("../../../.config/nextest.toml");
    assert_eq!(
        nextest
            .matches("slow-timeout = { period = \"60s\", terminate-after = 4 }")
            .count(),
        3
    );
}
