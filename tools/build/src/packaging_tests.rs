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
fn stage_contains_real_binaries_and_required_metadata() {
    let tree = FixtureTree::new();
    let platform = platform("x86_64-unknown-linux-gnu").unwrap();
    resources_fixture(&tree);
    for file in [
        "LICENSE",
        "target/release-build.json",
        "target/x86_64-unknown-linux-gnu/release/oblikovati-cli",
        "target/x86_64-unknown-linux-gnu/release/oblikovati",
    ] {
        tree.put(file, "fixture bytes");
    }
    let stage = stage_product(tree.root(), &config(), platform).unwrap();
    assert!(stage.join("bin/oblikovati-cli").is_file());
    assert!(stage.join("bin/oblikovati").is_file());
    assert!(stage.join("release-manifest.json").is_file());
    stage_product(tree.root(), &config(), platform).unwrap();
    let runner = FakeRunner::default();
    assert!(smoke(tree.root(), &runner, platform, &stage, "0.1.2.3").is_err());
    runner.replies.borrow_mut().push_back(Ok("0.1.2.3".into()));
    assert!(
        smoke(tree.root(), &runner, platform, &stage, "0.1.2.3")
            .unwrap_err()
            .contains("smoke test")
    );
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
