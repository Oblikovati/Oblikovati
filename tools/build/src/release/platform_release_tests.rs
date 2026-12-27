// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for per-platform `request`, `collect`, `verify`, `publish`, and `merge-feeds` (`#4343`).

use super::*;
use crate::{
    platform::{ReleasePlatform, artifact_names_for},
    process::tests::FakeRunner,
    release_fixture::{ReleaseFixture, VERSION},
    tree::{read_text, tests::FixtureTree},
    update_manifest::{
        PinnedKeys, UpdateManifest, VerificationPolicy, public_key_hex, verify_manifest_file,
    },
};

const SEED_HEX: &str = "1111111111111111111111111111111111111111111111111111111111111111";

#[test]
fn per_platform_publish_creates_or_appends_github_release_and_merges_live_feeds() {
    let fixture = ReleaseFixture::new("aarch64-apple-darwin");
    let root = fixture.tree.root();
    fixture
        .tree
        .put("CHANGELOG.md", "## [Unreleased]\n\n### Added\n\n- Item\n");
    fixture.tree.put("signing.key", SEED_HEX);
    let rev = "c".repeat(40);

    // 1. macOS finishes first: creates the GitHub release and emits only Homebrew Cask manifests.
    for name in artifact_names_for(VERSION, ReleasePlatform::Macos).unwrap() {
        fixture
            .tree
            .put(&format!("in-macos/{name}"), "macos package bytes");
    }
    fixture.fail_command("gh release view");
    run(
        root,
        &fixture,
        &[
            "publish",
            "nightly",
            "--platform",
            "macos",
            "--version",
            VERSION,
            "--revision",
            &rev,
            "--input",
            "in-macos",
            "--output",
            "dist-macos",
            "--manifests-out",
            "manifests-macos",
            "--signing-key-file",
            "signing.key",
        ],
    )
    .unwrap();
    fixture.clear_failure("gh release view");
    assert!(
        root.join("dist-macos/release-manifest-macos.json")
            .is_file()
    );
    assert!(root.join("dist-macos/update-manifest-macos.json").is_file());
    assert!(
        root.join("dist-macos/update-manifest-macos.json.sig")
            .is_file()
    );
    assert!(
        root.join("manifests-macos/homebrew/Casks/oblikovati.rb")
            .is_file()
    );
    assert!(!root.join("manifests-macos/aur").exists());
    assert!(!root.join("manifests-macos/winget").exists());
    assert!(
        fixture
            .calls
            .borrow()
            .iter()
            .any(|c| c.contains("gh release create rust-nightly-"))
    );

    // 2. Windows finishes second while the GitHub release already exists -> appends via `gh release upload --clobber`.
    for name in artifact_names_for(VERSION, ReleasePlatform::Windows).unwrap() {
        fixture
            .tree
            .put(&format!("in-windows/{name}"), "windows package bytes");
    }
    run(
        root,
        &fixture,
        &[
            "publish",
            "nightly",
            "--platform",
            "windows",
            "--version",
            VERSION,
            "--revision",
            &rev,
            "--input",
            "in-windows",
            "--output",
            "dist-windows",
            "--manifests-out",
            "manifests-windows",
            "--signing-key-file",
            "signing.key",
        ],
    )
    .unwrap();
    assert!(
        root.join("dist-windows/release-manifest-windows.json")
            .is_file()
    );
    assert!(
        root.join("manifests-windows/winget/Oblikovati.Oblikovati.yaml")
            .is_file()
    );
    assert!(!root.join("manifests-windows/homebrew").exists());
    assert!(
        fixture
            .calls
            .borrow()
            .iter()
            .any(|c| c.contains("gh release upload rust-nightly-") && c.contains("--clobber"))
    );

    // 3. `merge-feeds` merges an older preserved Windows feed with a newer macOS feed without clobbering either.
    let older_win = "0.015400.1.0-nightly.26121012";
    let newer_mac = "0.015400.1.0-nightly.26121018";
    stage_platform_site_feed(
        &fixture.tree,
        "windows",
        older_win,
        1_796_700_000,
        "windows",
        "x86_64",
        "msi",
    );
    stage_platform_site_feed(
        &fixture.tree,
        "macos",
        newer_mac,
        1_796_721_600,
        "macos",
        "universal",
        "dmg",
    );

    run(
        root,
        &fixture,
        &[
            "merge-feeds",
            "nightly",
            "--site-dir",
            "dist-site",
            "--signing-key-file",
            "signing.key",
        ],
    )
    .unwrap();

    let merged_path = root.join("dist-site/releases/nightly/update-manifest.json");
    let merged_sig = root.join("dist-site/releases/nightly/update-manifest.json.sig");
    let policy = VerificationPolicy {
        expected_channel: crate::channel::Channel::Nightly,
        current_version: Some(older_win.into()),
        min_published_at_unix: 1_796_600_000,
        keys: PinnedKeys {
            primary_hex: public_key_hex(SEED_HEX).unwrap(),
            secondary_hex: None,
        },
    };
    let verified: UpdateManifest =
        verify_manifest_file(&merged_path, &merged_sig, &policy).unwrap();
    assert_eq!(verified.product_version, newer_mac);
    assert_eq!(verified.artifacts.len(), 2);
    let win_art = verified
        .artifacts
        .iter()
        .find(|a| a.platform == "windows")
        .unwrap();
    let mac_art = verified
        .artifacts
        .iter()
        .find(|a| a.platform == "macos")
        .unwrap();
    assert_eq!(win_art.product_version.as_deref(), Some(older_win));
    assert_eq!(mac_art.product_version.as_deref(), Some(newer_mac));
    assert!(
        root.join("dist-site/releases/nightly/release-manifest.json")
            .is_file()
    );
    assert!(
        read_text(&root.join("dist-site/releases/nightly/checksums.txt"))
            .unwrap()
            .contains("update-manifest.json.sig")
    );
}

