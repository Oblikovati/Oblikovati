// SPDX-License-Identifier: GPL-2.0-only

use super::{
    build_dmg, build_pkg,
    cask::{CaskOptions, generate_cask, lint_cask, run_cask_cli},
    dmg_filename, pkg_filename,
};
use crate::{
    channel::Channel,
    process::tests::FakeRunner,
    signing::SigningIdentity,
    tree::{read_text, tests::FixtureTree},
};

const STABLE_VER: &str = "0.0015400.1.0";
const NIGHTLY_VER: &str = "0.0015400.1.0-nightly.26120723";

#[test]
fn build_dmg_stages_app_and_applications_symlink_and_signs_when_requested() {
    let tree = FixtureTree::new();
    tree.put("dist/Oblikovati.app/Contents/MacOS/oblikovati", "gui");
    tree.put("dist/Oblikovati.app/Contents/MacOS/oblikovati-cli", "cli");
    let runner = FakeRunner::default();
    let app = tree.root().join("dist/Oblikovati.app");
    let unsigned = build_dmg(tree.root(), &runner, &app, STABLE_VER, None).unwrap();
    assert_eq!(
        unsigned.file_name().unwrap(),
        dmg_filename(STABLE_VER).as_str()
    );
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "ln" && c.contains(&"/Applications".into()))
    );
    assert!(calls.iter().any(|c| c[0] == "hdiutil" && c[1] == "create"));
    drop(calls);

    let signed_runner = FakeRunner::default();
    let identity = SigningIdentity {
        developer_id: "Developer ID Application: Oblikovati".into(),
        installer_id: Some("Developer ID Installer: Oblikovati".into()),
        keychain: "ci.keychain".into(),
    };
    build_dmg(
        tree.root(),
        &signed_runner,
        &app,
        STABLE_VER,
        Some(&identity),
    )
    .unwrap();
    let scalls = signed_runner.calls.borrow();
    assert!(scalls.iter().any(|c| c[0] == "codesign"));
    assert!(scalls.iter().any(|c| c.contains(&"notarytool".into())));
    assert!(scalls.iter().any(|c| c.contains(&"staple".into())));
    assert!(
        scalls
            .iter()
            .any(|c| c[0] == "spctl" && c.contains(&"context:primary-signature".into()))
    );
}

#[test]
fn build_pkg_runs_pkgbuild_productbuild_and_productsign_with_notarization() {
    let tree = FixtureTree::new();
    tree.put(
        "dist/Oblikovati Preview.app/Contents/MacOS/oblikovati",
        "gui",
    );
    let app = tree.root().join("dist/Oblikovati Preview.app");
    let runner = FakeRunner::default();
    let out = build_pkg(tree.root(), &runner, &app, NIGHTLY_VER, None).unwrap();
    assert_eq!(out.file_name().unwrap(), pkg_filename(NIGHTLY_VER).as_str());
    let dist_xml = read_text(
        &tree
            .root()
            .join("target/macos-pkg/oblikovati-nightly/distribution.xml"),
    )
    .unwrap();
    assert!(dist_xml.contains("org.oblikovati.preview.pkg"));
    assert!(dist_xml.contains("hostArchitectures=\"x86_64,arm64\""));

    let signed_runner = FakeRunner::default();
    let identity = SigningIdentity {
        developer_id: "Developer ID Application: Oblikovati".into(),
        installer_id: Some("Developer ID Installer: Oblikovati".into()),
        keychain: "ci.keychain".into(),
    };
    build_pkg(
        tree.root(),
        &signed_runner,
        &app,
        NIGHTLY_VER,
        Some(&identity),
    )
    .unwrap();
    let calls = signed_runner.calls.borrow();
    assert!(calls.iter().any(|c| c[0] == "pkgbuild"));
    assert!(calls.iter().any(|c| c[0] == "productbuild"));
    assert!(calls.iter().any(|c| c[0] == "productsign"));
    assert!(calls.iter().any(|c| c.contains(&"notarytool".into())));
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "spctl" && c.contains(&"install".into()))
    );
    drop(calls);

    let app_only_runner = FakeRunner::default();
    let missing_installer = SigningIdentity {
        developer_id: "Developer ID Application: Oblikovati".into(),
        installer_id: None,
        keychain: "ci.keychain".into(),
    };
    let app_only_pkg = build_pkg(
        tree.root(),
        &app_only_runner,
        &app,
        NIGHTLY_VER,
        Some(&missing_installer),
    )
    .unwrap();
    assert_eq!(
        app_only_pkg.file_name().unwrap(),
        pkg_filename(NIGHTLY_VER).as_str()
    );
    let acalls = app_only_runner.calls.borrow();
    assert!(acalls.iter().any(|c| c[0] == "productbuild"));
    assert!(!acalls.iter().any(|c| c[0] == "productsign"));
}

#[test]
fn homebrew_cask_generates_and_lints_stable_and_nightly_formulas() {
    let tree = FixtureTree::new();
    let dmg = format!("dist/{}", dmg_filename(STABLE_VER));
    tree.put(&dmg, "fixture universal dmg bytes");
    run_cask_cli(
        tree.root(),
        &[
            "--version",
            STABLE_VER,
            "--dmg",
            &dmg,
            "--out",
            "homebrew-tap",
            "--url-base",
            "https://downloads.oblikovati.org/stable",
        ],
    )
    .unwrap();
    let rb = read_text(&tree.root().join("homebrew-tap/Casks/oblikovati.rb")).unwrap();
    assert!(rb.contains("cask \"oblikovati\" do"));
    assert!(rb.contains("app \"Oblikovati.app\""));
    assert!(rb.contains("binary \"#{appdir}/Oblikovati.app/Contents/MacOS/oblikovati-cli\""));
    assert!(rb.contains("zap trash:"));
    assert!(rb.contains("https://downloads.oblikovati.org/stable/"));

    let nightly_dmg = format!("dist/{}", dmg_filename(NIGHTLY_VER));
    tree.put(&nightly_dmg, "fixture nightly dmg bytes");
    let out = generate_cask(&CaskOptions {
        version: NIGHTLY_VER.into(),
        channel: Channel::Nightly,
        dmg_path: tree.root().join(&nightly_dmg),
        output_dir: tree.root().join("homebrew-tap"),
        url_base: "https://downloads.oblikovati.org/nightly".into(),
    })
    .unwrap();
    let nightly_rb = read_text(&out).unwrap();
    assert!(nightly_rb.contains("cask \"oblikovati-nightly\" do"));
    assert!(nightly_rb.contains("app \"Oblikovati Preview.app\""));

    assert!(lint_cask("cask \"x\" do\nend").is_err());
    assert!(run_cask_cli(tree.root(), &["--bogus"]).is_err());
    assert!(run_cask_cli(tree.root(), &["--version", STABLE_VER]).is_err());
}
