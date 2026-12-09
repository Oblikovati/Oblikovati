// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{platform::platform, process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn dependency_paths_keep_spaces_and_distinguish_system_libraries() {
    assert_eq!(
        linked_paths("binary:\n  /tmp/a b.dylib (compatibility version 1.0.0)\n"),
        ["/tmp/a b.dylib"]
    );
    assert!(!bundled_dependency("/usr/lib/libSystem.B.dylib"));
    assert!(!bundled_dependency(
        "/System/Library/Frameworks/Metal.framework/Metal"
    ));
    assert!(bundled_dependency("/opt/homebrew/lib/libvulkan.1.dylib"));
    let nightly_info = plist("0.0015400.1.0-nightly.26101012", "1791633600").unwrap();
    assert!(nightly_info.contains("org.oblikovati.preview"));
    assert!(nightly_info.contains("<key>CFBundleName</key><string>Oblikovati Preview</string>"));
    assert!(
        nightly_info.contains("<key>CFBundleShortVersionString</key><string>0.15400.1</string>")
    );
    assert!(nightly_info.contains("OblikovatiProductVersion"));
    assert!(nightly_info.contains("<key>CFBundleExecutable</key><string>oblikovati</string>"));
    assert!(nightly_info.contains("<key>LSHandlerRank</key><string>Alternate</string>"));
    assert!(!nightly_info.contains("<key>LSHandlerRank</key><string>Owner</string>"));
    for uti in [
        "org.oblikovati.part",
        "org.oblikovati.assembly",
        "org.oblikovati.drawing",
        "org.oblikovati.presentation",
        "org.oblikovati.ifeature",
        "org.oblikovati.legacy",
    ] {
        assert!(nightly_info.contains(uti), "missing UTI {uti}");
    }
    let stable_info = plist("0.0015400.1.0", "1791633600").unwrap();
    assert!(stable_info.contains("org.oblikovati.app"));
    assert!(stable_info.contains("<key>CFBundleName</key><string>Oblikovati</string>"));
    assert!(stable_info.contains("<key>LSHandlerRank</key><string>Owner</string>"));
    assert!(!stable_info.contains("<key>LSHandlerRank</key><string>Alternate</string>"));
    assert!(plist("0.1.2.3", "bad").is_err());
    assert!(plist("0.1.2.3", "999999999999").is_err());
    assert!(short_version("0.1").is_err());
}

#[test]
fn thumbnail_extension_builds_with_swiftc_and_renders_channel_specific_plist() {
    let tree = FixtureTree::new();
    tree.put("stage/lib/liboblikovati_thumbnailer.a", "staticlib");
    tree.put(
        "packaging/macos/ThumbnailExtension/ThumbnailProvider.swift",
        "swift",
    );
    tree.put(
        "packaging/macos/ThumbnailExtension/oblikovati_thumbnailer.h",
        "header",
    );
    let runner = FakeRunner::default();
    let plat = platform("aarch64-apple-darwin").unwrap();
    let out =
        build_thumbnail_extension(tree.root(), &runner, plat, &tree.root().join("stage")).unwrap();
    assert!(out.ends_with(
        "PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension"
    ));
    assert!(
        !tree
            .root()
            .join("stage/lib/liboblikovati_thumbnailer.a")
            .exists()
    );
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0][0], "swiftc");
    assert!(calls[0].contains(&"arm64-apple-macos13.0".into()));
    assert!(calls[0].contains(&"OblikovatiThumbnailExtension".into()));
    assert!(calls[0].contains(&"-import-objc-header".into()));
    assert!(
        calls[0]
            .iter()
            .any(|a| a.ends_with("ThumbnailProvider.swift"))
    );
    assert!(
        calls[0]
            .iter()
            .any(|a| a.ends_with("liboblikovati_thumbnailer.a"))
    );

    // Missing static lib fails closed
    assert!(
        build_thumbnail_extension(tree.root(), &runner, plat, &tree.root().join("stage")).is_err()
    );

    // Dynamic .appex Info.plist renders real module name, channel bundle ID, and versions
    let stable_ext = thumbnail_extension_plist("0.0015400.1.0", "1791633600").unwrap();
    assert!(stable_ext.contains("<string>org.oblikovati.app.thumbnailer</string>"));
    assert!(stable_ext.contains("<string>OblikovatiThumbnailExtension.ThumbnailProvider</string>"));
    assert!(!stable_ext.contains("$(PRODUCT_MODULE_NAME)"));
    assert!(stable_ext.contains("<key>CFBundleShortVersionString</key><string>0.15400.1</string>"));

    let nightly_ext =
        thumbnail_extension_plist("0.0015400.1.0-nightly.26101012", "1791633600").unwrap();
    assert!(nightly_ext.contains("<string>org.oblikovati.preview.thumbnailer</string>"));
    assert!(nightly_ext.contains("Oblikovati Preview Quick Look Thumbnails"));
    assert!(!nightly_ext.contains("$(PRODUCT_MODULE_NAME)"));
}

#[test]
fn universal_merge_refuses_missing_architecture_or_different_resources() {
    let tree = FixtureTree::new();
    let runner = FakeRunner::default();
    for architecture in ["intel", "arm"] {
        tree.put(&format!("{architecture}/bin/oblikovati"), architecture);
        tree.put(
            &format!("{architecture}/PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension"),
            architecture,
        );
        tree.put(&format!("{architecture}/LICENSE"), "GPL");
    }
    merge(
        tree.root(),
        &runner,
        &tree.root().join("intel"),
        &tree.root().join("arm"),
        &tree.root().join("universal"),
    )
    .unwrap();
    assert_eq!(runner.calls.borrow().len(), 4);
    tree.put("arm/LICENSE", "different");
    assert!(
        merge(
            tree.root(),
            &runner,
            &tree.root().join("intel"),
            &tree.root().join("arm"),
            &tree.root().join("out")
        )
        .is_err()
    );
    tree.put("arm/lib/extra.dylib", "extra");
    assert!(
        merge(
            tree.root(),
            &runner,
            &tree.root().join("intel"),
            &tree.root().join("arm"),
            &tree.root().join("out")
        )
        .unwrap_err()
        .contains("inventories")
    );
}