#[test]
fn request_skip_if_previewed_tracks_each_platform_independently_and_reuses_nightly_version() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    fixture
        .tree
        .put("CHANGELOG.md", "## [Unreleased]\n\n### Added\n\n- Item\n");
    let head = "c".repeat(40);
    let existing_ver = "0.015400.1.0-nightly.26121016";
    let tag = format!("rust-nightly-{existing_ver}-cccccccccccc");

    // macOS already uploaded `release-manifest-macos.json`, so `--platform macos` skips:
    let mac_runner = FakeRunner::default();
    mac_runner.replies.borrow_mut().extend([
        Ok(format!(r#"[{{"tagName":"{tag}","isDraft":false}}]"#)),
        Ok(head.clone()),
        Ok(head.clone()),
        Ok(r#"{"assets":[{"name":"release-manifest-macos.json"}]}"#.into()),
    ]);
    let mac_out = root.join("mac-out.txt");
    run(
        root,
        &mac_runner,
        &[
            "request",
            "nightly",
            "--platform",
            "macos",
            "--skip-if-previewed",
            "--github-output",
            &mac_out.to_string_lossy(),
        ],
    )
    .unwrap();
    assert_eq!(read_text(&mac_out).unwrap().trim(), "proceed=false");

    // Windows has NOT uploaded `release-manifest-windows.json` to `tag` yet -> proceeds and reuses `existing_ver`!
    fixture.queue_gh_replies(vec![
        format!(r#"[{{"tagName":"{tag}","isDraft":false}}]"#),
        r#"{"assets":[{"name":"release-manifest-macos.json"}]}"#.into(),
    ]);
    let win_out = root.join("win-out.txt");
    run(
        root,
        &fixture,
        &[
            "request",
            "nightly",
            "--platform",
            "windows",
            "--skip-if-previewed",
            "--github-output",
            &win_out.to_string_lossy(),
        ],
    )
    .unwrap();
    let win_text = read_text(&win_out).unwrap();
    assert!(win_text.contains("proceed=true"));
    assert!(win_text.contains(&format!("version={existing_ver}")));
}

#[test]
fn merge_feeds_deduplicates_duplicate_platform_artifacts_keeping_newest_version() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    fixture.tree.put("signing.key", SEED_HEX);
    let older = "0.015400.1.0-nightly.26121012";
    let newer = "0.015400.1.0-nightly.26121018";
    stage_platform_site_feed(
        &fixture.tree,
        "linux",
        older,
        1_796_700_000,
        "linux",
        "x86_64",
        "deb",
    );
    // Simulate a duplicate entry carrying the same (linux, x86_64, deb) tuple in another feed.
    stage_platform_site_feed(
        &fixture.tree,
        "macos",
        newer,
        1_796_721_600,
        "linux",
        "x86_64",
        "deb",
    );
    run(
        root,
        &fixture,
        &[
            "merge-feeds",
            "nightly",
            "--site-dir",
            "dist-site",
            "--signing-key-file",
            "signing.key",
        ],
    )
    .unwrap();
    let merged: UpdateManifest = serde_json::from_str(
        &read_text(&root.join("dist-site/releases/nightly/update-manifest.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(merged.artifacts.len(), 1);
    assert_eq!(merged.artifacts[0].product_version.as_deref(), Some(newer));
}

fn stage_platform_site_feed(
    tree: &FixtureTree,
    sub: &str,
    ver: &str,
    unix: u64,
    plat: &str,
    arch: &str,
    kind: &str,
) {
    let fname = format!("oblikovati-nightly-{ver}-{plat}.{kind}");
    let update = serde_json::json!({
        "format": 1,
        "channel": "nightly",
        "product_version": ver,
        "published_at_unix": unix,
        "application_commit": "a".repeat(40),
        "minimum_from_version": null,
        "api": {"repository": "Oblikovati/Oblikovati.API", "version": "0.170.0", "revision": "b".repeat(40)},
        "kernel": {"repository": "Oblikovati/Martensite", "version": "0.18.3", "revision": "c".repeat(40)},
        "release_notes_sha256": "d".repeat(64),
        "artifacts": [{
            "platform": plat,
            "arch": arch,
            "install_kind": kind,
            "url": format!("https://github.com/Oblikovati/Oblikovati/releases/download/tag/{fname}"),
            "size_bytes": 4096u64,
            "sha256": "e".repeat(64),
            "product_version": ver
        }]
    });
    let rel = serde_json::json!({
        "format": 2,
        "version": ver,
        "application_commit": "a".repeat(40),
        "toolchain": "rustc 1.101.0",
        "dependencies": toml::from_str::<crate::release_config::ReleaseConfig>(include_str!("../../../../release.toml")).unwrap(),
        "artifacts": { fname: "e".repeat(64) }
    });
    tree.put(
        &format!("dist-site/releases/nightly/{sub}/update-manifest.json"),
        &serde_json::to_string_pretty(&update).unwrap(),
    );
    tree.put(
        &format!("dist-site/releases/nightly/{sub}/release-manifest.json"),
        &serde_json::to_string_pretty(&rel).unwrap(),
    );
}
