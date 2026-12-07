// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic tests for `oblikovati-cli update <status|check|download|apply|rollback>` (`#4315`).

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signer, SigningKey};
use oblikovati_cli::run;
use oblikovati_storage::NativePackageReader;
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs};
use tempfile::TempDir;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

fn signed_fixture(dir: &TempDir, payload: &[u8]) -> (String, String, String, String) {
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
        "artifacts": [{
            "platform": "linux",
            "arch": "x86_64",
            "install_kind": "appimage",
            "url": "https://downloads.oblikovati.org/oblikovati.AppImage",
            "size_bytes": payload.len() as u64,
            "sha256": sha
        }]
    })
    .to_string();
    let sig = BASE64.encode(key.sign(manifest.as_bytes()).to_bytes());
    let m_path = dir.path().join("update-manifest.json");
    let s_path = dir.path().join("update-manifest.json.sig");
    let a_path = dir.path().join("payload.bin");
    fs::write(&m_path, manifest).unwrap();
    fs::write(&s_path, sig).unwrap();
    fs::write(&a_path, payload).unwrap();
    (
        m_path.to_string_lossy().into_owned(),
        s_path.to_string_lossy().into_owned(),
        a_path.to_string_lossy().into_owned(),
        pub_hex,
    )
}

#[test]
fn update_status_check_download_package_manager_apply_and_rollback() {
    let dir = TempDir::new().unwrap();
    let payload = b"#!/bin/sh\necho 0.0016900.2.0\n";
    let (m_path, s_path, a_path, pub_hex) = signed_fixture(&dir, payload);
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
    assert!(status_text.contains("apt-get"));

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

    // 2. check (--json and plain)
    let mut chk = Vec::new();
    run(
        &args(&[
            "update",
            "check",
            "--json",
            "--manifest-file",
            &m_path,
            "--sig-file",
            &s_path,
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

    // 3. download
    let dest = dir.path().join("staged.AppImage");
    let mut dl = Vec::new();
    run(
        &args(&[
            "update",
            "download",
            "--manifest-file",
            &m_path,
            "--sig-file",
            &s_path,
            "--pubkey",
            &pub_hex,
            "--current-version",
            "0.0016900.1.0",
            "--artifact-file",
            &a_path,
            "--dest-file",
            &dest.to_string_lossy(),
        ]),
        &mut reader,
        &mut dl,
    )
    .unwrap();
    assert_eq!(fs::read(&dest).unwrap(), payload);

    // 4. apply under package-managed origin prints native command (standard & --privileged-pkg)
    let mut pm = Vec::new();
    run(
        &args(&["update", "apply", "--origin", "linux_deb"]),
        &mut reader,
        &mut pm,
    )
    .unwrap();
    assert!(String::from_utf8(pm).unwrap().contains("sudo apt-get"));

    let mut priv_pm = Vec::new();
    run(
        &args(&[
            "update",
            "apply",
            "--origin",
            "linux_rpm",
            "--privileged-pkg",
        ]),
        &mut reader,
        &mut priv_pm,
    )
    .unwrap();
    assert!(String::from_utf8(priv_pm).unwrap().contains("pkexec dnf"));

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
