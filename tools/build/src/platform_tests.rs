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
fn only_a_pull_request_leaves_out_windows_on_arm() {
    let all = ci_matrix().len();
    let has_arm = |entries: &[CiMatrixEntry]| entries.iter().any(|it| it.suffix == "windows-arm64");
    for event in ["push", "schedule", "workflow_dispatch", ""] {
        let entries = ci_matrix_for_event(ReleasePlatform::All, event);
        assert!(has_arm(&entries) && entries.len() == all, "event {event:?}");
    }
    let entries = ci_matrix_for_event(ReleasePlatform::All, "pull_request");
    assert!(!has_arm(&entries));
    assert_eq!(entries.len(), all - CI_NATIVE_SHARDS);
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(workflow.contains("--event \"$EVENT\""));
}

#[test]
fn rust_ci_runs_for_the_working_branch() {
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(workflow.contains("branches: [rust, rust-work]"));
    assert!(workflow.contains("cargo xtask ci-native"));
    assert!(workflow.contains("cargo xtask wasm-tools --check-only"));
    assert!(workflow.contains("cargo xtask wasm-check"));
    assert!(workflow.contains("cargo xtask gate-shard"));
    assert!(workflow.contains("cargo xtask gate-bdd-shard"));
    assert!(workflow.contains("needs: [gate-shard, gate-bdd-shard]"));
    assert!(workflow.contains("cargo xtask gate-merge"));
    assert!(workflow.contains("cargo xtask ci-matrix"));
    assert!(!workflow.contains("matrix.target != 'aarch64-pc-windows-msvc'"));
    let entries = ci_matrix();
    assert_eq!(entries.len(), PLATFORMS.len() * CI_NATIVE_SHARDS);
    for platform in PLATFORMS {
        let shards: Vec<&str> = entries
            .iter()
            .filter(|entry| entry.target == platform.target)
            .map(|entry| entry.shard.as_str())
            .collect();
        assert_eq!(
            shards,
            ["hash:1/4", "hash:2/4", "hash:3/4", "hash:4/4"],
            "expected all 4 nextest shards for {}",
            platform.target
        );
    }
}

#[test]
fn rust_ci_only_supersedes_runs_for_the_same_branch_or_pull_request() {
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    assert!(workflow.contains(
        "group: rust-ci-${{ inputs.revision != '' && format('{0}-{1}', github.run_id, inputs.platform || 'all') || github.ref }}"
    ));
    assert!(workflow.contains("cancel-in-progress: ${{ inputs.revision == '' }}"));
    let package = include_str!("../../../.github/workflows/build.yml");
    assert!(package.contains("revision: ${{ inputs.revision }}"));
    assert!(package.contains("platform: ${{ inputs.platform || 'all' }}"));
}

#[test]
fn per_platform_matrices_and_independent_release_workflows_partition_cleanly() {
    let ver = "0.000200.1.0-nightly.26101012";
    let all = artifact_names_for(ver, ReleasePlatform::All).unwrap();
    let linux = artifact_names_for(ver, ReleasePlatform::Linux).unwrap();
    let windows = artifact_names_for(ver, ReleasePlatform::Windows).unwrap();
    let macos = artifact_names_for(ver, ReleasePlatform::Macos).unwrap();
    assert_eq!(linux.len(), 7);
    assert_eq!(windows.len(), 5);
    assert_eq!(macos.len(), 5);
    let mut combined = [linux, windows, macos].concat();
    combined.sort();
    assert_eq!(combined, all);

    assert_eq!(platforms_for(ReleasePlatform::Linux).len(), 2);
    assert_eq!(platforms_for(ReleasePlatform::Windows).len(), 2);
    assert_eq!(platforms_for(ReleasePlatform::Macos).len(), 2);
    assert_eq!(
        ci_matrix_for(ReleasePlatform::Linux).len(),
        2 * CI_NATIVE_SHARDS
    );
    assert_eq!(
        ci_matrix_for(ReleasePlatform::Windows).len(),
        2 * CI_NATIVE_SHARDS
    );
    assert_eq!(
        ci_matrix_for(ReleasePlatform::Macos).len(),
        2 * CI_NATIVE_SHARDS
    );
    assert_eq!(verify_upgrade_matrix_for(ReleasePlatform::Linux).len(), 1);
    assert_eq!(verify_upgrade_matrix_for(ReleasePlatform::Windows).len(), 1);
    assert_eq!(verify_upgrade_matrix_for(ReleasePlatform::Macos).len(), 1);
    assert_eq!(verify_upgrade_matrix_for(ReleasePlatform::All).len(), 3);
    assert!(ReleasePlatform::parse("solaris").is_err());

    let n_lin = include_str!("../../../.github/workflows/nightly-linux.yml");
    let n_win = include_str!("../../../.github/workflows/nightly-windows.yml");
    let n_mac = include_str!("../../../.github/workflows/nightly-macos.yml");
    let r_lin = include_str!("../../../.github/workflows/release-linux.yml");
    let r_win = include_str!("../../../.github/workflows/release-windows.yml");
    let r_mac = include_str!("../../../.github/workflows/release-macos.yml");
    assert!(n_lin.contains("platform: linux") && r_lin.contains("platform: linux"));
    assert!(n_win.contains("platform: windows") && r_win.contains("platform: windows"));
    assert!(n_mac.contains("platform: macos") && r_mac.contains("platform: macos"));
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

#[test]
fn non_linux_ci_runs_behavior_ledger_on_ubuntu_and_publish_stages_per_platform_feeds() {
    let ci = include_str!("../../../.github/workflows/ci.yml");
    assert!(ci.contains("behavior-ledger:"));
    assert!(ci.contains(
        "inputs.platform != '' && inputs.platform != 'all' && inputs.platform != 'linux'"
    ));
    assert!(ci.contains("cargo xtask bdd check"));

    let publish = include_str!("../../../.github/workflows/publish.yml");
    assert!(publish.contains("cp \"dist/update-manifest-$PLATFORM.json\""));
    assert!(publish.contains("cp \"dist/update-manifest-$PLATFORM.json.sig\""));
    assert!(publish.contains("cp \"dist/release-manifest-$PLATFORM.json\""));
}
