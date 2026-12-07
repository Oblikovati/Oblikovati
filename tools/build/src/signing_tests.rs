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
fn windows_authenticode_signs_and_verifies_exe_and_dll_trees() {
    let tree = FixtureTree::new();
    tree.put("win/bin/oblikovati.exe", "gui");
    tree.put("win/bin/oblikovati_thumbnail_provider.dll", "com");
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
}
