// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic integration tests for macOS `"universal"` `.zip` (`--keepParent`) and `.dmg` staging.
#![allow(unused_crate_dependencies)]

mod common;

use common::{
    FakeClock, FakeCommandExecutor, FakeFileSystem, FakeHttpTransport, FakeSignatureVerifier,
    PRIMARY_SEED, default_keys, default_native_policy, sample_manifest, sign_bytes,
};
use oblikovati_updater::{
    FileSystem, OriginProbe, UpdateChannel, UpdatePhase, UpdateService, UpdateServiceConfig,
};
use std::path::{Path, PathBuf};

#[test]
fn update_service_stages_macos_universal_zip_and_dmg_bundles_and_rejects_pkg() {
    let payload = b"macos-zip-bundle-v2";
    let mut manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    manifest.artifacts[0].platform = "macos".into();
    manifest.artifacts[0].arch = "universal".into();
    manifest.artifacts[0].install_kind = "zip".into();
    let m_bytes = serde_json::to_vec(&manifest).unwrap();
    let sig = sign_bytes(&m_bytes, &PRIMARY_SEED);

    let http = FakeHttpTransport::default();
    http.put(
        UpdateChannel::Stable.default_manifest_url(),
        m_bytes.clone(),
    );
    http.put(
        UpdateChannel::Stable.default_signature_url(),
        sig.clone().into_bytes(),
    );
    http.put(&manifest.artifacts[0].url, payload.to_vec());

    let fs = FakeFileSystem::default();
    fs.put_file("/Applications/Oblikovati.app", b"v1");
    // Simulate `ditto -c -k --keepParent` extracting inner `Oblikovati.app` inside unpack dir.
    fs.put_file("/Applications/.oblikovati-zip-unpack/Oblikovati.app", b"v2");
    fs.set_dir(
        "/Applications/.oblikovati-zip-unpack",
        vec![PathBuf::from(
            "/Applications/.oblikovati-zip-unpack/Oblikovati.app",
        )],
    );
    let clock = FakeClock(1_796_700_100);
    let cmd = FakeCommandExecutor::default();
    cmd.push_ok(0, "", ""); // ditto -x -k
    let sig_v = FakeSignatureVerifier { allow: true };

    let cfg = UpdateServiceConfig {
        current_version: "0.0016900.1.0".into(),
        channel: UpdateChannel::Stable,
        manifest_url: UpdateChannel::Stable.default_manifest_url().into(),
        signature_url: UpdateChannel::Stable.default_signature_url().into(),
        min_published_at_unix: 1_796_600_000,
        pinned_keys: default_keys(),
        native_sig_policy: default_native_policy(),
        probe: OriginProbe {
            target_os: "macos".into(),
            exe_path: PathBuf::from("/Applications/Oblikovati.app/Contents/MacOS/oblikovati"),
            channel: UpdateChannel::Stable,
        },
        target_platform: "macos".into(),
        target_arch: "aarch64".into(),
        staging_dir: PathBuf::from("/tmp/staging"),
        active_path: PathBuf::from("/Applications/Oblikovati.app"),
        backup_path: PathBuf::from("/Applications/Oblikovati.Backup.app"),
        cli_verify_path: PathBuf::from(
            "/Applications/Oblikovati.app/Contents/MacOS/oblikovati-cli",
        ),
    };

    let mut svc = UpdateService::new(cfg.clone(), &fs, &http, &clock, &cmd, &sig_v);
    svc.check_for_updates().unwrap().unwrap();
    let dl = svc.download_available().unwrap();
    assert_eq!(
        dl.staged_path,
        PathBuf::from("/Applications/Oblikovati.Staged.app")
    );
    assert_eq!(
        fs.read(Path::new("/Applications/Oblikovati.Staged.app"))
            .unwrap(),
        b"v2"
    );
    assert!(cmd.calls.lock().unwrap()[0].contains(".oblikovati-zip-unpack"));
    let saved = svc.status().clone();
    svc.restore_status(saved);

    // Universal macOS `.dmg` mounts via hdiutil, copies inner .app via ditto, and detaches.
    let mut dmg_manifest = manifest.clone();
    dmg_manifest.artifacts[0].install_kind = "dmg".into();
    let dm_bytes = serde_json::to_vec(&dmg_manifest).unwrap();
    let dsig = sign_bytes(&dm_bytes, &PRIMARY_SEED);
    http.put(UpdateChannel::Stable.default_manifest_url(), dm_bytes);
    http.put(
        UpdateChannel::Stable.default_signature_url(),
        dsig.into_bytes(),
    );
    fs.put_file(
        "/Applications/.oblikovati-dmg-mount/Oblikovati.app",
        b"v2-dmg",
    );
    fs.set_dir(
        "/Applications/.oblikovati-dmg-mount",
        vec![PathBuf::from(
            "/Applications/.oblikovati-dmg-mount/Oblikovati.app",
        )],
    );
    let dmg_cmd = FakeCommandExecutor::default();
    dmg_cmd.push_ok(0, "", ""); // hdiutil attach
    dmg_cmd.push_ok(0, "", ""); // ditto
    dmg_cmd.push_ok(0, "", ""); // hdiutil detach
    let mut svc_dmg = UpdateService::new(cfg.clone(), &fs, &http, &clock, &dmg_cmd, &sig_v);
    svc_dmg.check_for_updates().unwrap().unwrap();
    let dl_dmg = svc_dmg.download_available().unwrap();
    assert_eq!(
        dl_dmg.staged_path,
        PathBuf::from("/Applications/Oblikovati.Staged.app")
    );
    let dmg_calls = dmg_cmd.calls.lock().unwrap();
    assert!(dmg_calls[0].starts_with("hdiutil attach -nobrowse -readonly -mountpoint "));
    assert!(dmg_calls[1].starts_with("ditto /Applications/.oblikovati-dmg-mount/Oblikovati.app "));
    assert!(dmg_calls[2].starts_with("hdiutil detach "));

    // UpToDate when current_version == manifest version.
    let mut same_cfg = cfg.clone();
    same_cfg.current_version = "0.0016900.2.0".into();
    let mut svc_same = UpdateService::new(same_cfg, &fs, &http, &clock, &cmd, &sig_v);
    assert!(svc_same.check_for_updates().unwrap().is_none());
    assert_eq!(svc_same.status().phase, UpdatePhase::UpToDate);
    assert!(svc_same.download_available().is_err());

    // Flat .pkg artifact is rejected for macOS .app bundle staging.
    let mut pkg_manifest = manifest;
    pkg_manifest.artifacts[0].install_kind = "pkg".into();
    let pm_bytes = serde_json::to_vec(&pkg_manifest).unwrap();
    let psig = sign_bytes(&pm_bytes, &PRIMARY_SEED);
    http.put(UpdateChannel::Stable.default_manifest_url(), pm_bytes);
    http.put(
        UpdateChannel::Stable.default_signature_url(),
        psig.into_bytes(),
    );
    let mut svc_pkg = UpdateService::new(cfg, &fs, &http, &clock, &cmd, &sig_v);
    svc_pkg.check_for_updates().unwrap().unwrap();
    assert!(svc_pkg.download_available().is_err());
}

