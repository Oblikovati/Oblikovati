// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::release_config::ReleasedDependency;
use tempfile::TempDir;

const PRIMARY_SEED: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const SECONDARY_SEED: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const UNKNOWN_SEED: &str = "3333333333333333333333333333333333333333333333333333333333333333";

fn sample_manifest() -> UpdateManifest {
    UpdateManifest {
        format: UPDATE_MANIFEST_FORMAT,
        channel: Channel::Stable,
        product_version: "0.0016900.2.0".into(),
        published_at_unix: 1_796_680_000,
        application_commit: "a".repeat(40),
        minimum_from_version: Some("0.0016900.1.0".into()),
        api: ReleasedDependency {
            repository: "Oblikovati/Oblikovati.API".into(),
            version: "0.169.0".into(),
            revision: "b".repeat(40),
        },
        kernel: ReleasedDependency {
            repository: "Oblikovati/Martensite".into(),
            version: "0.18.2".into(),
            revision: "c".repeat(40),
        },
        release_notes_sha256: "d".repeat(64),
        artifacts: vec![UpdateArtifact {
            platform: "linux".into(),
            arch: "x86_64".into(),
            install_kind: "deb".into(),
            url: "https://downloads.oblikovati.org/oblikovati_0.0016900.2.0_amd64.deb".into(),
            size_bytes: 12_345_678,
            sha256: "e".repeat(64),
            product_version: None,
        }],
    }
}

fn default_policy() -> VerificationPolicy {
    VerificationPolicy {
        expected_channel: Channel::Stable,
        current_version: Some("0.0016900.1.0".into()),
        min_published_at_unix: 1_796_600_000,
        keys: PinnedKeys {
            primary_hex: public_key_hex(PRIMARY_SEED).unwrap(),
            secondary_hex: Some(public_key_hex(SECONDARY_SEED).unwrap()),
        },
    }
}

#[test]
fn signs_and_verifies_with_primary_and_rotated_secondary_keys() {
    let manifest = sample_manifest();
    let bytes = serde_json::to_vec_pretty(&manifest).unwrap();
    let policy = default_policy();

    let sig_primary = sign_manifest_bytes(&bytes, PRIMARY_SEED).unwrap();
    let verified = verify_manifest_bytes(&bytes, &sig_primary, &policy).unwrap();
    assert_eq!(verified.product_version, "0.0016900.2.0");

    let sig_secondary = sign_manifest_bytes(&bytes, SECONDARY_SEED).unwrap();
    verify_manifest_bytes(&bytes, &sig_secondary, &policy).unwrap();

    let dir = TempDir::new().unwrap();
    let m_path = dir.path().join("update-manifest.json");
    let s_path = dir.path().join("update-manifest.json.sig");
    fs::write(&m_path, &bytes).unwrap();
    sign_manifest_file(&m_path, PRIMARY_SEED, &s_path).unwrap();
    let loaded = verify_manifest_file(&m_path, &s_path, &policy).unwrap();
    assert_eq!(loaded.artifacts.len(), 1);
}

#[test]
fn rejects_tampered_bytes_wrong_channel_replay_downgrade_and_unknown_key() {
    let manifest = sample_manifest();
    let bytes = serde_json::to_vec_pretty(&manifest).unwrap();
    let sig = sign_manifest_bytes(&bytes, PRIMARY_SEED).unwrap();
    let policy = default_policy();

    // Tampered payload
    let mut tampered = bytes.clone();
    tampered[0] = b' ';
    assert!(verify_manifest_bytes(&tampered, &sig, &policy).is_err());

    // Unknown signing key
    let bad_sig = sign_manifest_bytes(&bytes, UNKNOWN_SEED).unwrap();
    assert!(verify_manifest_bytes(&bytes, &bad_sig, &policy).is_err());

    // Wrong channel
    let mut wrong_channel = policy.clone();
    wrong_channel.expected_channel = Channel::Nightly;
    assert!(verify_manifest_bytes(&bytes, &sig, &wrong_channel).is_err());

    // Anti-replay timestamp floor
    let mut replay = policy.clone();
    replay.min_published_at_unix = manifest.published_at_unix + 1;
    assert!(verify_manifest_bytes(&bytes, &sig, &replay).is_err());

    // Downgrade rejection
    let mut downgrade = policy.clone();
    downgrade.current_version = Some("0.0016900.3.0".into());
    assert!(verify_manifest_bytes(&bytes, &sig, &downgrade).is_err());

    // Below minimum_from_version
    let mut too_old = policy;
    too_old.current_version = Some("0.0016900.0.9".into());
    assert!(verify_manifest_bytes(&bytes, &sig, &too_old).is_err());
}

#[test]
fn rejects_malformed_manifest_structure_and_orders_nightly_before_stable() {
    assert_eq!(
        compare_product_versions("0.0016900.1.0-nightly.26120710", "0.0016900.1.0").unwrap(),
        Ordering::Less
    );
    assert_eq!(
        compare_product_versions("0.0016900.1.0", "0.0016900.1.0-nightly.26120710").unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        compare_product_versions(
            "0.0016900.1.0-nightly.26120710",
            "0.0016900.1.0-nightly.26120711"
        )
        .unwrap(),
        Ordering::Less
    );

    let mut bad = sample_manifest();
    bad.format = 99;
    assert!(validate_manifest_structure(&bad).is_err());

    let mut bad_url = sample_manifest();
    bad_url.artifacts[0].url = "ftp://evil.example/file".into();
    assert!(validate_manifest_structure(&bad_url).is_err());

    let mut empty_art = sample_manifest();
    empty_art.artifacts.clear();
    assert!(validate_manifest_structure(&empty_art).is_err());

    assert!(sign_manifest_bytes(b"{}", "not-hex").is_err());
}

#[test]
fn rejects_loopback_lookalike_http_urls_and_allows_exact_loopback() {
    for evil in [
        "http://127.0.0.1.attacker.example/payload.deb",
        "http://127.0.0.1@attacker.example/payload.deb",
        "http://[::1].attacker.example/payload.deb",
        "http://example.com/payload.deb",
    ] {
        let mut m = sample_manifest();
        m.artifacts[0].url = evil.into();
        assert!(
            validate_manifest_structure(&m).is_err(),
            "expected rejection for {evil}"
        );
    }
    for ok in [
        "https://downloads.oblikovati.org/oblikovati.deb",
        "http://127.0.0.1:8080/oblikovati.deb",
        "http://127.0.0.1/oblikovati.deb",
        "http://[::1]:8080/oblikovati.deb",
        "http://[::1]/oblikovati.deb",
    ] {
        let mut m = sample_manifest();
        m.artifacts[0].url = ok.into();
        assert!(
            validate_manifest_structure(&m).is_ok(),
            "expected acceptance for {ok}"
        );
    }
}
