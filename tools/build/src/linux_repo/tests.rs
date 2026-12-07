// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for GPG-signed APT, DNF/YUM, and Arch Linux AUR generators (`#4317`).

use super::*;
use crate::{
    process::tests::FakeRunner,
    tree::{read_text, tests::FixtureTree},
};

#[test]
fn generates_multi_arch_apt_repo_deb822_sources_and_keyring() {
    let tree = FixtureTree::new();
    tree.put("in/oblikovati_0.0016900.1.0_amd64.deb", "deb-amd64-v1");
    tree.put("in/oblikovati_0.0016900.2.0_amd64.deb", "deb-amd64-v2");
    tree.put("in/oblikovati_0.0016900.2.0_arm64.deb", "deb-arm64-v2");
    tree.put("pub.gpg", "gpg-public-key-bytes");

    let runner = FakeRunner::default();
    let amd64_ctrl = "Package: oblikovati\nVersion: 0.0016900.1.0\nArchitecture: amd64\n";
    let amd64_v2 = "Package: oblikovati\nVersion: 0.0016900.2.0\nArchitecture: amd64\n";
    let arm64_v2 = "Package: oblikovati\nVersion: 0.0016900.2.0\nArchitecture: arm64\n";
    // 3 debs checked for amd64 + 3 debs checked for arm64 + 2 gpg calls + 1 dpkg-deb keyring
    runner.replies.borrow_mut().extend([
        Ok(amd64_ctrl.into()),
        Ok(amd64_v2.into()),
        Ok(arm64_v2.into()),
        Ok(amd64_ctrl.into()),
        Ok(amd64_v2.into()),
        Ok(arm64_v2.into()),
        Ok(String::new()),
        Ok(String::new()),
        Ok(String::new()),
    ]);

    run_apt_cli(
        tree.root(),
        &runner,
        &[
            "stable",
            "--input",
            "in",
            "--out",
            "apt-out",
            "--base-url",
            "https://packages.oblikovati.org",
            "--gpg-key",
            "OBKKEYID",
            "--keyring-pub",
            "pub.gpg",
            "--version",
            "1.0.0",
        ],
    )
    .unwrap();

    let packages = read_text(
        &tree
            .root()
            .join("apt-out/dists/stable/main/binary-amd64/Packages"),
    )
    .unwrap();
    assert!(packages.contains("0.0016900.1.0"));
    assert!(packages.contains("0.0016900.2.0"));
    assert!(
        tree.root()
            .join("apt-out/dists/stable/main/binary-arm64/Packages.gz")
            .is_file()
    );
    let release = read_text(&tree.root().join("apt-out/dists/stable/Release")).unwrap();
    assert!(release.contains("main/binary-amd64/Packages.gz"));
    let sources = read_text(&tree.root().join("apt-out/oblikovati.sources")).unwrap();
    assert!(sources.contains("Signed-By: /usr/share/keyrings/oblikovati-archive-keyring.gpg"));
    assert!(
        runner
            .calls
            .borrow()
            .iter()
            .any(|c| c.iter().any(|a| a == "--clearsign"))
    );
    assert!(
        runner
            .calls
            .borrow()
            .iter()
            .any(|c| c.iter().any(|a| a == "--detach-sign"))
    );
}

#[test]
fn generates_gpg_signed_dnf_repo_and_aur_pkgbuild_srcinfo_parity() {
    let tree = FixtureTree::new();
    tree.put("in/oblikovati-0.0016900.2.0-1.x86_64.rpm", "rpm-x64");
    tree.put("in/oblikovati-0.0016900.2.0-1.aarch64.rpm", "rpm-arm64");

    let runner = FakeRunner::default();
    run_rpm_cli(
        tree.root(),
        &runner,
        &[
            "nightly",
            "--input",
            "in",
            "--out",
            "rpm-out",
            "--base-url",
            "https://packages.oblikovati.org",
            "--gpg-key",
            "OBKKEYID",
        ],
    )
    .unwrap();
    let repo = read_text(&tree.root().join("rpm-out/oblikovati.repo")).unwrap();
    assert!(repo.contains("gpgcheck=1"));
    assert!(repo.contains("repo_gpgcheck=1"));
    assert!(runner.calls.borrow().iter().any(|c| c[0] == "rpmsign"));
    assert!(runner.calls.borrow().iter().any(|c| c[0] == "createrepo_c"));

    // AUR PKGBUILD + .SRCINFO parity
    let x86_sha = "a".repeat(64);
    let arm_sha = "b".repeat(64);
    run_aur_cli(
        tree.root(),
        &[
            "stable",
            "--version",
            "0.0016900.2.0",
            "--out",
            "aur-out",
            "--x86-url",
            "https://downloads.oblikovati.org/oblikovati_0.0016900.2.0_amd64.deb",
            "--x86-sha256",
            &x86_sha,
            "--arm-url",
            "https://downloads.oblikovati.org/oblikovati_0.0016900.2.0_arm64.deb",
            "--arm-sha256",
            &arm_sha,
        ],
    )
    .unwrap();
    let pkgbuild = read_text(&tree.root().join("aur-out/PKGBUILD")).unwrap();
    let srcinfo = read_text(&tree.root().join("aur-out/.SRCINFO")).unwrap();
    assert!(pkgbuild.contains("pkgname=oblikovati-bin"));
    assert!(pkgbuild.contains("vulkan-icd-loader"));
    assert!(pkgbuild.contains(&x86_sha));
    assert!(srcinfo.contains("pkgname = oblikovati-bin"));
    assert!(srcinfo.contains(&arm_sha));

    assert!(run_aur_cli(tree.root(), &["stable", "--version", "bad"]).is_err());
    assert!(run_apt_cli(tree.root(), &runner, &[]).is_err());
}
