// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic tests for `oblikovati-cli update <status|check|download|apply|rollback>` (`#4315`).

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signer, SigningKey};
use oblikovati_cli::{
    resolve_feed_urls, resolve_native_sig_policy, run, run_update_with_executor,
    updater::{CommandExecutor, CommandOutput, UpdateChannel, UpdaterError},
};
use oblikovati_storage::NativePackageReader;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    net::TcpListener,
    sync::Mutex,
    thread,
};
use tempfile::TempDir;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

struct FakeUpdateExecutor {
    calls: Mutex<Vec<String>>,
    exit_status: i32,
}

impl FakeUpdateExecutor {
    fn new(exit_status: i32) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            exit_status,
        }
    }
}

impl CommandExecutor for FakeUpdateExecutor {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("{program} {}", args.join(" ")));
        Ok(CommandOutput {
            status: self.exit_status,
            stdout: String::new(),
            stderr: if self.exit_status == 0 {
                String::new()
            } else {
                "polkit dismissed".into()
            },
        })
    }
}

fn multi_platform_manifest(host_url: &str, payload: &[u8]) -> (String, String, String) {
    let seed = [0x42u8; 32];
    let key = SigningKey::from_bytes(&seed);
    let pub_hex: String = key
        .verifying_key()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let sha = format!("{:x}", Sha256::digest(payload));
    let manifest = serde_json::json!({
        "format": 1,
        "channel": "stable",
        "product_version": "0.0016900.2.0",
        "published_at_unix": 1796700000u64,
        "application_commit": "a".repeat(40),
        "minimum_from_version": "0.0016900.1.0",
        "api": {"repository": "Oblikovati/Oblikovati.API", "version": "0.169.0", "revision": "b".repeat(40)},
        "kernel": {"repository": "Oblikovati/Martensite", "version": "0.18.2", "revision": "c".repeat(40)},
        "release_notes_sha256": "d".repeat(64),
        "artifacts": [
            {
                "platform": "other-os",
                "arch": "other-arch",
                "install_kind": "msi",
                "url": "https://downloads.oblikovati.org/wrong-platform.msi",
                "size_bytes": 4u64,
                "sha256": format!("{:x}", Sha256::digest(b"evil"))
            },
            {
                "platform": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
                "install_kind": "appimage",
                "url": host_url,
                "size_bytes": payload.len() as u64,
                "sha256": sha
            }
        ]
    })
    .to_string();
    let sig = BASE64.encode(key.sign(manifest.as_bytes()).to_bytes());
    (manifest, sig, pub_hex)
}

