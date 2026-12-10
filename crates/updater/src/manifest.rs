// SPDX-License-Identifier: GPL-2.0-only
//! Layer-1 Ed25519 manifest signature verification, key rotation, and anti-downgrade checks.

use crate::{error::UpdaterError, origin::UpdateChannel};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

pub const UPDATE_MANIFEST_FORMAT: u32 = 1;

/// Pinned upstream dependency record in `update-manifest.json`.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedDep {
    pub repository: String,
    pub version: String,
    pub revision: String,
}

/// Per-platform artifact descriptor inside `update-manifest.json`.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateArtifact {
    pub platform: String,
    pub arch: String,
    pub install_kind: String,
    pub url: String,
    pub size_bytes: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_version: Option<String>,
}

/// Signed release update feed manifest (schema v1).
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateManifest {
    pub format: u32,
    pub channel: UpdateChannel,
    pub product_version: String,
    pub published_at_unix: u64,
    pub application_commit: String,
    pub minimum_from_version: Option<String>,
    pub api: PinnedDep,
    pub kernel: PinnedDep,
    pub release_notes_sha256: String,
    pub artifacts: Vec<UpdateArtifact>,
}

/// Primary + optional secondary pinned Ed25519 public keys (64-char hex each).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PinnedKeys {
    pub primary_hex: String,
    pub secondary_hex: Option<String>,
}

/// Policy enforced when validating a fetched `update-manifest.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestPolicy {
    pub expected_channel: UpdateChannel,
    pub current_version: String,
    pub min_published_at_unix: u64,
    pub keys: PinnedKeys,
}

/// Verify detached Ed25519 signature, schema integrity, channel, anti-replay, and monotonicity.
pub fn verify_signed_manifest(
    manifest_bytes: &[u8],
    sig_b64: &str,
    policy: &ManifestPolicy,
) -> Result<UpdateManifest, UpdaterError> {
    verify_signature(manifest_bytes, sig_b64, &policy.keys)?;
    let manifest: UpdateManifest = serde_json::from_slice(manifest_bytes)
        .map_err(|e| UpdaterError::InvalidManifest(format!("JSON decode failed: {e}")))?;
    validate_structure(&manifest)?;
    enforce_policy(&manifest, policy)?;
    Ok(manifest)
}

fn verify_signature(bytes: &[u8], sig_b64: &str, keys: &PinnedKeys) -> Result<(), UpdaterError> {
    let raw = BASE64
        .decode(sig_b64.trim())
        .map_err(|e| UpdaterError::SignatureFailed(format!("invalid base64: {e}")))?;
    let sig = Signature::from_slice(&raw)
        .map_err(|e| UpdaterError::SignatureFailed(format!("expected 64-byte Ed25519 sig: {e}")))?;
    if check_key(bytes, &sig, &keys.primary_hex)? {
        return Ok(());
    }
    if let Some(sec) = &keys.secondary_hex
        && check_key(bytes, &sig, sec)?
    {
        return Ok(());
    }
    Err(UpdaterError::SignatureFailed(
        "signature did not verify against any pinned Ed25519 release key".into(),
    ))
}

fn check_key(bytes: &[u8], sig: &Signature, hex: &str) -> Result<bool, UpdaterError> {
    let raw = decode_hex_32(hex)?;
    let key = VerifyingKey::from_bytes(&raw)
        .map_err(|e| UpdaterError::SignatureFailed(format!("invalid Ed25519 pubkey: {e}")))?;
    Ok(key.verify(bytes, sig).is_ok())
}

/// Check that an update URL uses `https://` or an exact loopback `http://` prefix.
///
/// Rejects look-alike hostnames such as `http://127.0.0.1.attacker.example/...`.
pub fn is_allowed_update_url(url: &str) -> bool {
    if let Some(rest) = url.strip_prefix("https://") {
        return !rest.is_empty() && !rest.starts_with('/');
    }
    url.starts_with("http://127.0.0.1:")
        || url.starts_with("http://127.0.0.1/")
        || url.starts_with("http://[::1]:")
        || url.starts_with("http://[::1]/")
}

fn validate_structure(manifest: &UpdateManifest) -> Result<(), UpdaterError> {
    if manifest.format != UPDATE_MANIFEST_FORMAT {
        return Err(UpdaterError::InvalidManifest(format!(
            "format {}: expected {UPDATE_MANIFEST_FORMAT}",
            manifest.format
        )));
    }
    parse_version(&manifest.product_version)?;
    require_hex(&manifest.application_commit, 40, "application_commit")?;
    require_hex(&manifest.release_notes_sha256, 64, "release_notes_sha256")?;
    validate_artifacts(&manifest.artifacts)
}

fn require_hex(value: &str, len: usize, field: &str) -> Result<(), UpdaterError> {
    if is_hex(value, len) {
        return Ok(());
    }
    Err(UpdaterError::InvalidManifest(format!(
        "{field} {value:?}: expected {len}-char lowercase hex"
    )))
}

