// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{process::tests::FakeRunner, release_config::tests::config, tree::tests::FixtureTree};

pub(crate) fn resources_fixture(tree: &FixtureTree) {
    for path in [
        "icons/oblikovati.svg",
        "icons/oblikovati.png",
        "icons/oblikovati.ico",
        "icons/Oblikovati.icns",
        "icons/hicolor/256x256/apps/oblikovati.png",
        "icons/hicolor/scalable/apps/oblikovati.svg",
        "icons/documents/opd.svg",
        "icons/documents/oad.svg",
        "icons/documents/odd.svg",
        "icons/documents/ord.svg",
        "icons/documents/oif.svg",
        "icons/documents/obk.svg",
        "fonts/font",
        "shaders/shader",
        "templates/part",
        "catalogs/materials",
        "NOTICES",
        "linux/org.oblikovati.Oblikovati.desktop",
        "linux/org.oblikovati.xml",
        "linux/oblikovati.thumbnailer",
        "linux/org.oblikovati.Oblikovati.metainfo.xml",
        "linux/oblikovati-release.asc",
    ] {
        tree.put(&format!("packaging/resources/{path}"), "fixture bytes");
    }
}

#[test]
fn complete_resources_are_mandatory_and_paths_cannot_escape() {
    let tree = FixtureTree::new();
    let mut config = config();
    assert!(
        resources(tree.root(), &config)
            .unwrap_err()
            .contains("resource")
    );
    resources_fixture(&tree);
    let source = resources(tree.root(), &config).unwrap();
    copy_tree(&source, &tree.root().join("copied")).unwrap();
    assert_eq!(
        source_files(&tree.root().join("copied")).unwrap().len(),
        REQUIRED_RESOURCES.len()
    );
    config.product.resources = "../outside".into();
    assert!(resources(tree.root(), &config).is_err());
}

#[test]
fn stage_contains_real_binaries_thumbnailer_and_required_metadata() {
    let tree = FixtureTree::new();
    let plat = platform("x86_64-unknown-linux-gnu").unwrap();
    resources_fixture(&tree);
    for file in [
        "LICENSE",
        "target/release-build.json",
        "target/x86_64-unknown-linux-gnu/release/oblikovati-cli",
        "target/x86_64-unknown-linux-gnu/release/oblikovati",
        "target/x86_64-unknown-linux-gnu/release/oblikovati-thumbnailer",
    ] {
        tree.put(file, "fixture bytes");
    }
    let stage = stage_product(tree.root(), &config(), plat).unwrap();
    assert!(stage.join("bin/oblikovati-cli").is_file());
    assert!(stage.join("bin/oblikovati").is_file());
    assert!(stage.join("bin/oblikovati-thumbnailer").is_file());
    assert!(stage.join("release-manifest.json").is_file());
    stage_product(tree.root(), &config(), plat).unwrap();
    let runner = FakeRunner::default();
    assert!(smoke(tree.root(), &runner, plat, &stage, "0.1.2.3").is_err());
    runner.replies.borrow_mut().push_back(Ok("0.1.2.3".into()));
    assert!(
        smoke(tree.root(), &runner, plat, &stage, "0.1.2.3")
            .unwrap_err()
            .contains("smoke test")
    );
}

#[test]
fn stage_and_build_product_include_platform_specific_thumbnailer_targets() {
    let tree = FixtureTree::new();
    resources_fixture(&tree);
    tree.put("LICENSE", "GPL");
    tree.put("target/release-build.json", "{}");

    // Windows stages oblikovati_thumbnailer.dll in bin/
    for file in [
        "target/x86_64-pc-windows-msvc/release/oblikovati-cli.exe",
        "target/x86_64-pc-windows-msvc/release/oblikovati.exe",
        "target/x86_64-pc-windows-msvc/release/oblikovati_thumbnailer.dll",
    ] {
        tree.put(file, "win bytes");
    }
    let win_stage = stage_product(
        tree.root(),
        &config(),
        platform("x86_64-pc-windows-msvc").unwrap(),
    )
    .unwrap();
    assert!(win_stage.join("bin/oblikovati_thumbnailer.dll").is_file());

    // macOS stages liboblikovati_thumbnailer.a in lib/
    for file in [
        "target/aarch64-apple-darwin/release/oblikovati-cli",
        "target/aarch64-apple-darwin/release/oblikovati",
        "target/aarch64-apple-darwin/release/liboblikovati_thumbnailer.a",
    ] {
        tree.put(file, "mac bytes");
    }
    let mac_stage = stage_product(
        tree.root(),
        &config(),
        platform("aarch64-apple-darwin").unwrap(),
    )
    .unwrap();
    assert!(mac_stage.join("lib/liboblikovati_thumbnailer.a").is_file());

    // Verify build_product invokes --bin on Linux and --lib on Windows/macOS
    let runner = FakeRunner::default();
    for (target, expected_flag) in [
        ("x86_64-unknown-linux-gnu", "--bin"),
        ("x86_64-pc-windows-msvc", "--lib"),
        ("aarch64-apple-darwin", "--lib"),
    ] {
        runner.calls.borrow_mut().clear();
        runner.replies.borrow_mut().extend([
            Ok("a".repeat(40)),
            Ok("rustc 1.101.0".into()),
            Ok("1796700000".into()),
            Ok(String::new()),
            Ok(String::new()),
        ]);
        build_product(tree.root(), &runner, &config(), target, "0.1.2.3").unwrap();
        let calls = runner.calls.borrow();
        assert!(
            calls
                .iter()
                .any(|c| c.contains(&"oblikovati-thumbnailer".into())
                    && c.contains(&expected_flag.into())),
            "target {target}: expected thumbnailer cargo build with {expected_flag}, got {calls:?}"
        );
    }
}

#[test]
fn repository_packaging_resources_directory_is_complete() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap();
    let cfg = crate::release_config::load(repo_root).unwrap();
    let dir = resources(repo_root, &cfg).unwrap();
    assert!(
        dir.join("linux/org.oblikovati.Oblikovati.metainfo.xml")
            .is_file()
    );
    assert!(dir.join("icons/Oblikovati.icns").is_file());
}
