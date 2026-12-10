// SPDX-License-Identifier: GPL-2.0-only
//! Ed25519-signed `update-manifest.json` schema, key rotation, and anti-downgrade validation.

use crate::{
    channel::Channel,
    platform::validate_version,
    process::BuildResult,
    release_config::{ReleasedDependency, hex_digest},
    tree::{read_text, write_text},
};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, fs, path::Path};

pub(crate) const UPDATE_MANIFEST_FORMAT: u32 = 1;

/// Per-platform downloadable artifact entry inside `update-manifest.json`.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UpdateArtifact {
    pub(crate) platform: String,
    pub(crate) arch: String,
    pub(crate) install_kind: String,
    pub(crate) url: String,
    pub(crate) size_bytes: u64,
    pub(crate) sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) product_version: Option<String>,
}

/// Deterministic schema for `update-manifest.json` signed with detached Ed25519.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UpdateManifest {
    pub(crate) format: u32,
    pub(crate) channel: Channel,
    pub(crate) product_version: String,
    pub(crate) published_at_unix: u64,
    pub(crate) application_commit: String,
    pub(crate) minimum_from_version: Option<String>,
    pub(crate) api: ReleasedDependency,
    pub(crate) kernel: ReleasedDependency,
    pub(crate) release_notes_sha256: String,
    pub(crate) artifacts: Vec<UpdateArtifact>,
}

/// Primary + optional secondary pinned Ed25519 verifying keys for seamless rotation.
#[derive(Clone, Debug)]
pub(crate) struct PinnedKeys {
    pub(crate) primary_hex: String,
    pub(crate) secondary_hex: Option<String>,
}

/// Verification policy enforced against a signed `update-manifest.json`.
#[derive(Clone, Debug)]
pub(crate) struct VerificationPolicy {
    pub(crate) expected_channel: Channel,
    pub(crate) current_version: Option<String>,
    pub(crate) min_published_at_unix: u64,
    pub(crate) keys: PinnedKeys,
}

/// Sign raw manifest bytes with a 32-byte hex Ed25519 seed, returning a Base64 signature.
pub(crate) fn sign_manifest_bytes(bytes: &[u8], seed_hex: &str) -> BuildResult<String> {
    let seed = decode_hex_32(seed_hex, "signing key seed")?;
    let key = SigningKey::from_bytes(&seed);
    let sig = key.sign(bytes);
    Ok(BASE64.encode(sig.to_bytes()))
}

/// Derive the 64-char hex Ed25519 public key from a 32-byte hex seed.
pub(crate) fn public_key_hex(seed_hex: &str) -> BuildResult<String> {
    let seed = decode_hex_32(seed_hex, "signing key seed")?;
    let key = SigningKey::from_bytes(&seed);
    Ok(encode_hex(key.verifying_key().as_bytes()))
}

/// Sign a manifest file on disk and write its Base64 detached signature.
pub(crate) fn sign_manifest_file(
    manifest_path: &Path,
    seed_hex: &str,
    sig_out: &Path,
) -> BuildResult<()> {
    let bytes = read_bytes(manifest_path)?;
    let parsed: UpdateManifest = serde_json::from_slice(&bytes).map_err(|err| {
        format!(
            "{}: invalid update manifest JSON: {err}",
            manifest_path.display()
        )
    })?;
    validate_manifest_structure(&parsed)?;
    let sig = sign_manifest_bytes(&bytes, seed_hex)?;
    write_text(sig_out, &(sig + "\n"))
}

/// Verify a manifest file against a detached signature and verification policy.
pub(crate) fn verify_manifest_file(
    manifest_path: &Path,
    sig_path: &Path,
    policy: &VerificationPolicy,
) -> BuildResult<UpdateManifest> {
    let bytes = read_bytes(manifest_path)?;
    let sig = read_text(sig_path)?;
    verify_manifest_bytes(&bytes, sig.trim(), policy)
}