fn validate_artifacts(artifacts: &[UpdateArtifact]) -> Result<(), UpdaterError> {
    if artifacts.is_empty() {
        return Err(UpdaterError::InvalidManifest(
            "artifacts: expected at least one platform entry".into(),
        ));
    }
    for art in artifacts {
        validate_artifact(art)?;
    }
    Ok(())
}

fn validate_artifact(art: &UpdateArtifact) -> Result<(), UpdaterError> {
    if !is_allowed_update_url(&art.url) {
        return Err(UpdaterError::InvalidManifest(format!(
            "url {:?}: expected https:// or loopback http://",
            art.url
        )));
    }
    if art.size_bytes == 0 || !is_hex(&art.sha256, 64) {
        return Err(UpdaterError::InvalidManifest(format!(
            "artifact {:?}: expected size > 0 and 64-char sha256",
            art.url
        )));
    }
    if let Some(version) = &art.product_version {
        parse_version(version)?;
    }
    Ok(())
}

fn enforce_policy(manifest: &UpdateManifest, policy: &ManifestPolicy) -> Result<(), UpdaterError> {
    if manifest.channel != policy.expected_channel {
        return Err(UpdaterError::PolicyViolation(format!(
            "channel {:?}: expected {:?}",
            manifest.channel.as_str(),
            policy.expected_channel.as_str()
        )));
    }
    if manifest.published_at_unix < policy.min_published_at_unix {
        return Err(UpdaterError::PolicyViolation(format!(
            "published_at_unix {} < anti-replay floor {}",
            manifest.published_at_unix, policy.min_published_at_unix
        )));
    }
    enforce_version_monotonicity(manifest, &policy.current_version)
}

fn enforce_version_monotonicity(
    manifest: &UpdateManifest,
    current_version: &str,
) -> Result<(), UpdaterError> {
    if compare_versions(&manifest.product_version, current_version)? == Ordering::Less {
        return Err(UpdaterError::PolicyViolation(format!(
            "product_version {:?}: downgrade from {:?} rejected",
            manifest.product_version, current_version
        )));
    }
    if let Some(min_from) = &manifest.minimum_from_version
        && compare_versions(current_version, min_from)? == Ordering::Less
    {
        return Err(UpdaterError::PolicyViolation(format!(
            "current_version {:?} < minimum_from_version {:?}",
            current_version, min_from
        )));
    }
    Ok(())
}

/// Compare two four-field Oblikovati product versions (`MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]`).
pub fn compare_versions(a: &str, b: &str) -> Result<Ordering, UpdaterError> {
    let (a_nums, a_nightly) = parse_version(a)?;
    let (b_nums, b_nightly) = parse_version(b)?;
    match a_nums.cmp(&b_nums) {
        Ordering::Equal => Ok(compare_nightly(a_nightly, b_nightly)),
        other => Ok(other),
    }
}

fn compare_nightly(a: Option<u64>, b: Option<u64>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => x.cmp(&y),
    }
}

fn parse_version(raw: &str) -> Result<([u64; 4], Option<u64>), UpdaterError> {
    let (base, suffix) = match raw.split_once("-nightly.") {
        Some((head, stamp)) => (head, Some(parse_nightly_stamp(stamp, raw)?)),
        None => (raw, None),
    };
    let segs: Vec<&str> = base.split('.').collect();
    if segs.len() != 4 {
        return Err(UpdaterError::InvalidManifest(format!(
            "version {raw:?}: expected MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]"
        )));
    }
    let mut nums = [0u64; 4];
    for (slot, seg) in nums.iter_mut().zip(segs) {
        *slot = seg.parse::<u64>().map_err(|_| {
            UpdaterError::InvalidManifest(format!("version {raw:?}: bad digit {seg:?}"))
        })?;
    }
    Ok((nums, suffix))
}

fn parse_nightly_stamp(stamp: &str, raw: &str) -> Result<u64, UpdaterError> {
    if stamp.len() != 8 || !stamp.bytes().all(|b| b.is_ascii_digit()) {
        return Err(UpdaterError::InvalidManifest(format!(
            "version {raw:?}: expected 8-digit nightly timestamp"
        )));
    }
    stamp
        .parse::<u64>()
        .map_err(|_| UpdaterError::InvalidManifest(format!("version {raw:?}: invalid timestamp")))
}

fn decode_hex_32(hex: &str) -> Result<[u8; 32], UpdaterError> {
    let s = hex.trim();
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(UpdaterError::SignatureFailed(
            "pinned public key: expected 64 hex chars".into(),
        ));
    }
    let mut out = [0u8; 32];
    for (idx, chunk) in s.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair = std::str::from_utf8(chunk).unwrap_or("00");
        out[idx] = u8::from_str_radix(pair, 16)
            .map_err(|_| UpdaterError::SignatureFailed(format!("invalid hex {pair:?}")))?;
    }
    Ok(out)
}

fn is_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
