// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration tests for `InstallOrigin`, manifest Ed25519 verification, and native signatures.
#![allow(unused_crate_dependencies)]

mod common;

use common::{
    FakeCommandExecutor, FakeFileSystem, PRIMARY_SEED, SECONDARY_SEED, UNKNOWN_SEED, default_keys,
    default_native_policy, sample_manifest, sign_bytes,
};
use oblikovati_updater::{
    InstallOrigin, ManifestPolicy, NativeSignatureVerifier, OriginProbe, OsSignatureVerifier,
    UpdateChannel, compare_versions, detect_install_origin, is_allowed_update_url,
    verify_signed_manifest,
};
use std::{cmp::Ordering, path::PathBuf};

#[test]
fn detects_all_ten_install_origins_and_emits_package_manager_actions() {
    let probe = |os: &str| OriginProbe {
        target_os: os.into(),
        exe_path: PathBuf::from("/usr/bin/oblikovati"),
        channel: UpdateChannel::Stable,
    };

    let fs = FakeFileSystem::default();
    fs.set_env("APPIMAGE", "/tmp/oblikovati.AppImage");
    let cmd = FakeCommandExecutor::default();
    assert_eq!(
        detect_install_origin(&probe("linux"), &fs, &cmd),
        InstallOrigin::LinuxAppImage
    );

    let fs = FakeFileSystem::default();
    fs.put_file(
        "/var/lib/dpkg/info/oblikovati.list",
        b"/usr/bin/oblikovati\n",
    );
    assert_eq!(
        detect_install_origin(&probe("linux"), &fs, &cmd),
        InstallOrigin::LinuxDeb
    );

    let fs = FakeFileSystem::default();
    let rpm_cmd = FakeCommandExecutor::default();
    rpm_cmd.push_ok(0, "oblikovati-0.0016900.1.0-1.x86_64\n", "");
    assert_eq!(
        detect_install_origin(&probe("linux"), &fs, &rpm_cmd),
        InstallOrigin::LinuxRpm
    );

    let fs = FakeFileSystem::default();
    fs.set_dir(
        "/var/lib/pacman/local",
        vec![PathBuf::from(
            "/var/lib/pacman/local/oblikovati-bin-0.0016900.1.0-1",
        )],
    );
    let no_rpm = FakeCommandExecutor::default();
    no_rpm.push_ok(1, "", "");
    assert_eq!(
        detect_install_origin(&probe("linux"), &fs, &no_rpm),
        InstallOrigin::LinuxPacmanAur
    );

    let empty_fs = FakeFileSystem::default();
    let no_rpm2 = FakeCommandExecutor::default();
    no_rpm2.push_ok(1, "", "");
    assert_eq!(
        detect_install_origin(&probe("linux"), &empty_fs, &no_rpm2),
        InstallOrigin::LinuxStandalone
    );

    let win_user = FakeCommandExecutor::default();
    win_user.push_ok(0, "DisplayName REG_SZ Oblikovati", "");
    assert_eq!(
        detect_install_origin(&probe("windows"), &empty_fs, &win_user),
        InstallOrigin::WindowsMsiPerUser
    );

    let win_mach = FakeCommandExecutor::default();
    win_mach.push_ok(1, "", "");
    win_mach.push_ok(0, "DisplayName REG_SZ Oblikovati", "");
    assert_eq!(
        detect_install_origin(&probe("windows"), &empty_fs, &win_mach),
        InstallOrigin::WindowsMsiPerMachine
    );

    let win_port = FakeCommandExecutor::default();
    assert_eq!(
        detect_install_origin(&probe("windows"), &empty_fs, &win_port),
        InstallOrigin::WindowsPortable
    );

    let mac_fs = FakeFileSystem::default();
    mac_fs.put_file("/opt/homebrew/Caskroom/oblikovati", b"");
    assert_eq!(
        detect_install_origin(&probe("macos"), &mac_fs, &cmd),
        InstallOrigin::MacOsHomebrewCask
    );
    assert_eq!(
        detect_install_origin(&probe("macos"), &empty_fs, &cmd),
        InstallOrigin::MacOsAppBundle
    );

    assert!(InstallOrigin::LinuxDeb.is_package_managed());
    assert!(InstallOrigin::LinuxRpm.is_package_managed());
    assert!(InstallOrigin::LinuxPacmanAur.is_package_managed());
    assert!(InstallOrigin::MacOsHomebrewCask.is_package_managed());
    assert!(!InstallOrigin::WindowsMsiPerUser.is_package_managed());
    assert_eq!(InstallOrigin::LinuxDeb.badge_label(), "APT (.deb) Package");
    assert!(
        InstallOrigin::LinuxDeb
            .package_manager_action(UpdateChannel::Stable)
            .unwrap()
            .command
            .contains("apt-get")
    );
    assert!(
        InstallOrigin::LinuxRpm
            .package_manager_action(UpdateChannel::Nightly)
            .unwrap()
            .command
            .contains("oblikovati-nightly")
    );
    assert!(
        InstallOrigin::LinuxPacmanAur
            .package_manager_action(UpdateChannel::Stable)
            .unwrap()
            .command
            .contains("oblikovati-bin")
    );
    assert!(
        InstallOrigin::MacOsHomebrewCask
            .package_manager_action(UpdateChannel::Stable)
            .unwrap()
            .command
            .contains("brew upgrade")
    );
    assert_eq!(
        UpdateChannel::parse("preview"),
        Some(UpdateChannel::Nightly)
    );
    assert_eq!(UpdateChannel::parse("unknown"), None);
}

