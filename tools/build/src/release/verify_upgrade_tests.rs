// SPDX-License-Identifier: GPL-2.0-only

use super::{super::verify_upgrade_flow::PNG_MAGIC, *};
use crate::{
    process::BuildResult,
    tree::{read_text, tests::FixtureTree},
};
use std::cell::RefCell;

const V_FROM: &str = "0.0016900.1.0";
const V_TO: &str = "0.0016900.1.1";

/// Named fake runner simulating real CLI, thumbnailer, updater, and OS package tools.
struct VerifyUpgradeFakeRunner {
    calls: RefCell<Vec<Vec<String>>>,
    with_containers: bool,
}

impl VerifyUpgradeFakeRunner {
    fn new(with_containers: bool) -> Self {
        Self {
            calls: RefCell::new(Vec::new()),
            with_containers,
        }
    }
}

impl Runner for VerifyUpgradeFakeRunner {
    fn output(&self, _root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let mut entry = vec![program.to_owned()];
        entry.extend(arguments.iter().map(|s| (*s).to_owned()));
        self.calls.borrow_mut().push(entry);

        if program.contains("oblikovati-thumbnailer") {
            let out_path = Path::new(arguments.last().copied().unwrap_or_default());
            let mut png = Vec::from(PNG_MAGIC);
            png.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0]);
            fs::write(out_path, png).map_err(|e| e.to_string())?;
            return Ok(String::new());
        }
        if program.contains("oblikovati-cli")
            && arguments.first() == Some(&"update")
            && arguments.get(1) == Some(&"download")
            && arguments.iter().any(|a| a.contains("staged-tampered"))
        {
            return Err("SHA-256 mismatch on tampered artifact".into());
        }
        if program == "dpkg-deb" && arguments.first() == Some(&"--contents") {
            return Ok(
                "./usr/bin/oblikovati-nightly\n./usr/bin/oblikovati-nightly-thumbnailer\n".into(),
            );
        }
        if matches!(program, "docker" | "podman") && arguments == ["--version"] {
            return if self.with_containers && program == "docker" {
                Ok("Docker version 27.0".into())
            } else {
                Err("container runtime unavailable".into())
            };
        }
        Ok(String::new())
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        _environment: &[(&str, &str)],
    ) -> BuildResult<String> {
        self.output(root, program, arguments)
    }
}

fn seed_prebuilt_tools(tree: &FixtureTree, suffix: &str) {
    tree.put(&format!("bin/oblikovati-cli{suffix}"), "real-cli-binary");
    tree.put(
        &format!("bin/oblikovati-thumbnailer{suffix}"),
        "real-thumbnailer-binary",
    );
}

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
fn verify_upgrade_linux_executes_real_cli_thumbnailer_updater_and_container_checks() {
    let tree = FixtureTree::new();
    seed_prebuilt_tools(&tree, "");
    tree.put(
        "dist/package-linux-amd64/oblikovati-nightly_0.0016900.1.0_amd64.deb",
        "fixture deb amd64",
    );
    tree.put(
        "dist/package-linux-arm64/oblikovati-nightly_0.0016900.1.0_arm64.deb",
        "fixture deb arm64",
    );
    tree.put(
        "dist/package-linux-amd64/oblikovati-nightly-0.0016900.1.0-1.x86_64.rpm",
        "fixture rpm x86_64",
    );
    tree.put(
        "dist/package-linux-arm64/oblikovati-nightly-0.0016900.1.0-1.aarch64.rpm",
        "fixture rpm aarch64",
    );
    let runner = VerifyUpgradeFakeRunner::new(true);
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
            "--bin-dir",
            "bin",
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
    assert!(receipt.container_package_checks);

    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c[0].contains("oblikovati-thumbnailer") && c[1] == "--size")
    );
    assert!(
        calls
            .iter()
            .any(|c| c[0].contains("oblikovati-cli") && c[1] == "update" && c[2] == "apply")
    );
    assert!(
        calls
            .iter()
            .any(|c| c[0].contains("oblikovati-cli") && c[1] == "update" && c[2] == "rollback")
    );
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "dpkg-deb" && c[1] == "--contents")
    );
    assert!(calls.iter().any(|c| c[0] == "docker" && c[1] == "run"));
}

#[test]
fn verify_upgrade_windows_and_macos_exercise_platform_lifecycle_commands() {
    let tree = FixtureTree::new();
    seed_prebuilt_tools(&tree, ".exe");
    seed_prebuilt_tools(&tree, "");
    tree.put(
        "win-dist/oblikovati-0.0016900.1.0-windows-amd64.msi",
        "msi-x64",
    );
    tree.put(
        "win-dist/oblikovati-0.0016900.1.0-windows-arm64.msi",
        "msi-arm64",
    );
    tree.put("win-dist/oblikovati_thumbnailer.dll", "dll");
    let win_runner = VerifyUpgradeFakeRunner::new(false);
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
            "--dist",
            "win-dist",
            "--bin-dir",
            "bin",
            "--work-dir",
            "win-work",
        ],
    )
    .unwrap();
    let wcalls = win_runner.calls.borrow();
    let expected_msi_arch = if std::env::consts::ARCH == "aarch64" {
        "windows-arm64.msi"
    } else {
        "windows-amd64.msi"
    };
    assert!(wcalls.iter().any(|c| {
        c[0] == "msiexec"
            && c.contains(&"MSIINSTALLPERUSER=1".into())
            && c.iter().any(|a| a.ends_with(expected_msi_arch))
    }));
    assert!(wcalls.iter().any(|c| {
        c[0].contains("oblikovati-cli")
            && c.contains(&"windows_portable".into())
            && c.contains(&"--allow-unsigned".into())
    }));
    assert!(
        wcalls
            .iter()
            .any(|c| c[0] == "msiexec" && c.contains(&"/x".into()))
    );

    tree.put(
        "mac-dist/oblikovati-0.0016900.1.0-macos-universal.dmg",
        "dmg",
    );
    tree.put(
        "mac-dist/oblikovati-0.0016900.1.0-macos-universal.pkg",
        "pkg",
    );
    let mac_runner = VerifyUpgradeFakeRunner::new(false);
    run_verify_upgrade_cli(
        tree.root(),
        &mac_runner,
        &[
            "--from",
            V_FROM,
            "--platform",
            "macos",
            "--dist",
            "mac-dist",
            "--bin-dir",
            "bin",
            "--signed",
            "--work-dir",
            "mac-work",
        ],
    )
    .unwrap();
    let mcalls = mac_runner.calls.borrow();
    assert!(mcalls.iter().any(|c| c[0] == "hdiutil" && c[1] == "verify"));
    assert!(
        mcalls
            .iter()
            .any(|c| c[0] == "pkgutil" && c[1] == "--expand")
    );
    assert!(mcalls.iter().any(|c| c[0] == "codesign"));
    assert!(mcalls.iter().any(|c| c[0] == "spctl"));

    assert!(run_verify_upgrade_cli(tree.root(), &mac_runner, &[]).is_err());
    assert!(run_verify_upgrade_cli(tree.root(), &mac_runner, &["--bogus"]).is_err());
    assert!(UpgradePlatform::parse("plan9").is_err());
}