#[test]
fn update_status_check_download_host_match_pkexec_and_rollback() {
    let dir = TempDir::new().unwrap();
    let payload = b"#!/bin/sh\necho 0.0016900.2.0\n";
    let (manifest, sig, pub_hex) = multi_platform_manifest(
        "https://downloads.oblikovati.org/oblikovati.AppImage",
        payload,
    );
    let m_path = dir.path().join("update-manifest.json");
    let s_path = dir.path().join("update-manifest.json.sig");
    let a_path = dir.path().join("payload.bin");
    fs::write(&m_path, &manifest).unwrap();
    fs::write(&s_path, &sig).unwrap();
    fs::write(&a_path, payload).unwrap();

    // 0. Compiled-in default feed URLs and channel-derived native sig policy (no OBKTEAM000).
    let (stable_url, _) = resolve_feed_urls(UpdateChannel::Stable, None, None);
    let (nightly_url, _) = resolve_feed_urls(UpdateChannel::Nightly, None, None);
    assert_eq!(
        stable_url,
        "https://downloads.oblikovati.org/releases/stable/update-manifest.json"
    );
    assert_eq!(
        nightly_url,
        "https://downloads.oblikovati.org/releases/nightly/update-manifest.json"
    );
    let stable_pol = resolve_native_sig_policy(UpdateChannel::Stable);
    let nightly_pol = resolve_native_sig_policy(UpdateChannel::Nightly);
    assert_eq!(stable_pol.macos_bundle_id, "org.oblikovati.app");
    assert_eq!(nightly_pol.macos_bundle_id, "org.oblikovati.preview");
    assert_ne!(stable_pol.macos_team_id, "OBKTEAM000");

    let mut reader = NativePackageReader;

    // 1. status (--json and plain)
    let mut out = Vec::new();
    run(
        &args(&["update", "status", "--json", "--origin", "linux_deb"]),
        &mut reader,
        &mut out,
    )
    .unwrap();
    let status_text = String::from_utf8(out).unwrap();
    assert!(status_text.contains("APT (.deb) Package"));
    assert!(status_text.contains("downloads.oblikovati.org/releases/stable/update-manifest.json"));

    let mut plain = Vec::new();
    run(
        &args(&["update", "status", "--origin", "linux_standalone"]),
        &mut reader,
        &mut plain,
    )
    .unwrap();
    assert!(
        String::from_utf8(plain)
            .unwrap()
            .contains("Linux Standalone")
    );

    // 2. check (--json)
    let mut chk = Vec::new();
    run(
        &args(&[
            "update",
            "check",
            "--json",
            "--manifest-file",
            &m_path.to_string_lossy(),
            "--sig-file",
            &s_path.to_string_lossy(),
            "--pubkey",
            &pub_hex,
            "--current-version",
            "0.0016900.1.0",
        ]),
        &mut reader,
        &mut chk,
    )
    .unwrap();
    assert!(
        String::from_utf8(chk)
            .unwrap()
            .contains("\"update_available\":true")
    );

    // 3. download matches host (OS, ARCH), skipping first wrong-platform artifact
    let dest = dir.path().join("staged.AppImage");
    let mut dl = Vec::new();
    run(
        &args(&[
            "update",
            "download",
            "--manifest-file",
            &m_path.to_string_lossy(),
            "--sig-file",
            &s_path.to_string_lossy(),
            "--pubkey",
            &pub_hex,
            "--current-version",
            "0.0016900.1.0",
            "--artifact-file",
            &a_path.to_string_lossy(),
            "--dest-file",
            &dest.to_string_lossy(),
        ]),
        &mut reader,
        &mut dl,
    )
    .unwrap();
    assert_eq!(fs::read(&dest).unwrap(), payload);

    // Non-matching platform is rejected cleanly instead of falling back to artifacts.first()
    assert!(
        run(
            &args(&[
                "update",
                "download",
                "--manifest-file",
                &m_path.to_string_lossy(),
                "--sig-file",
                &s_path.to_string_lossy(),
                "--pubkey",
                &pub_hex,
                "--current-version",
                "0.0016900.1.0",
                "--platform",
                "freebsd",
                "--arch",
                "riscv64",
                "--artifact-file",
                &a_path.to_string_lossy(),
                "--dest-file",
                &dest.to_string_lossy(),
            ]),
            &mut reader,
            &mut Vec::new(),
        )
        .is_err()
    );

    // 4. apply under package-managed origin prints manual command by default, executes pkexec with --privileged-pkg
    let mut pm = Vec::new();
    let noop_exec = FakeUpdateExecutor::new(0);
    run_update_with_executor(
        &args(&["apply", "--origin", "linux_deb"]),
        &noop_exec,
        &mut pm,
    )
    .unwrap();
    assert!(String::from_utf8(pm).unwrap().contains("sudo apt-get"));
    assert!(noop_exec.calls.lock().unwrap().is_empty());

    let mut priv_pm = Vec::new();
    let pkexec_ok = FakeUpdateExecutor::new(0);
    run_update_with_executor(
        &args(&["apply", "--origin", "linux_rpm", "--privileged-pkg"]),
        &pkexec_ok,
        &mut priv_pm,
    )
    .unwrap();
    assert_eq!(
        pkexec_ok.calls.lock().unwrap().as_slice(),
        &["pkexec dnf upgrade -y oblikovati"]
    );
    assert!(String::from_utf8(priv_pm).unwrap().contains("pkexec dnf"));

    let pkexec_fail = FakeUpdateExecutor::new(126);
    assert!(
        run_update_with_executor(
            &args(&["apply", "--origin", "linux_deb", "--privileged-pkg"]),
            &pkexec_fail,
            &mut Vec::new(),
        )
        .is_err()
    );

    // 5. apply standalone without --yes is rejected
    assert!(
        run(
            &args(&["update", "apply", "--origin", "linux_standalone"]),
            &mut reader,
            &mut Vec::new()
        )
        .is_err()
    );

    // 6. rollback standalone restores backup cleanly
    let active = dir.path().join("active.bin");
    let backup = dir.path().join("active.bin.bak");
    fs::write(&active, b"v2").unwrap();
    fs::write(&backup, b"v1").unwrap();
    let mut rb = Vec::new();
    run(
        &args(&[
            "update",
            "rollback",
            "--origin",
            "linux_standalone",
            "--active",
            &active.to_string_lossy(),
            "--backup",
            &backup.to_string_lossy(),
        ]),
        &mut reader,
        &mut rb,
    )
    .unwrap();
    assert_eq!(fs::read(&active).unwrap(), b"v1");

    assert!(run(&args(&["update"]), &mut reader, &mut Vec::new()).is_err());
    assert!(run(&args(&["update", "bogus"]), &mut reader, &mut Vec::new()).is_err());
}

#[test]
fn update_check_and_download_use_system_http_transport_over_loopback() {
    let dir = TempDir::new().unwrap();
    let payload = b"loopback-downloaded-appimage-v2".to_vec();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let artifact_url = format!("http://{addr}/oblikovati.AppImage");
    let manifest_url = format!("http://{addr}/update-manifest.json");
    let (manifest, sig, pub_hex) = multi_platform_manifest(&artifact_url, &payload);

    let m_body = manifest.into_bytes();
    let s_body = sig.into_bytes();
    let a_body = payload.clone();
    let server = thread::spawn(move || {
        for _ in 0..5 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = stream.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]);
            let body = if req.contains("GET /update-manifest.json.sig ") {
                &s_body
            } else if req.contains("GET /update-manifest.json ") {
                &m_body
            } else {
                &a_body
            };
            let hdr = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(body);
        }
    });

    let mut reader = NativePackageReader;
    let mut chk = Vec::new();
    run(
        &args(&[
            "update",
            "check",
            "--manifest-url",
            &manifest_url,
            "--pubkey",
            &pub_hex,
            "--current-version",
            "0.0016900.1.0",
        ]),
        &mut reader,
        &mut chk,
    )
    .unwrap();
    assert!(
        String::from_utf8(chk)
            .unwrap()
            .contains("available: 0.0016900.2.0")
    );

    let dest = dir.path().join("downloaded.AppImage");
    let mut dl = Vec::new();
    run(
        &args(&[
            "update",
            "download",
            "--manifest-url",
            &manifest_url,
            "--pubkey",
            &pub_hex,
            "--current-version",
            "0.0016900.1.0",
            "--dest-file",
            &dest.to_string_lossy(),
        ]),
        &mut reader,
        &mut dl,
    )
    .unwrap();
    assert_eq!(fs::read(&dest).unwrap(), payload);
    server.join().unwrap();
}