#[test]
fn verifies_ed25519_manifests_with_key_rotation_and_rejects_attacks() {
    let payload = b"appimage-bytes";
    let manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    let bytes = serde_json::to_vec(&manifest).unwrap();
    let policy = ManifestPolicy {
        expected_channel: UpdateChannel::Stable,
        current_version: "0.0016900.1.0".into(),
        min_published_at_unix: 1_796_600_000,
        keys: default_keys(),
    };

    let primary_sig = sign_bytes(&bytes, &PRIMARY_SEED);
    let secondary_sig = sign_bytes(&bytes, &SECONDARY_SEED);
    assert_eq!(
        verify_signed_manifest(&bytes, &primary_sig, &policy).unwrap(),
        manifest
    );
    assert_eq!(
        verify_signed_manifest(&bytes, &secondary_sig, &policy).unwrap(),
        manifest
    );

    let bad_sig = sign_bytes(&bytes, &UNKNOWN_SEED);
    assert!(verify_signed_manifest(&bytes, &bad_sig, &policy).is_err());

    let mut tampered = bytes.clone();
    tampered[2] ^= 0xFF;
    assert!(verify_signed_manifest(&tampered, &primary_sig, &policy).is_err());

    let mut wrong_ch = policy.clone();
    wrong_ch.expected_channel = UpdateChannel::Nightly;
    assert!(verify_signed_manifest(&bytes, &primary_sig, &wrong_ch).is_err());

    let mut replay = policy.clone();
    replay.min_published_at_unix = manifest.published_at_unix + 10;
    assert!(verify_signed_manifest(&bytes, &primary_sig, &replay).is_err());

    let mut downgrade = policy.clone();
    downgrade.current_version = "0.0016900.3.0".into();
    assert!(verify_signed_manifest(&bytes, &primary_sig, &downgrade).is_err());

    let mut too_old = policy;
    too_old.current_version = "0.0016900.0.5".into();
    assert!(verify_signed_manifest(&bytes, &primary_sig, &too_old).is_err());

    assert_eq!(
        compare_versions("0.0016900.2.0-nightly.26120710", "0.0016900.2.0").unwrap(),
        Ordering::Less
    );
}

