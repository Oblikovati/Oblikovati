// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration tests for resumable downloads, atomic swap/rollback, transport, and `UpdateService`.
#![allow(unused_crate_dependencies)]

mod common;

use common::{
    FakeClock, FakeCommandExecutor, FakeFileSystem, FakeHttpTransport, FakeSignatureVerifier,
    PRIMARY_SEED, default_keys, default_native_policy, sample_manifest, sign_bytes,
};
use oblikovati_updater::{
    ApplyOutcome, ApplyRequest, Clock, CommandExecutor, FileSystem, HttpTransport, InstallOrigin,
    OriginProbe, OsCommandExecutor, OsFileSystem, SystemClock, SystemHttpTransport, UpdateChannel,
    UpdatePhase, UpdateService, UpdateServiceConfig, apply_staged_update,
    download_verified_artifact, rollback_from_backup, staged_part_path,
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    thread,
};
use tempfile::TempDir;

#[test]
fn downloads_with_digest_scoped_range_resume_and_ignores_stale_previous_part() {
    let payload_v2 = b"0123456789abcdef-oblikovati-binary-v2";
    let manifest_v2 = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload_v2);
    let art_v2 = &manifest_v2.artifacts[0];
    let payload_v3 = b"zzzzzzzzzzzzzzzz-oblikovati-binary-v3-longer";
    let manifest_v3 = sample_manifest("0.0016900.3.0", UpdateChannel::Stable, payload_v3);
    let art_v3 = &manifest_v3.artifacts[0];

    let http = FakeHttpTransport {
        support_range: true,
        ..Default::default()
    };
    http.put(&art_v2.url, payload_v2.to_vec());

    let fs = FakeFileSystem::default();
    let dest = PathBuf::from("/stage/obk.AppImage");
    let v2_part = staged_part_path(&dest, &art_v2.sha256);
    fs.put_file(&v2_part, &payload_v2[..10]);
    let out = download_verified_artifact(art_v2, &dest, &fs, &http).unwrap();
    assert_eq!(out.resumed_from_offset, 10);
    assert_eq!(out.bytes_written, payload_v2.len() as u64);
    assert_eq!(fs.read(&dest).unwrap(), payload_v2);

    // Stale leftover partial bytes from v2 must never corrupt v3 download.
    fs.put_file(&v2_part, b"CORRUPT-LEFTOVER-V2");
    http.put(&art_v3.url, payload_v3.to_vec());
    let out_v3 = download_verified_artifact(art_v3, &dest, &fs, &http).unwrap();
    assert_eq!(out_v3.resumed_from_offset, 0);
    assert_eq!(fs.read(&dest).unwrap(), payload_v3);

    let mut bad_art = art_v2.clone();
    bad_art.sha256 = "0".repeat(64);
    let bad_dest = PathBuf::from("/stage/bad.AppImage");
    assert!(download_verified_artifact(&bad_art, &bad_dest, &fs, &http).is_err());
    assert!(!fs.exists(&staged_part_path(&bad_dest, &bad_art.sha256)));

    let mut bad_size = art_v2.clone();
    bad_size.size_bytes += 5;
    assert!(download_verified_artifact(&bad_size, &bad_dest, &fs, &http).is_err());
}

#[test]
fn system_http_transport_fetches_and_resumes_over_real_loopback_tcp() {
    let body = b"0123456789abcdefghijklmnopqrstuvwxyz".to_vec();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let served = body.clone();
    let server = thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req_buf = [0u8; 1024];
            let n = stream.read(&mut req_buf).unwrap();
            let req = String::from_utf8_lossy(&req_buf[..n]);
            if req.contains("GET /missing ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                continue;
            }
            if let Some(range_line) = req.lines().find(|l| l.starts_with("Range: bytes=")) {
                let start: usize = range_line
                    .trim_start_matches("Range: bytes=")
                    .trim_end_matches('-')
                    .parse()
                    .unwrap();
                let slice = &served[start..];
                let hdr = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\n\r\n",
                    served.len() - 1,
                    served.len(),
                    slice.len()
                );
                let _ = stream.write_all(hdr.as_bytes());
                let _ = stream.write_all(slice);
            } else {
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                    served.len()
                );
                let _ = stream.write_all(hdr.as_bytes());
                let _ = stream.write_all(&served);
            }
        }
    });

    let transport = SystemHttpTransport;
    let url = format!("http://{addr}/artifact.bin");
    let full = transport.get_bytes(&url).unwrap();
    assert_eq!(full, body);

    let resumed = transport.get_range(&url, 10).unwrap();
    assert!(resumed.resumed);
    assert_eq!(resumed.total_size, Some(body.len() as u64));
    assert_eq!(resumed.bytes, &body[10..]);

    let missing = format!("http://{addr}/missing");
    assert!(transport.get_bytes(&missing).is_err());

    assert!(
        transport
            .get_bytes("http://127.0.0.1.attacker.example/evil")
            .is_err()
    );
    server.join().unwrap();
}