/// Verify raw manifest bytes, detached Base64 signature, key rotation, and downgrade rules.
pub(crate) fn verify_manifest_bytes(
    bytes: &[u8],
    sig_b64: &str,
    policy: &VerificationPolicy,
) -> BuildResult<UpdateManifest> {
    verify_detached_signature(bytes, sig_b64, &policy.keys)?;
    let manifest: UpdateManifest =
        serde_json::from_slice(bytes).map_err(|err| format!("update manifest JSON: {err}"))?;
    validate_manifest_structure(&manifest)?;
    enforce_policy(&manifest, policy)?;
    Ok(manifest)
}

fn verify_detached_signature(bytes: &[u8], sig_b64: &str, keys: &PinnedKeys) -> BuildResult<()> {
    let raw_sig = BASE64
        .decode(sig_b64.trim())
        .map_err(|err| format!("manifest signature: invalid base64: {err}"))?;
    let sig = Signature::from_slice(&raw_sig)
        .map_err(|err| format!("manifest signature: expected 64-byte Ed25519 signature: {err}"))?;
    if verify_with_hex_key(bytes, &sig, &keys.primary_hex)? {
        return Ok(());
    }
    if let Some(secondary) = &keys.secondary_hex
        && verify_with_hex_key(bytes, &sig, secondary)?
    {
        return Ok(());
    }
    Err("manifest signature: verification failed against all pinned Ed25519 public keys".into())
}

fn verify_with_hex_key(bytes: &[u8], sig: &Signature, pub_hex: &str) -> BuildResult<bool> {
    let raw = decode_hex_32(pub_hex, "pinned public key")?;
    let key = VerifyingKey::from_bytes(&raw)
        .map_err(|err| format!("pinned public key: invalid Ed25519 point: {err}"))?;
    Ok(key.verify(bytes, sig).is_ok())
}

fn validate_manifest_structure(manifest: &UpdateManifest) -> BuildResult<()> {
    if manifest.format != UPDATE_MANIFEST_FORMAT {
        return Err(format!(
            "update manifest format {}: expected {UPDATE_MANIFEST_FORMAT}",
            manifest.format
        ));
    }
    validate_version(&manifest.product_version)?;
    if Channel::from_version(&manifest.product_version) != manifest.channel {
        return Err(format!(
            "product_version {:?}: does not match manifest channel {:?}",
            manifest.product_version,
            manifest.channel.as_str()
        ));
    }
    validate_hashes(manifest)?;
    validate_artifacts(&manifest.artifacts)
}

fn validate_hashes(manifest: &UpdateManifest) -> BuildResult<()> {
    if !hex_digest(&manifest.application_commit, 40) {
        return Err(format!(
            "application_commit {:?}: expected 40-char lowercase hex SHA",
            manifest.application_commit
        ));
    }
    if !hex_digest(&manifest.release_notes_sha256, 64) {
        return Err(format!(
            "release_notes_sha256 {:?}: expected 64-char lowercase hex SHA-256",
            manifest.release_notes_sha256
        ));
    }
    if let Some(min_ver) = &manifest.minimum_from_version {
        validate_version(min_ver)?;
    }
    Ok(())
}

fn validate_artifacts(artifacts: &[UpdateArtifact]) -> BuildResult<()> {
    if artifacts.is_empty() {
        return Err("update manifest artifacts: expected at least one platform entry".into());
    }
    for art in artifacts {
        validate_artifact(art)?;
    }
    Ok(())
}

fn is_allowed_artifact_url(url: &str) -> bool {
    url.starts_with("https://")
        || url.starts_with("http://127.0.0.1:")
        || url.starts_with("http://127.0.0.1/")
        || url.starts_with("http://[::1]:")
        || url.starts_with("http://[::1]/")
}

