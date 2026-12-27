// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for `cargo xtask release`.

use super::*;
use crate::{
    archive,
    platform::artifact_names,
    process::tests::FakeRunner,
    release_fixture::{ReleaseFixture, VERSION},
    tree::{read_text, tests::FixtureTree},
};

#[test]
fn release_preflight_checks_changelog_clean_tree_and_revision() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    assert!(run(root, &fixture, &["preflight", "stable"]).is_err());

    fixture.tree.put(
        "CHANGELOG.md",
        "## [Unreleased]\n\n## [0.1.0] - 2026-11-01\n\n### Added\n\n- Old release\n",
    );
    let empty_err = run(root, &fixture, &["preflight", "stable"]).unwrap_err();
    assert!(empty_err.contains("## [Unreleased]"), "{empty_err}");

    fixture.tree.put(
        "CHANGELOG.md",
        "## [Unreleased]\n\n### Added\n\n- Release item\n",
    );
    let head = "c".repeat(40);
    run(
        root,
        &fixture,
        &["preflight", "stable", "--revision", &head],
    )
    .unwrap();
    run(root, &fixture, &["preflight", "build", "--revision", &head]).unwrap();
    assert!(
        run(
            root,
            &fixture,
            &["preflight", "build", "--revision", "short"]
        )
        .is_err()
    );
    assert!(run(root, &fixture, &["preflight", "bogus"]).is_err());
}

#[test]
fn release_request_writes_github_output_and_skips_already_previewed_commits() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    fixture
        .tree
        .put("CHANGELOG.md", "## [Unreleased]\n\n### Added\n\n- Item\n");
    let gh_out = root.join("gh-output.txt");
    run(
        root,
        &fixture,
        &[
            "request",
            "stable",
            "--require-enabled",
            "true",
            "--github-output",
            &gh_out.to_string_lossy(),
        ],
    )
    .unwrap();
    let written = read_text(&gh_out).unwrap();
    assert!(written.contains("proceed=true"));
    assert!(written.contains(&format!("version={VERSION}")));

    assert!(
        run(
            root,
            &fixture,
            &["request", "stable", "--require-enabled", "false"]
        )
        .is_err()
    );

    let skip_out = root.join("gh-skip.txt");
    let runner = FakeRunner::default();
    let head = "c".repeat(40);
    runner.replies.borrow_mut().extend([
        Ok(r#"[{"tagName":"rust-nightly-0.1.0-cccccccccccc","isDraft":false}]"#.into()),
        Ok(head.clone()),
        Ok(head),
    ]);
    run(
        root,
        &runner,
        &[
            "request",
            "nightly",
            "--skip-if-previewed",
            "--github-output",
            &skip_out.to_string_lossy(),
        ],
    )
    .unwrap();
    assert_eq!(read_text(&skip_out).unwrap().trim(), "proceed=false");
}

