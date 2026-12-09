// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn apple_rejection_stops_publication_and_nested_code_is_signed_first() {
    let tree = FixtureTree::new();
    tree.put("app/Contents/MacOS/oblikovati-cli", "cli");
    tree.put("app/Contents/Frameworks/libMoltenVK.dylib", "dylib");
    tree.put(
        "app/Contents/PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension",
        "appex",
    );
    tree.put(
        "packaging/macos/ThumbnailExtension/ThumbnailExtension.entitlements",
        "<plist/>",
    );
    let runner = FakeRunner::default();
    let identity = SigningIdentity {
        developer_id: "Developer ID".into(),
        installer_id: Some("Developer ID Installer".into()),
        keychain: "temporary.keychain".into(),
    };
    sign_app(
        tree.root(),
        &runner,
        &tree.root().join("app"),
        &tree.root().join("app.zip"),
        &identity,
    )
    .unwrap();
    let calls = runner.calls.borrow();
    assert!(calls[0].last().unwrap().ends_with("libMoltenVK.dylib"));
    assert!(
        calls[1]
            .last()
            .unwrap()
            .ends_with("OblikovatiThumbnailExtension")
    );
    assert!(calls[2].contains(&"--entitlements".into()));
    assert!(calls[2].last().unwrap().ends_with(".appex"));
    assert!(calls[3].last().unwrap().ends_with("oblikovati-cli"));
    assert!(calls.iter().any(|c| c.contains(&"notarytool".into())));
    assert!(calls.iter().any(|c| c.contains(&"staple".into())));
    drop(calls);
    runner
        .replies
        .borrow_mut()
        .push_back(Err("Apple rejected".into()));
    assert!(
        sign_app(
            tree.root(),
            &runner,
            &tree.root().join("app"),
            &tree.root().join("app.zip"),
            &identity
        )
        .is_err()
    );
}

#[test]
fn standalone_gui_and_cli_executables_are_both_signed() {
    let tree = FixtureTree::new();
    tree.put("bin/oblikovati", "gui");
    tree.put("bin/oblikovati-cli", "cli");
    let runner = FakeRunner::default();
    let identity = SigningIdentity {
        developer_id: "Developer ID".into(),
        installer_id: None,
        keychain: "temporary.keychain".into(),
    };
    sign_tree(tree.root(), &runner, &tree.root().join("bin"), &identity).unwrap();
    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 2, "expected GUI and CLI signatures: {calls:?}");
    assert!(
        calls
            .iter()
            .any(|call| call.last().unwrap().ends_with("oblikovati"))
    );
    assert!(
        calls
            .iter()
            .any(|call| call.last().unwrap().ends_with("oblikovati-cli"))
    );
}

#[test]
fn sign_stage_signs_inner_appex_macho_and_excludes_unbundled_plugins_from_cli_notarization() {
    let tree = FixtureTree::new();
    tree.put("stage/bin/oblikovati-cli", "cli");
    tree.put("stage/lib/libvulkan.1.dylib", "vk");
    tree.put(
        "stage/PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension",
        "appex-macho",
    );
    let runner = FakeRunner::default();
    let identity = SigningIdentity {
        developer_id: "Developer ID".into(),
        installer_id: None,
        keychain: "temporary.keychain".into(),
    };
    sign_stage(tree.root(), &runner, &tree.root().join("stage"), &identity).unwrap();
    assert!(
        !tree
            .root()
            .join("target/notarize-cli-stage/PlugIns")
            .exists()
    );
    assert!(
        tree.root()
            .join("target/notarize-cli-stage/bin/oblikovati-cli")
            .is_file()
    );
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "codesign"
                && c.last().unwrap().ends_with("OblikovatiThumbnailExtension"))
    );
    assert!(
        !calls
            .iter()
            .any(|c| c[0] == "codesign" && c.last().unwrap().ends_with(".appex"))
    );
}

#[test]
fn windows_authenticode_signs_and_verifies_exe_and_dll_trees() {
    let tree = FixtureTree::new();
    tree.put("win/bin/oblikovati.exe", "gui");
    tree.put("win/bin/oblikovati_thumbnailer.dll", "com");
    tree.put("win/share/readme.txt", "doc");
    let runner = FakeRunner::default();
    let creds = WindowsSigningCredentials {
        pfx_path: "cert.pfx".into(),
        password: "secret".into(),
        timestamp_url: "http://timestamp.digicert.com".into(),
    };
    sign_windows_tree(tree.root(), &runner, &tree.root().join("win"), &creds).unwrap();
    let calls = runner.calls.borrow();
    // 2 files * (sign + verify) = 4 signtool invocations
    assert_eq!(calls.len(), 4);
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "signtool" && c[1] == "sign" && c.iter().any(|a| a == "/tr"))
    );
    assert!(
        calls
            .iter()
            .any(|c| c[0] == "signtool" && c[1] == "verify" && c.iter().any(|a| a == "/pa"))
    );
    assert!(optional_windows_credentials().unwrap().is_none());
    let no_installer = SigningIdentity {
        developer_id: "Developer ID".into(),
        installer_id: None,
        keychain: "ci.keychain".into(),
    };
    assert!(
        sign_and_notarize_pkg(
            tree.root(),
            &runner,
            Path::new("u.pkg"),
            Path::new("s.pkg"),
            &no_installer
        )
        .unwrap_err()
        .contains("DEVELOPER_ID_INSTALLER")
    );
}