fn validate_artifact(art: &UpdateArtifact) -> BuildResult<()> {
    if !is_allowed_artifact_url(&art.url) {
        return Err(format!(
            "artifact url {:?}: expected https:// or loopback http:// URL",
            art.url
        ));
    }
    if art.size_bytes == 0 {
        return Err(format!("artifact {:?}: expected size_bytes > 0", art.url));
    }
    if !hex_digest(&art.sha256, 64) {
        return Err(format!(
            "artifact sha256 {:?}: expected 64-char lowercase hex SHA-256",
            art.sha256
        ));
    }
    if let Some(version) = &art.product_version {
        validate_version(version)?;
    }
    Ok(())
}

fn enforce_policy(manifest: &UpdateManifest, policy: &VerificationPolicy) -> BuildResult<()> {
    if manifest.channel != policy.expected_channel {
        return Err(format!(
            "manifest channel {:?}: expected {:?}",
            manifest.channel.as_str(),
            policy.expected_channel.as_str()
        ));
    }
    if manifest.published_at_unix < policy.min_published_at_unix {
        return Err(format!(
            "published_at_unix {}: older than anti-replay floor {}",
            manifest.published_at_unix, policy.min_published_at_unix
        ));
    }
    enforce_version_order(manifest, policy.current_version.as_deref())
}

fn enforce_version_order(manifest: &UpdateManifest, current: Option<&str>) -> BuildResult<()> {
    let Some(cur) = current else {
        return Ok(());
    };
    if compare_product_versions(&manifest.product_version, cur)? == Ordering::Less {
        return Err(format!(
            "product_version {:?}: downgrade from {:?} is rejected",
            manifest.product_version, cur
        ));
    }
    if let Some(min_from) = &manifest.minimum_from_version
        && compare_product_versions(cur, min_from)? == Ordering::Less
    {
        return Err(format!(
            "current version {:?}: older than minimum_from_version {:?}",
            cur, min_from
        ));
    }
    Ok(())
}

/// Compare two four-field Oblikovati product versions (`MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]`).
pub(crate) fn compare_product_versions(a: &str, b: &str) -> BuildResult<Ordering> {
    let (a_nums, a_nightly) = parse_version_tuple(a)?;
    let (b_nums, b_nightly) = parse_version_tuple(b)?;
    match a_nums.cmp(&b_nums) {
        Ordering::Equal => Ok(compare_nightly_suffix(a_nightly, b_nightly)),
        other => Ok(other),
    }
}

fn compare_nightly_suffix(a: Option<u64>, b: Option<u64>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => x.cmp(&y),
    }
}

fn parse_version_tuple(version: &str) -> BuildResult<([u64; 4], Option<u64>)> {
    validate_version(version)?;
    let (base, suffix) = match version.split_once("-nightly.") {
        Some((head, stamp)) => (head, Some(parse_u64(stamp, version)?)),
        None => (version, None),
    };
    let mut parts = [0u64; 4];
    for (slot, part) in parts.iter_mut().zip(base.split('.')) {
        *slot = parse_u64(part, version)?;
    }
    Ok((parts, suffix))
}

fn parse_u64(segment: &str, version: &str) -> BuildResult<u64> {
    segment
        .parse::<u64>()
        .map_err(|err| format!("version {version:?}: invalid integer {segment:?}: {err}"))
}

fn decode_hex_32(hex: &str, label: &str) -> BuildResult<[u8; 32]> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{label}: expected 64 hex characters"));
    }
    let mut out = [0u8; 32];
    for (idx, chunk) in trimmed.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair = std::str::from_utf8(chunk).unwrap_or("00");
        out[idx] = u8::from_str_radix(pair, 16)
            .map_err(|err| format!("{label}: invalid hex byte {pair:?}: {err}"))?;
    }
    Ok(out)
}

fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn read_bytes(path: &Path) -> BuildResult<Vec<u8>> {
    fs::read(path).map_err(|err| format!("{}: {err}", path.display()))
}

#[cfg(test)]
#[path = "update_manifest_tests.rs"]
mod tests;
