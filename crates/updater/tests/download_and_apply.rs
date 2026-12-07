// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration tests for resumable downloads, atomic swap/rollback, and `UpdateService`.
#![allow(unused_crate_dependencies)]

mod common;

use common::{
    FakeClock, FakeCommandExecutor, FakeFileSystem, FakeHttpTransport, FakeSignatureVerifier,
    PRIMARY_SEED, default_keys, default_native_policy, sample_manifest, sign_bytes,
};
use oblikovati_updater::{
    ApplyOutcome, ApplyRequest, Clock, CommandExecutor, FileSystem, InstallOrigin, OriginProbe,
    OsCommandExecutor, OsFileSystem, SystemClock, UpdateChannel, UpdatePhase, UpdateService,
    UpdateServiceConfig, apply_staged_update, download_verified_artifact, rollback_from_backup,
};
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn downloads_with_http_range_resume_and_rejects_corrupted_digests() {
    let payload = b"0123456789abcdef-oblikovati-binary";
    let manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    let artifact = &manifest.artifacts[0];
    let http = FakeHttpTransport {
        support_range: true,
        ..Default::default()
    };
    http.put(&artifact.url, payload.to_vec());

    let fs = FakeFileSystem::default();
    fs.put_file("/stage/obk.AppImage.part", &payload[..10]);
    let dest = PathBuf::from("/stage/obk.AppImage");
    let out = download_verified_artifact(artifact, &dest, &fs, &http).unwrap();
    assert_eq!(out.resumed_from_offset, 10);
    assert_eq!(out.bytes_written, payload.len() as u64);
    assert_eq!(fs.read(&dest).unwrap(), payload);

    let mut bad_art = artifact.clone();
    bad_art.sha256 = "0".repeat(64);
    let bad_dest = PathBuf::from("/stage/bad.AppImage");
    assert!(download_verified_artifact(&bad_art, &bad_dest, &fs, &http).is_err());
    assert!(!fs.exists(&PathBuf::from("/stage/bad.AppImage.part")));

    let mut bad_size = artifact.clone();
    bad_size.size_bytes += 5;
    assert!(download_verified_artifact(&bad_size, &bad_dest, &fs, &http).is_err());
}

#[test]
fn applies_atomic_swap_and_auto_rolls_back_on_linux_windows_and_macos_faults() {
    let policy = default_native_policy();
    let ok_sig = FakeSignatureVerifier { allow: true };

    let fs = FakeFileSystem::default();
    let cmd = FakeCommandExecutor::default();
    let deb_req = ApplyRequest {
        origin: InstallOrigin::LinuxDeb,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("/usr/bin/oblikovati"),
        staged_path: PathBuf::from("/tmp/staged"),
        backup_path: PathBuf::from("/tmp/bak"),
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("/usr/bin/oblikovati-cli"),
    };
    let res = apply_staged_update(&deb_req, &fs, &cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(res, ApplyOutcome::ManagedByPackageManager(_)));

    let fs = FakeFileSystem::default();
    fs.put_file("/opt/oblikovati.AppImage", b"v1-good");
    fs.put_file("/opt/oblikovati.AppImage.staged", b"v2-broken");
    let cmd = FakeCommandExecutor::default();
    cmd.push_ok(0, "0.0016900.2.0", "");
    cmd.push_ok(1, "", "crash on launch");
    let linux_req = ApplyRequest {
        origin: InstallOrigin::LinuxAppImage,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("/opt/oblikovati.AppImage"),
        staged_path: PathBuf::from("/opt/oblikovati.AppImage.staged"),
        backup_path: PathBuf::from("/opt/oblikovati.AppImage.bak"),
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("/opt/oblikovati.AppImage"),
    };
    let outcome = apply_staged_update(&linux_req, &fs, &cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(outcome, ApplyOutcome::RolledBack { .. }));
    assert_eq!(
        fs.read(PathBuf::from("/opt/oblikovati.AppImage").as_path())
            .unwrap(),
        b"v1-good"
    );

    let win_cmd = FakeCommandExecutor::default();
    win_cmd.push_ok(0, "", "");
    win_cmd.push_ok(1, "", "bad version");
    win_cmd.push_ok(0, "", "");
    let win_req = ApplyRequest {
        origin: InstallOrigin::WindowsMsiPerUser,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("C:\\Programs\\Oblikovati"),
        staged_path: PathBuf::from("C:\\Temp\\v2.msi"),
        backup_path: PathBuf::from("C:\\Temp\\v1.msi"),
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("C:\\Programs\\Oblikovati\\bin\\oblikovati-cli.exe"),
    };
    let outcome = apply_staged_update(&win_req, &fs, &win_cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(outcome, ApplyOutcome::RolledBack { .. }));
    assert!(
        win_cmd
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.contains("MSIINSTALLPERUSER=1") && c.contains("v1.msi"))
    );

    let mac_fs = FakeFileSystem::default();
    mac_fs.put_file("/Applications/Oblikovati.app", b"v1-app");
    mac_fs.put_file("/Applications/Oblikovati.Staged.app", b"v2-app");
    let mac_cmd = FakeCommandExecutor::default();
    mac_cmd.push_ok(0, "0.0016900.2.0", "");
    let mac_req = ApplyRequest {
        origin: InstallOrigin::MacOsAppBundle,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("/Applications/Oblikovati.app"),
        staged_path: PathBuf::from("/Applications/Oblikovati.Staged.app"),
        backup_path: PathBuf::from("/Applications/Oblikovati.Backup.app"),
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from(
            "/Applications/Oblikovati.app/Contents/MacOS/oblikovati-cli",
        ),
    };
    let upgraded = apply_staged_update(&mac_req, &mac_fs, &mac_cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(upgraded, ApplyOutcome::Upgraded { .. }));
    rollback_from_backup(
        InstallOrigin::MacOsAppBundle,
        &mac_req.active_path,
        &mac_req.backup_path,
        &mac_fs,
        &mac_cmd,
    )
    .unwrap();
    assert_eq!(mac_fs.read(&mac_req.active_path).unwrap(), b"v1-app");
}