fn full_alphabetical_manifest() -> oblikovati_updater::UpdateManifest {
    let mut m = common::sample_manifest("0.0017000.1.0", UpdateChannel::Stable, b"payload");
    let entry =
        |platform: &str, arch: &str, kind: &str, name: &str| oblikovati_updater::UpdateArtifact {
            platform: platform.into(),
            arch: arch.into(),
            install_kind: kind.into(),
            url: format!("https://downloads.oblikovati.org/{name}"),
            size_bytes: 1024,
            sha256: "a".repeat(64),
            product_version: None,
        };
    // Sorted alphabetically by filename just like `BTreeMap` in `release-manifest.json`.
    m.artifacts = vec![
        entry(
            "linux",
            "x86_64",
            "deb",
            "oblikovati-0.0017000.1.0_amd64.deb",
        ),
        entry(
            "linux",
            "x86_64",
            "rpm",
            "oblikovati-0.0017000.1.0-1.x86_64.rpm",
        ),
        entry(
            "macos",
            "universal",
            "dmg",
            "oblikovati-0.0017000.1.0-macos-universal.dmg",
        ),
        entry(
            "macos",
            "universal",
            "pkg",
            "oblikovati-0.0017000.1.0-macos-universal.pkg",
        ),
        entry(
            "windows",
            "x86_64",
            "msi",
            "oblikovati-0.0017000.1.0-windows-amd64.msi",
        ),
        entry(
            "linux",
            "x86_64",
            "appimage",
            "oblikovati-rust-0.0017000.1.0-linux-amd64.AppImage",
        ),
        entry(
            "linux",
            "x86_64",
            "tar.gz",
            "oblikovati-rust-0.0017000.1.0-linux-amd64.tar.gz",
        ),
        entry(
            "macos",
            "universal",
            "zip",
            "oblikovati-rust-0.0017000.1.0-macos-universal.zip",
        ),
        entry(
            "windows",
            "x86_64",
            "zip",
            "oblikovati-rust-0.0017000.1.0-windows-amd64.zip",
        ),
        entry(
            "linux",
            "x86_64",
            "cli",
            "oblikovati-rust-cli-0.0017000.1.0-linux-amd64.tar.gz",
        ),
    ];
    m
}

#[test]
fn select_artifact_matches_install_kind_for_every_install_origin() {
    use oblikovati_updater::InstallOrigin;
    let manifest = full_alphabetical_manifest();
    let cases = [
        ("linux", "x86_64", InstallOrigin::LinuxDeb, "deb", ".deb"),
        ("linux", "x86_64", InstallOrigin::LinuxRpm, "rpm", ".rpm"),
        (
            "linux",
            "x86_64",
            InstallOrigin::LinuxAppImage,
            "appimage",
            ".AppImage",
        ),
        (
            "linux",
            "x86_64",
            InstallOrigin::LinuxStandalone,
            "tar.gz",
            "linux-amd64.tar.gz",
        ),
        (
            "linux",
            "x86_64",
            InstallOrigin::LinuxPacmanAur,
            "tar.gz",
            "linux-amd64.tar.gz",
        ),
        (
            "windows",
            "x86_64",
            InstallOrigin::WindowsMsiPerUser,
            "msi",
            ".msi",
        ),
        (
            "windows",
            "x86_64",
            InstallOrigin::WindowsMsiPerMachine,
            "msi",
            ".msi",
        ),
        (
            "windows",
            "x86_64",
            InstallOrigin::WindowsPortable,
            "zip",
            "windows-amd64.zip",
        ),
        (
            "macos",
            "aarch64",
            InstallOrigin::MacOsAppBundle,
            "zip",
            "macos-universal.zip",
        ),
        (
            "macos",
            "x86_64",
            InstallOrigin::MacOsHomebrewCask,
            "zip",
            "macos-universal.zip",
        ),
    ];
    for (platform, arch, origin, expected_kind, suffix) in cases {
        let picked =
            oblikovati_updater::select_artifact_for_origin(&manifest, platform, arch, origin)
                .unwrap_or_else(|| panic!("expected artifact for {origin:?}"));
        assert_eq!(picked.install_kind, expected_kind, "origin={origin:?}");
        assert!(
            picked.url.ends_with(suffix),
            "origin={origin:?} url={}",
            picked.url
        );
    }
}
