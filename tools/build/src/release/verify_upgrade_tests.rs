// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{
    process::tests::FakeRunner,
    tree::{read_text, tests::FixtureTree},
};

const V_FROM: &str = "0.0016900.1.0";
const V_TO: &str = "0.0016900.1.1";

#[test]
fn next_patch_version_increments_stable_and_nightly_versions() {
    assert_eq!(next_patch_version(V_FROM).unwrap(), V_TO);
    assert_eq!(
        next_patch_version("0.0016900.1.4-nightly.26120723").unwrap(),
        "0.0016900.1.5-nightly.26120723"
    );
    assert!(next_patch_version("bad").is_err());
}

#[test]
fn verify_upgrade_linux_validates_manifest_swap_rollback_and_deb_inspection() {
    let tree = FixtureTree::new();
    tree.put("dist/oblikovati_0.0016900.1.0_amd64.deb", "fixture deb");
    let runner = FakeRunner::default();
    run_verify_upgrade_cli(
        tree.root(),
        &runner,
        &[
            "--from",
            V_FROM,
            "--platform",
            "linux",
            "--dist",
            "dist",
            "--work-dir",
            "work",
        ],
    )
    .unwrap();
    let receipt: UpgradeReceipt = serde_json::from_str(
        &read_text(&tree.root().join("work/verify-upgrade-receipt.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(receipt.platform, UpgradePlatform::Linux);
    assert_eq!(receipt.from_version, V_FROM);
    assert_eq!(receipt.to_version, V_TO);
    assert!(receipt.manifest_signature_verified);
    assert!(receipt.anti_downgrade_verified);
    assert!(receipt.atomic_upgrade_verified);
    assert!(receipt.tamper_rejection_verified);
    assert!(receipt.fault_rollback_verified);
    assert!(receipt.design_and_addin_preserved);
    assert!(receipt.thumbnail_preview_verified);
    assert!(receipt.clean_uninstall_verified);
    let calls = runner.calls.borrow();
    assert!(calls.iter().any(|c| c[0] == "dpkg-deb" && c[1] == "--info"));
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "dpkg-deb" && c[1] == "--contents")
    );
}

#[test]
fn verify_upgrade_windows_and_macos_exercise_platform_lifecycle_commands() {
    let tree = FixtureTree::new();
    let win_runner = FakeRunner::default();
    run_verify_upgrade_cli(
        tree.root(),
        &win_runner,
        &[
            "--from",
            V_FROM,
            "--to",
            V_TO,
            "--platform",
            "windows",
            "--work-dir",
            "win-work",
        ],
    )
    .unwrap();
    let wcalls = win_runner.calls.borrow();
    assert_eq!(wcalls.len(), 3);
    assert!(wcalls[0].contains(&"MSIINSTALLPERUSER=1".into()));
    assert!(wcalls[2].contains(&"/x".into()));

    let mac_runner = FakeRunner::default();
    run_verify_upgrade_cli(
        tree.root(),
        &mac_runner,
        &[
            "--from",
            V_FROM,
            "--platform",
            "macos",
            "--work-dir",
            "mac-work",
        ],
    )
    .unwrap();
    let mcalls = mac_runner.calls.borrow();
    assert!(mcalls.iter().any(|c| c[0] == "codesign"));
    assert!(mcalls.iter().any(|c| c[0] == "spctl"));

    assert!(run_verify_upgrade_cli(tree.root(), &mac_runner, &[]).is_err());
    assert!(run_verify_upgrade_cli(tree.root(), &mac_runner, &["--bogus"]).is_err());
    assert!(UpgradePlatform::parse("plan9").is_err());
}
