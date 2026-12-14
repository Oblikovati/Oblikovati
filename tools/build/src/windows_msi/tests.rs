// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Windows dual-scope WiX `.msi` and `winget` manifest generators (`#4318`).

use super::*;
use crate::{
    platform::platform,
    process::tests::FakeRunner,
    tree::{read_text, tests::FixtureTree},
};

#[test]
fn wxs_declares_dual_scope_upgrade_codes_progids_icons_shortcuts_and_com_thumbnailer() {
    let tree = FixtureTree::new();
    tree.put("stage/bin/oblikovati-cli.exe", "cli");
    tree.put("stage/bin/oblikovati.exe", "gui");
    tree.put("stage/bin/oblikovati_thumbnailer.dll", "thumb");
    tree.put("stage/bin/runtime_dep.dll", "dep");
    tree.put("stage/share/oblikovati-rust/fonts/Inter.ttf", "font");
    tree.put("stage/share/oblikovati-rust/NOTICES", "notices");
    tree.put("stage/share/oblikovati-rust/icons/documents/opd.ico", "ico");

    let stable = wxs::render_wxs(
        "x86_64-pc-windows-msvc",
        "0.0016900.2.0",
        &tree.root().join("stage"),
        &tree.root().join("packaging/resources"),
    )
    .unwrap();
    assert!(stable.contains("Scope=\"perUserOrMachine\""));
    assert!(!stable.contains("Property Id=\"ALLUSERS\""));
    assert!(!stable.contains("Property Id=\"MSIINSTALLPERUSER\""));
    assert!(stable.contains("{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E01}"));
    assert!(stable.contains("Oblikovati.Part.1"));
    assert!(stable.contains("oblikovati_thumbnailer.dll"));
    assert!(!stable.contains("oblikovati_thumbnail_provider.dll"));
    assert!(stable.contains("oblikovati.exe"));
    assert!(stable.contains("runtime_dep.dll"));
    assert!(stable.contains("Inter.ttf"));
    assert!(stable.contains("NOTICES"));
    assert!(stable.contains("OblikovatiStartShortcut"));
    assert!(stable.contains("Directory=\"AppMenuFolder\""));
    assert!(stable.contains("{e357fccd-a995-4576-b01f-234630154e96}"));
    assert!(stable.contains("Root=\"HKMU\""));
    for ext in ["opd", "oad", "odd", "ord", "oif", "obk"] {
        assert!(
            stable.contains(&format!("DefaultIcon\" Value=\"[#DocIcon_{ext}],0\"")),
            "missing DefaultIcon for .{ext}"
        );
        assert!(
            stable.contains(&format!("icons\\documents\\{ext}.ico")),
            "missing staged .ico file for .{ext}"
        );
    }

    let nightly = wxs::render_wxs(
        "aarch64-pc-windows-msvc",
        "0.0016900.2.0-nightly.26120712",
        Path::new("stage"),
        Path::new("packaging/resources"),
    )
    .unwrap();
    assert!(nightly.contains("{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E02}"));
    assert!(nightly.contains("Oblikovati Preview"));
    assert_eq!(wxs::msi_version("0.0016900.2.3").unwrap(), "0.2.65535");
    assert!(
        wxs::render_wxs(
            "x86_64-unknown-linux-gnu",
            "0.0016900.2.0",
            Path::new("s"),
            Path::new("r")
        )
        .is_err()
    );
}

#[test]
fn winget_emits_multi_arch_yaml_manifests_and_build_msi_invokes_wix() {
    let tree = FixtureTree::new();
    let x64_sha = "a".repeat(64);
    let arm_sha = "b".repeat(64);
    winget::run_winget_cli(
        tree.root(),
        &[
            "stable",
            "--version",
            "0.0016900.2.0",
            "--out",
            "winget-out",
            "--x64-url",
            "https://downloads.oblikovati.org/oblikovati-0.0016900.2.0-windows-amd64.msi",
            "--x64-sha256",
            &x64_sha,
            "--arm64-url",
            "https://downloads.oblikovati.org/oblikovati-0.0016900.2.0-windows-arm64.msi",
            "--arm64-sha256",
            &arm_sha,
        ],
    )
    .unwrap();
    let inst = read_text(
        &tree
            .root()
            .join("winget-out/Oblikovati.Oblikovati.installer.yaml"),
    )
    .unwrap();
    assert!(inst.contains("Scope: user"));
    assert!(inst.contains("Architecture: x64"));
    assert!(inst.contains("Architecture: arm64"));
    assert!(inst.contains(&x64_sha.to_ascii_uppercase()));
    assert!(
        tree.root()
            .join("winget-out/Oblikovati.Oblikovati.yaml")
            .is_file()
    );
    assert!(
        tree.root()
            .join("winget-out/Oblikovati.Oblikovati.locale.en-US.yaml")
            .is_file()
    );
    assert!(winget::run_winget_cli(tree.root(), &[]).is_err());

    let plat = platform("x86_64-pc-windows-msvc").unwrap();
    let out_msi = tree
        .root()
        .join("dist/oblikovati-0.0016900.2.0-windows-amd64.msi");
    tree.put(
        "dist/oblikovati-0.0016900.2.0-windows-amd64.msi",
        "fixture msi",
    );
    let runner = FakeRunner::default();
    let built = build_msi(
        tree.root(),
        &runner,
        plat,
        &tree.root().join("stage"),
        &tree.root().join("res"),
        "0.0016900.2.0",
        false,
    )
    .unwrap();
    assert_eq!(built, out_msi);
    assert!(runner.calls.borrow().iter().any(|c| c[0] == "wix"));
}