#[test]
fn release_mac_bundle_extracts_stage_archives_and_publish_runs_draft_to_immutable() {
    let fixture = ReleaseFixture::new("aarch64-apple-darwin");
    let root = fixture.tree.root();
    fixture
        .tree
        .put("CHANGELOG.md", "## [Unreleased]\n\n### Added\n\n- Item\n");
    run(
        root,
        &fixture,
        &["package", "aarch64-apple-darwin", VERSION],
    )
    .unwrap();
    let pkg = root.join("target/package/aarch64-apple-darwin");
    let archives = root.join("stage-archives");
    for suffix in ["macos-amd64", "macos-arm64"] {
        archive::create(&pkg, &archives.join(format!("macos-stage-{suffix}.tar.gz"))).unwrap();
    }
    run(
        root,
        &fixture,
        &[
            "mac-bundle",
            VERSION,
            "--stage-archives",
            &archives.to_string_lossy(),
        ],
    )
    .unwrap();
    assert!(
        root.join("dist/Oblikovati.app/Contents/Info.plist")
            .is_file()
    );
    assert!(
        root.join(format!("dist/oblikovati-{VERSION}-macos-universal.dmg"))
            .is_file()
    );
    assert!(
        root.join(format!("dist/oblikovati-{VERSION}-macos-universal.pkg"))
            .is_file()
    );
    run(
        root,
        &fixture,
        &[
            "homebrew-cask",
            "--version",
            VERSION,
            "--dmg",
            &format!("dist/oblikovati-{VERSION}-macos-universal.dmg"),
            "--out",
            "dist/homebrew",
        ],
    )
    .unwrap();
    assert!(root.join("dist/homebrew/Casks/oblikovati.rb").is_file());

    for name in artifact_names(VERSION).unwrap() {
        fixture.tree.put(&format!("artifacts/{name}"), "pkg bytes");
    }
    let sign_seed = "1111111111111111111111111111111111111111111111111111111111111111";
    fixture.tree.put("update-signing.key", sign_seed);
    let rev = "c".repeat(40);
    run(
        root,
        &fixture,
        &[
            "publish",
            "nightly",
            "--version",
            VERSION,
            "--revision",
            &rev,
            "--input",
            "artifacts",
            "--output",
            "published",
            "--manifests-out",
            "pkg-manifests",
            "--signing-key-file",
            "update-signing.key",
        ],
    )
    .unwrap();
    assert!(root.join("published/update-manifest.json").is_file());
    assert!(root.join("published/update-manifest.json.sig").is_file());
    assert!(root.join("pkg-manifests/aur/PKGBUILD").is_file());
    assert!(root.join("pkg-manifests/aur/.SRCINFO").is_file());
    assert!(
        root.join("pkg-manifests/winget/Oblikovati.Oblikovati.yaml")
            .is_file()
    );
    assert!(
        root.join("pkg-manifests/homebrew/Casks/oblikovati.rb")
            .is_file()
    );
    let sums = read_text(&root.join("published/checksums.txt")).unwrap();
    assert!(sums.contains("update-manifest.json"));
    assert!(sums.contains("update-manifest.json.sig"));
    let calls = fixture.calls.borrow();
    let create_idx = calls
        .iter()
        .position(|c| {
            c.contains("gh release create rust-nightly-")
                && c.contains("--draft")
                && c.contains("--latest=false")
                && c.contains("--prerelease")
                && c.contains("update-manifest.json")
        })
        .expect("expected draft gh release create with update-manifest.json");
    let edit_idx = calls
        .iter()
        .position(|c| {
            c.contains("gh release edit rust-nightly-")
                && c.contains("--draft=false")
                && c.contains("--latest=false")
        })
        .expect("expected gh release edit --draft=false");
    assert!(
        create_idx < edit_idx,
        "draft release creation must happen before --draft=false finalization"
    );
    assert_eq!(
        publish::release_tag("stable", VERSION, &rev).unwrap(),
        format!("rust-v{VERSION}")
    );
    assert!(
        run(
            root,
            &fixture,
            &[
                "publish",
                "--channel",
                "nightly",
                "--version",
                VERSION,
                "--artifacts",
                "artifacts",
                "--output",
                "published-unsigned",
            ],
        )
        .is_err(),
        "release publish must fail closed without an Ed25519 signing key"
    );
}