#[test]
fn update_service_end_to_end_check_download_apply_and_os_ports() {
    let payload = b"verified-appimage-v2";
    let manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    let m_bytes = serde_json::to_vec(&manifest).unwrap();
    let sig = sign_bytes(&m_bytes, &PRIMARY_SEED);

    let http = FakeHttpTransport {
        support_range: true,
        ..Default::default()
    };
    http.put(
        "https://updates.oblikovati.org/stable/update-manifest.json",
        m_bytes,
    );
    http.put(
        "https://updates.oblikovati.org/stable/update-manifest.json.sig",
        sig.into_bytes(),
    );
    http.put(&manifest.artifacts[0].url, payload.to_vec());

    let fs = FakeFileSystem::default();
    fs.set_env("APPIMAGE", "/opt/oblikovati.AppImage");
    fs.put_file("/opt/oblikovati.AppImage", b"v1");
    let clock = FakeClock(1_796_700_100);
    let cmd = FakeCommandExecutor::default();
    cmd.push_ok(0, "0.0016900.2.0", "");
    cmd.push_ok(0, "0.0016900.2.0", "");
    let sig_v = FakeSignatureVerifier { allow: true };

    let cfg = UpdateServiceConfig {
        current_version: "0.0016900.1.0".into(),
        channel: UpdateChannel::Stable,
        manifest_url: "https://updates.oblikovati.org/stable/update-manifest.json".into(),
        signature_url: "https://updates.oblikovati.org/stable/update-manifest.json.sig".into(),
        min_published_at_unix: 1_796_600_000,
        pinned_keys: default_keys(),
        native_sig_policy: default_native_policy(),
        probe: OriginProbe::current(
            PathBuf::from("/opt/oblikovati.AppImage"),
            UpdateChannel::Stable,
        ),
        target_platform: "linux".into(),
        target_arch: "x86_64".into(),
        staging_dir: PathBuf::from("/tmp/staging"),
        active_path: PathBuf::from("/opt/oblikovati.AppImage"),
        backup_path: PathBuf::from("/opt/oblikovati.AppImage.bak"),
        cli_verify_path: PathBuf::from("/opt/oblikovati.AppImage"),
    };

    let mut svc = UpdateService::new(cfg, &fs, &http, &clock, &cmd, &sig_v);
    let avail = svc.check_for_updates().unwrap().unwrap();
    assert_eq!(avail.product_version, "0.0016900.2.0");
    assert_eq!(svc.status().phase, UpdatePhase::UpdateAvailable);

    svc.download_available().unwrap();
    assert_eq!(svc.status().phase, UpdatePhase::ReadyToApply);

    let applied = svc.apply_staged().unwrap();
    assert!(matches!(applied, ApplyOutcome::Upgraded { .. }));
    assert_eq!(svc.status().phase, UpdatePhase::UpToDate);
    svc.rollback().unwrap();
    assert_eq!(
        fs.read(PathBuf::from("/opt/oblikovati.AppImage").as_path())
            .unwrap(),
        b"v1"
    );

    svc.set_channel(UpdateChannel::Nightly);
    assert_eq!(svc.status().channel, UpdateChannel::Nightly);
    assert!(svc.check_for_updates().is_err());
    assert_eq!(svc.status().phase, UpdatePhase::Failed);

    let dir = TempDir::new().unwrap();
    let os_fs = OsFileSystem;
    let a = dir.path().join("a.bin");
    let b = dir.path().join("b.bin");
    os_fs.write(&a, b"abc").unwrap();
    os_fs.append(&a, b"def").unwrap();
    assert_eq!(os_fs.file_len(&a).unwrap(), 6);
    os_fs.copy(&a, &b).unwrap();
    assert!(!os_fs.list_dir(dir.path()).unwrap().is_empty());
    os_fs.rename(&b, &dir.path().join("c.bin")).unwrap();
    os_fs.remove_path(&dir.path().join("c.bin")).unwrap();
    assert!(SystemClock.now_unix() > 0);
    let echo = OsCommandExecutor.run("true", &[]).unwrap();
    assert_eq!(echo.status, 0);
}