#[test]
fn applies_atomic_swap_macos_bundle_rules_and_windows_detached_trampoline_rollback() {
    let policy = default_native_policy();
    let ok_sig = FakeSignatureVerifier { allow: true };

    // 1. Package-managed Linux DEB emits action without touching files.
    let fs = FakeFileSystem::default();
    let cmd = FakeCommandExecutor::default();
    let deb_req = ApplyRequest {
        origin: InstallOrigin::LinuxDeb,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("/usr/bin/oblikovati"),
        staged_path: PathBuf::from("/tmp/staged"),
        backup_path: PathBuf::from("/tmp/bak"),
        previous_msi_path: None,
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("/usr/bin/oblikovati-cli"),
    };
    assert!(matches!(
        apply_staged_update(&deb_req, &fs, &cmd, &ok_sig, &policy).unwrap(),
        ApplyOutcome::ManagedByPackageManager(_)
    ));

    // 2. Linux AppImage auto-rollback on post-swap smoke failure.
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
        previous_msi_path: None,
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("/opt/oblikovati.AppImage"),
    };
    assert!(matches!(
        apply_staged_update(&linux_req, &fs, &cmd, &ok_sig, &policy).unwrap(),
        ApplyOutcome::RolledBack { .. }
    ));
    assert_eq!(
        fs.read(PathBuf::from("/opt/oblikovati.AppImage").as_path())
            .unwrap(),
        b"v1-good"
    );

    // 3. Windows per-user & per-machine MSI detached trampoline + uninstall-before-reinstall rollback.
    let win_fs = FakeFileSystem::default();
    win_fs.put_file("C:\\Cache\\prev_v1.msi", b"msi-v1");
    let win_user_cmd = FakeCommandExecutor::default();
    win_user_cmd.push_ok(0, "", "");
    let win_user_req = ApplyRequest {
        origin: InstallOrigin::WindowsMsiPerUser,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("C:\\Programs\\Oblikovati"),
        staged_path: PathBuf::from("C:\\Temp\\v2.msi"),
        backup_path: PathBuf::from("C:\\Temp\\v1.msi"),
        previous_msi_path: Some(PathBuf::from("C:\\Cache\\prev_v1.msi")),
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from("C:\\Programs\\Oblikovati\\bin\\oblikovati-cli.exe"),
    };
    let user_out =
        apply_staged_update(&win_user_req, &win_fs, &win_user_cmd, &ok_sig, &policy).unwrap();
    let ApplyOutcome::DeferredRestart {
        trampoline_path, ..
    } = user_out
    else {
        panic!("expected DeferredRestart for Windows MSI");
    };
    assert_eq!(
        win_fs
            .read(PathBuf::from("C:\\Temp\\v1.msi").as_path())
            .unwrap(),
        b"msi-v1"
    );
    let script = String::from_utf8(win_fs.read(&trampoline_path).unwrap()).unwrap();
    assert!(script.contains("MSIINSTALLPERUSER=1"));
    assert!(script.contains("'/x'"));
    assert!(script.contains("'/i'"));
    assert!(
        !win_user_cmd.calls.lock().unwrap()[0].contains("-Verb RunAs"),
        "per-user MSI trampoline must not require UAC elevation"
    );

    let win_mach_cmd = FakeCommandExecutor::default();
    win_mach_cmd.push_ok(0, "", "");
    let mut win_mach_req = win_user_req.clone();
    win_mach_req.origin = InstallOrigin::WindowsMsiPerMachine;
    let mach_out =
        apply_staged_update(&win_mach_req, &win_fs, &win_mach_cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(mach_out, ApplyOutcome::DeferredRestart { .. }));
    assert!(
        win_mach_cmd.calls.lock().unwrap()[0].contains("-Verb RunAs"),
        "per-machine MSI trampoline must request RunAs elevation"
    );

    let rb_cmd = FakeCommandExecutor::default();
    rb_cmd.push_ok(0, "", "");
    rb_cmd.push_ok(0, "", "");
    rollback_from_backup(
        InstallOrigin::WindowsMsiPerUser,
        PathBuf::from("C:\\Temp\\v2.msi").as_path(),
        PathBuf::from("C:\\Temp\\v1.msi").as_path(),
        &win_fs,
        &rb_cmd,
    )
    .unwrap();
    let rb_calls = rb_cmd.calls.lock().unwrap();
    assert_eq!(rb_calls.len(), 2);
    assert!(rb_calls[0].contains("/x") && rb_calls[0].contains("v2.msi"));
    assert!(rb_calls[1].contains("/i") && rb_calls[1].contains("v1.msi"));

    // 4. macOS .app bundle swap: rejects flat .pkg & cross-volume, rolls back on verification failure.
    let mac_fs = FakeFileSystem::default();
    mac_fs.put_file("/Applications/Oblikovati.app", b"v1-app");
    mac_fs.put_file("/Applications/Oblikovati.Staged.app", b"v2-app");
    let bad_pkg_req = ApplyRequest {
        origin: InstallOrigin::MacOsAppBundle,
        channel: UpdateChannel::Stable,
        active_path: PathBuf::from("/Applications/Oblikovati.app"),
        staged_path: PathBuf::from("/Applications/oblikovati.pkg"),
        backup_path: PathBuf::from("/Applications/Oblikovati.Backup.app"),
        previous_msi_path: None,
        target_version: "0.0016900.2.0".into(),
        cli_verify_path: PathBuf::from(
            "/Applications/Oblikovati.app/Contents/MacOS/oblikovati-cli",
        ),
    };
    assert!(apply_staged_update(&bad_pkg_req, &mac_fs, &cmd, &ok_sig, &policy).is_err());

    let cross_vol_req = ApplyRequest {
        staged_path: PathBuf::from("/tmp/Oblikovati.Staged.app"),
        ..bad_pkg_req.clone()
    };
    assert!(apply_staged_update(&cross_vol_req, &mac_fs, &cmd, &ok_sig, &policy).is_err());

    let mac_fail_cmd = FakeCommandExecutor::default();
    mac_fail_cmd.push_ok(1, "", "launch failed");
    let mac_req = ApplyRequest {
        staged_path: PathBuf::from("/Applications/Oblikovati.Staged.app"),
        ..bad_pkg_req
    };
    let rolled = apply_staged_update(&mac_req, &mac_fs, &mac_fail_cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(rolled, ApplyOutcome::RolledBack { .. }));
    assert_eq!(mac_fs.read(&mac_req.active_path).unwrap(), b"v1-app");

    mac_fs.put_file("/Applications/Oblikovati.Staged.app", b"v2-app");
    let mac_ok_cmd = FakeCommandExecutor::default();
    mac_ok_cmd.push_ok(0, "0.0016900.2.0", "");
    let upgraded = apply_staged_update(&mac_req, &mac_fs, &mac_ok_cmd, &ok_sig, &policy).unwrap();
    assert!(matches!(upgraded, ApplyOutcome::Upgraded { .. }));
    rollback_from_backup(
        InstallOrigin::MacOsAppBundle,
        &mac_req.active_path,
        &mac_req.backup_path,
        &mac_fs,
        &mac_ok_cmd,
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

#[test]
fn update_service_stages_macos_app_bundles_handles_up_to_date_and_formats_errors() {
    let payload = b"macos-zip-bundle-v2";
    let mut manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    manifest.artifacts[0].platform = "macos".into();
    manifest.artifacts[0].arch = "aarch64".into();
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
    assert!(cmd.calls.lock().unwrap()[0].starts_with("ditto -x -k "));
    let saved = svc.status().clone();
    svc.restore_status(saved);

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