#[test]
fn verifies_native_windows_authenticode_and_macos_codesign() {
    let policy = default_native_policy();

    let win_cmd = FakeCommandExecutor::default();
    #[cfg(not(windows))]
    {
        win_cmd.push_ok(
            0,
            "Status=Valid\nSubject=CN=Oblikovati Project, O=Oblikovati\nTimestamp=True\n",
            "",
        );
        OsSignatureVerifier::new(&win_cmd)
            .verify(
                InstallOrigin::WindowsMsiPerUser,
                PathBuf::from("a.msi").as_path(),
                &policy,
            )
            .unwrap();
    }
    #[cfg(windows)]
    {
        // On Windows hosts, OsSignatureVerifier invokes native Win32 WinVerifyTrust directly.
        assert!(
            OsSignatureVerifier::new(&win_cmd)
                .verify(
                    InstallOrigin::WindowsMsiPerUser,
                    PathBuf::from("nonexistent-unsigned.msi").as_path(),
                    &policy,
                )
                .is_err()
        );
    }

    let bad_win = FakeCommandExecutor::default();
    bad_win.push_ok(
        0,
        "Status=HashMismatch\nSubject=CN=Evil\nTimestamp=False\n",
        "",
    );
    assert!(
        OsSignatureVerifier::new(&bad_win)
            .verify(
                InstallOrigin::WindowsMsiPerUser,
                PathBuf::from("a.msi").as_path(),
                &policy,
            )
            .is_err()
    );

    let mac_cmd = FakeCommandExecutor::default();
    mac_cmd.push_ok(0, "", "");
    mac_cmd.push_ok(
        0,
        "",
        "Identifier=org.oblikovati.app\nTeamIdentifier=OBKTEAM123\n",
    );
    OsSignatureVerifier::new(&mac_cmd)
        .verify(
            InstallOrigin::MacOsAppBundle,
            PathBuf::from("Oblikovati.app").as_path(),
            &policy,
        )
        .unwrap();

    let bad_mac = FakeCommandExecutor::default();
    bad_mac.push_ok(0, "", "");
    bad_mac.push_ok(0, "", "Identifier=org.evil.app\nTeamIdentifier=BADTEAM\n");
    assert!(
        OsSignatureVerifier::new(&bad_mac)
            .verify(
                InstallOrigin::MacOsAppBundle,
                PathBuf::from("Oblikovati.app").as_path(),
                &policy,
            )
            .is_err()
    );

    OsSignatureVerifier::new(&win_cmd)
        .verify(
            InstallOrigin::LinuxAppImage,
            PathBuf::from("a.AppImage").as_path(),
            &policy,
        )
        .unwrap();

    let unsigned_preview_policy = oblikovati_updater::NativeSignaturePolicy {
        windows_publisher_subject: String::new(),
        windows_cert_thumbprint: None,
        macos_team_id: String::new(),
        macos_bundle_id: "org.oblikovati.preview".into(),
    };
    let no_cmd = FakeCommandExecutor::default();
    OsSignatureVerifier::new(&no_cmd)
        .verify(
            InstallOrigin::WindowsMsiPerUser,
            PathBuf::from("preview.msi").as_path(),
            &unsigned_preview_policy,
        )
        .unwrap();
}

#[test]
fn rejects_url_prefix_bypass_and_allows_only_https_or_exact_loopback() {
    assert!(!is_allowed_update_url(
        "http://127.0.0.1.attacker.example/oblikovati.AppImage"
    ));
    assert!(!is_allowed_update_url(
        "http://127.0.0.1@attacker.example/oblikovati.AppImage"
    ));
    assert!(!is_allowed_update_url(
        "http://downloads.oblikovati.org/oblikovati.AppImage"
    ));
    assert!(!is_allowed_update_url("https://"));
    assert!(is_allowed_update_url(
        "https://downloads.oblikovati.org/releases/stable/update-manifest.json"
    ));
    assert!(is_allowed_update_url("http://127.0.0.1:8080/manifest.json"));
    assert!(is_allowed_update_url("http://127.0.0.1/manifest.json"));
    assert!(is_allowed_update_url("http://[::1]:8080/manifest.json"));
    assert!(is_allowed_update_url("http://[::1]/manifest.json"));

    let payload = b"payload";
    let mut manifest = sample_manifest("0.0016900.2.0", UpdateChannel::Stable, payload);
    manifest.artifacts[0].url = "http://127.0.0.1.attacker.example/evil.AppImage".into();
    let bytes = serde_json::to_vec(&manifest).unwrap();
    let sig = sign_bytes(&bytes, &PRIMARY_SEED);
    let policy = ManifestPolicy {
        expected_channel: UpdateChannel::Stable,
        current_version: "0.0016900.1.0".into(),
        min_published_at_unix: 1_796_600_000,
        keys: default_keys(),
    };
    assert!(verify_signed_manifest(&bytes, &sig, &policy).is_err());
}