#[test]
fn release_rehearse_and_clean_verify_archives_and_reclaim_storage() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    fixture
        .tree
        .put("CHANGELOG.md", "## [Unreleased]\n\n### Added\n\n- Item\n");
    fixture.tree.put(
        "tools/build/wasm-toolchain.toml",
        "[toolchain]\nchannel = \"nightly-2026-12-24\"\n",
    );
    for asset in [
        "index.html",
        "styles.css",
        "main.js",
        "document-store.js",
        "file-host.js",
        "file-panel.js",
        "screen-keyboard.js",
        "touch-bar.js",
        "touch-gestures.js",
        "touch-host.js",
        "orchestrator.js",
        "icon-cache.js",
        "addin-host.js",
        "addin-worker.js",
        "wasm_exec.js",
    ] {
        fixture.tree.put(&format!("web/{asset}"), "web\n");
    }
    fixture.tree.put("web/pkg/oblikovati_web.js", "export {}\n");

    run(root, &fixture, &["rehearse", "--version", VERSION]).unwrap();
    assert!(
        root.join(format!(
            "dist/oblikovati-rust-web-{VERSION}-wasm32-webgpu.tar.gz"
        ))
        .is_file()
    );

    let clean_tree = FixtureTree::new();
    clean_tree.put("target/xtask/debug/oblikovati-build", "bin");
    clean_tree.put("target/dist/pkg.tar.gz", "pkg");
    clean_tree.put("dist/archive.tar.gz", "b");
    clean_tree.put("stage/tmp", "c");
    clean_tree.put(".slim/worktrees/release-merged/README.md", "r");
    clean_tree.put(".slim/worktrees/release-unmerged/README.md", "u");

    let r_dry = FakeRunner::default();
    r_dry.replies.borrow_mut().extend([
        Ok(String::new()),
        Ok("a".repeat(40)),
        Ok(String::new()),
        Ok(String::new()),
        Ok("b".repeat(40)),
        Err("not ancestor".into()),
        Err("not ancestor".into()),
    ]);
    run(clean_tree.root(), &r_dry, &["clean", "--dry-run"]).unwrap();
    assert!(clean_tree.root().join("dist/archive.tar.gz").is_file());

    let active_exe = clean_tree
        .root()
        .join("target/xtask/debug/oblikovati-build");
    let r_real = FakeRunner::default();
    r_real.replies.borrow_mut().extend([
        Ok(String::new()),
        Ok("a".repeat(40)),
        Ok(String::new()),
        Ok(String::new()),
        Ok(String::new()),
        Ok("b".repeat(40)),
        Err("not ancestor".into()),
        Err("not ancestor".into()),
        Ok(String::new()),
    ]);
    clean::run_clean_with_exe(clean_tree.root(), &r_real, false, Some(&active_exe)).unwrap();
    assert!(active_exe.is_file());
    assert!(!clean_tree.root().join("target/dist").exists());
    assert!(!clean_tree.root().join("dist").exists());
    assert!(!clean_tree.root().join("stage").exists());
    let calls = r_real.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"remove".into()) && c.iter().any(|a| a.contains("release-merged")))
    );
    assert!(
        !calls
            .iter()
            .any(|c| c.iter().any(|a| a.contains("release-unmerged")))
    );
    assert!(calls.iter().any(|c| c == &["git", "worktree", "prune"]));
}

#[test]
fn release_sign_and_verify_manifest_cli_round_trips_and_rejects_bad_flags() {
    let tree = FixtureTree::new();
    let seed = "1111111111111111111111111111111111111111111111111111111111111111";
    let secondary_seed = "2222222222222222222222222222222222222222222222222222222222222222";
    let pubkey = crate::update_manifest::public_key_hex(seed).unwrap();
    let sec_pub = crate::update_manifest::public_key_hex(secondary_seed).unwrap();
    tree.put("signing.key", seed);
    tree.put("pub.hex", &pubkey);
    let manifest_json = serde_json::json!({
        "format": 1,
        "channel": "stable",
        "product_version": VERSION,
        "published_at_unix": 1796680000u64,
        "application_commit": "a".repeat(40),
        "minimum_from_version": "0.0015400.0.1",
        "api": {"repository": "Oblikovati/Oblikovati.API", "version": "0.154.0", "revision": "b".repeat(40)},
        "kernel": {"repository": "Oblikovati/Martensite", "version": "0.18.2", "revision": "c".repeat(40)},
        "release_notes_sha256": "d".repeat(64),
        "artifacts": [{
            "platform": "linux",
            "arch": "x86_64",
            "install_kind": "deb",
            "url": "https://downloads.oblikovati.org/oblikovati.deb",
            "size_bytes": 1024,
            "sha256": "e".repeat(64)
        }]
    })
    .to_string();
    tree.put("update-manifest.json", &manifest_json);
    let runner = FakeRunner::default();
    run(
        tree.root(),
        &runner,
        &[
            "sign-manifest",
            "update-manifest.json",
            "--key-file",
            "signing.key",
            "--out",
            "update-manifest.json.sig",
        ],
    )
    .unwrap();
    run(
        tree.root(),
        &runner,
        &[
            "verify-manifest",
            "update-manifest.json",
            "--sig",
            "update-manifest.json.sig",
            "--pubkey",
            "pub.hex",
            "--secondary-pubkey",
            &sec_pub,
            "--channel",
            "stable",
            "--current-version",
            "0.0015400.0.5",
            "--min-published-unix",
            "1796600000",
        ],
    )
    .unwrap();
    assert!(run(tree.root(), &runner, &["sign-manifest"]).is_err());
    assert!(run(tree.root(), &runner, &["verify-manifest"]).is_err());
}