#[cfg(not(windows))]
#[test]
fn authenticode_rejects_cn_substring_spoofing_and_wrong_thumbprint() {
    let mut policy = default_native_policy();
    let spoof_suffix = FakeCommandExecutor::default();
    spoof_suffix.push_ok(
        0,
        "Status=Valid\nSubject=CN=Oblikovati Project Evil, O=Evil\nTimestamp=True\n",
        "",
    );
    assert!(
        OsSignatureVerifier::new(&spoof_suffix)
            .verify(
                InstallOrigin::WindowsMsiPerUser,
                PathBuf::from("a.msi").as_path(),
                &policy,
            )
            .is_err()
    );

    let spoof_ou = FakeCommandExecutor::default();
    spoof_ou.push_ok(
        0,
        "Status=Valid\nSubject=CN=Attacker, OU=CN=Oblikovati Project\nTimestamp=True\n",
        "",
    );
    assert!(
        OsSignatureVerifier::new(&spoof_ou)
            .verify(
                InstallOrigin::WindowsMsiPerUser,
                PathBuf::from("a.msi").as_path(),
                &policy,
            )
            .is_err()
    );

    let fp = "a".repeat(40);
    policy.windows_cert_thumbprint = Some(fp.clone());
    let ok_fp = FakeCommandExecutor::default();
    ok_fp.push_ok(
        0,
        &format!(
            "Status=Valid\nSubject=CN=Oblikovati Project, O=Oblikovati\nThumbprint={}\nTimestamp=True\n",
            fp.to_uppercase()
        ),
        "",
    );
    OsSignatureVerifier::new(&ok_fp)
        .verify(
            InstallOrigin::WindowsMsiPerMachine,
            PathBuf::from("a.msi").as_path(),
            &policy,
        )
        .unwrap();

    let bad_fp = FakeCommandExecutor::default();
    bad_fp.push_ok(
        0,
        &format!(
            "Status=Valid\nSubject=CN=Oblikovati Project\nThumbprint={}\nTimestamp=True\n",
            "b".repeat(40)
        ),
        "",
    );
    assert!(
        OsSignatureVerifier::new(&bad_fp)
            .verify(
                InstallOrigin::WindowsMsiPerMachine,
                PathBuf::from("a.msi").as_path(),
                &policy,
            )
            .is_err()
    );
}

#[test]
fn updater_error_display_and_channel_identity_methods_are_non_empty() {
    use oblikovati_updater::UpdaterError;
    for err in [
        UpdaterError::InvalidManifest("m".into()),
        UpdaterError::SignatureFailed("s".into()),
        UpdaterError::PolicyViolation("p".into()),
        UpdaterError::Network("n".into()),
        UpdaterError::Integrity("i".into()),
        UpdaterError::NativeSignature("ns".into()),
        UpdaterError::Io("io".into()),
        UpdaterError::UpgradeFailed("u".into()),
        UpdaterError::RollbackFailed("r".into()),
    ] {
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(
        UpdateChannel::Stable.macos_bundle_id(),
        "org.oblikovati.app"
    );
    assert_eq!(
        UpdateChannel::Nightly.macos_bundle_id(),
        "org.oblikovati.preview"
    );
    assert_eq!(UpdateChannel::Stable.macos_app_name(), "Oblikovati.app");
    assert_eq!(
        UpdateChannel::Nightly.macos_app_name(),
        "Oblikovati Preview.app"
    );
    assert!(
        UpdateChannel::Nightly
            .default_manifest_url()
            .contains("/nightly/")
    );
    assert!(
        UpdateChannel::Nightly
            .default_signature_url()
            .contains("/nightly/")
    );

    // Per-platform artifact `product_version` prevents false upgrade loops when a sibling OS failed.
    let mut merged = sample_manifest(
        "0.0016900.2.0-nightly.26121018",
        UpdateChannel::Nightly,
        b"bin",
    );
    merged.artifacts[0].product_version = Some("0.0016900.2.0-nightly.26121018".into());
    merged.artifacts.push(oblikovati_updater::UpdateArtifact {
        platform: "windows".into(),
        arch: "x86_64".into(),
        install_kind: "msi".into(),
        url: "https://downloads.oblikovati.org/oblikovati-windows.msi".into(),
        size_bytes: 512,
        sha256: "e".repeat(64),
        product_version: Some("0.0016900.1.0-nightly.26121012".into()),
    });
    assert_eq!(
        oblikovati_updater::manifest_version_for_host(
            &merged,
            "linux",
            "x86_64",
            InstallOrigin::LinuxAppImage
        )
        .as_deref(),
        Some("0.0016900.2.0-nightly.26121018")
    );
    assert_eq!(
        oblikovati_updater::manifest_version_for_host(
            &merged,
            "windows",
            "x86_64",
            InstallOrigin::WindowsMsiPerUser
        )
        .as_deref(),
        Some("0.0016900.1.0-nightly.26121012")
    );
    assert_eq!(
        oblikovati_updater::manifest_version_for_host(
            &merged,
            "macos",
            "aarch64",
            InstallOrigin::MacOsAppBundle
        ),
        None
    );
}
