// SPDX-License-Identifier: GPL-2.0-only
//! Compiled-in release feed identity, signature policy, and CLI flag parsing for `update` (`#4315`).

use oblikovati_updater::{InstallOrigin, NativeSignaturePolicy, PinnedKeys, UpdateChannel};
use std::{ffi::OsString, path::PathBuf};

/// Compiled-in primary Ed25519 release signing public key (64-char hex, overridable via build/env).
pub const DEFAULT_PRIMARY_PUBKEY_HEX: &str = match option_env!("OBLIKOVATI_RELEASE_PUBKEY_HEX") {
    Some(key) => key,
    None => "3af69c09577b4bcd22d3dcf86b621af808cdc46a01886714b7eb00510dee5a97",
};

/// Optional compiled-in secondary Ed25519 public key for seamless key rotation (`ADR-0049`).
pub const DEFAULT_SECONDARY_PUBKEY_HEX: Option<&str> =
    option_env!("OBLIKOVATI_RELEASE_SECONDARY_PUBKEY_HEX");

/// Compiled-in Windows Authenticode publisher CN (empty when unsigned preview builds are used).
pub const DEFAULT_WINDOWS_PUBLISHER: &str = match option_env!("OBLIKOVATI_WINDOWS_PUBLISHER") {
    Some(pub_name) => pub_name,
    None => "",
};

/// Resolve the pinned Ed25519 keys from CLI overrides, environment variables, or compiled defaults.
pub fn resolve_pinned_keys(cli_primary: Option<&str>, cli_secondary: Option<&str>) -> PinnedKeys {
    let primary_hex = cli_primary
        .map(str::to_owned)
        .or_else(|| env_non_empty("OBLIKOVATI_UPDATE_PUBKEY"))
        .unwrap_or_else(|| DEFAULT_PRIMARY_PUBKEY_HEX.to_owned());
    let secondary_hex = cli_secondary
        .map(str::to_owned)
        .or_else(|| env_non_empty("OBLIKOVATI_UPDATE_SECONDARY_PUBKEY"))
        .or_else(|| DEFAULT_SECONDARY_PUBKEY_HEX.map(str::to_owned));
    PinnedKeys {
        primary_hex,
        secondary_hex,
    }
}

/// Derive Layer-2 native code-signature policy from channel identity and optional env overrides.
pub fn resolve_native_sig_policy(channel: UpdateChannel) -> NativeSignaturePolicy {
    let windows_publisher_subject = env_non_empty("OBLIKOVATI_WINDOWS_PUBLISHER")
        .unwrap_or_else(|| DEFAULT_WINDOWS_PUBLISHER.to_owned());
    let windows_cert_thumbprint = env_non_empty("OBLIKOVATI_WINDOWS_CERT_THUMBPRINT")
        .or_else(|| option_env!("OBLIKOVATI_WINDOWS_CERT_THUMBPRINT").map(str::to_owned));
    let macos_team_id = env_non_empty("OBLIKOVATI_MACOS_TEAM_ID")
        .or_else(|| option_env!("OBLIKOVATI_MACOS_TEAM_ID").map(str::to_owned))
        .unwrap_or_default();
    NativeSignaturePolicy {
        windows_publisher_subject,
        windows_cert_thumbprint,
        macos_team_id,
        macos_bundle_id: channel.macos_bundle_id().to_owned(),
    }
}

/// Resolve the manifest and detached signature URLs for `channel` with CLI/env overrides.
pub fn resolve_feed_urls(
    channel: UpdateChannel,
    manifest_override: Option<&str>,
    sig_override: Option<&str>,
) -> (String, String) {
    let manifest_url = manifest_override
        .map(str::to_owned)
        .or_else(|| env_non_empty("OBLIKOVATI_UPDATE_MANIFEST_URL"))
        .unwrap_or_else(|| channel.default_manifest_url().to_owned());
    let sig_url = sig_override
        .map(str::to_owned)
        .or_else(|| env_non_empty("OBLIKOVATI_UPDATE_SIG_URL"))
        .unwrap_or_else(|| format!("{manifest_url}.sig"));
    (manifest_url, sig_url)
}

fn env_non_empty(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

pub(crate) struct UpdateFlags {
    pub(crate) json: bool,
    pub(crate) yes: bool,
    pub(crate) privileged_pkg: bool,
    pub(crate) allow_unsigned: bool,
    pub(crate) channel: UpdateChannel,
    pub(crate) current_version: Option<String>,
    pub(crate) manifest_url: Option<String>,
    pub(crate) sig_url: Option<String>,
    pub(crate) manifest_file: Option<PathBuf>,
    pub(crate) sig_file: Option<PathBuf>,
    pub(crate) pubkey: Option<String>,
    pub(crate) secondary_pubkey: Option<String>,
    pub(crate) min_published_unix: u64,
    pub(crate) artifact_file: Option<PathBuf>,
    pub(crate) dest_file: Option<PathBuf>,
    pub(crate) platform: Option<String>,
    pub(crate) arch: Option<String>,
    pub(crate) active_path: Option<PathBuf>,
    pub(crate) staged_path: Option<PathBuf>,
    pub(crate) backup_path: Option<PathBuf>,
    pub(crate) previous_msi_path: Option<PathBuf>,
    pub(crate) target_version: Option<String>,
    pub(crate) cli_verify_path: Option<PathBuf>,
    pub(crate) origin_override: Option<InstallOrigin>,
}

impl Default for UpdateFlags {
    fn default() -> Self {
        Self {
            json: false,
            yes: false,
            privileged_pkg: false,
            allow_unsigned: false,
            channel: UpdateChannel::Stable,
            current_version: None,
            manifest_url: None,
            sig_url: None,
            manifest_file: None,
            sig_file: None,
            pubkey: None,
            secondary_pubkey: None,
            min_published_unix: 0,
            artifact_file: None,
            dest_file: None,
            platform: None,
            arch: None,
            active_path: None,
            staged_path: None,
            backup_path: None,
            previous_msi_path: None,
            target_version: None,
            cli_verify_path: None,
            origin_override: None,
        }
    }
}

pub(crate) fn parse_update_flags(args: &[OsString]) -> Result<UpdateFlags, String> {
    let mut flags = UpdateFlags::default();
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_update_flag(args, idx, &mut flags)?;
    }
    Ok(flags)
}

fn consume_update_flag(
    args: &[OsString],
    idx: usize,
    flags: &mut UpdateFlags,
) -> Result<usize, String> {
    if apply_bool_flag(args[idx].to_str(), flags) {
        return Ok(idx + 1);
    }
    let val = args
        .get(idx + 1)
        .and_then(|v| v.to_str())
        .ok_or_else(|| format!("update {:?}: expected UTF-8 flag value", args[idx]))?;
    apply_value_flag(args[idx].to_str().unwrap_or(""), val, flags)?;
    Ok(idx + 2)
}

fn apply_bool_flag(flag: Option<&str>, flags: &mut UpdateFlags) -> bool {
    match flag {
        Some("--json") => flags.json = true,
        Some("--yes") => flags.yes = true,
        Some("--privileged-pkg") => flags.privileged_pkg = true,
        Some("--allow-unsigned") => flags.allow_unsigned = true,
        _ => return false,
    }
    true
}

fn apply_value_flag(flag: &str, val: &str, flags: &mut UpdateFlags) -> Result<(), String> {
    if apply_feed_flag(flag, val, flags)? {
        return Ok(());
    }
    apply_install_flag(flag, val, flags)
}

fn apply_feed_flag(flag: &str, val: &str, flags: &mut UpdateFlags) -> Result<bool, String> {
    match flag {
        "--channel" => {
            flags.channel = UpdateChannel::parse(val)
                .ok_or_else(|| format!("--channel {val:?}: expected stable or nightly"))?;
        }
        "--current-version" => flags.current_version = Some(val.to_owned()),
        "--manifest-url" => flags.manifest_url = Some(val.to_owned()),
        "--sig-url" => flags.sig_url = Some(val.to_owned()),
        "--manifest-file" => flags.manifest_file = Some(PathBuf::from(val)),
        "--sig-file" => flags.sig_file = Some(PathBuf::from(val)),
        "--pubkey" => flags.pubkey = Some(val.to_owned()),
        "--secondary-pubkey" => flags.secondary_pubkey = Some(val.to_owned()),
        "--min-published-unix" => {
            flags.min_published_unix = val.parse().map_err(|e| format!("{val:?}: {e}"))?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn apply_install_flag(flag: &str, val: &str, flags: &mut UpdateFlags) -> Result<(), String> {
    match flag {
        "--artifact-file" => flags.artifact_file = Some(PathBuf::from(val)),
        "--dest-file" => flags.dest_file = Some(PathBuf::from(val)),
        "--platform" => flags.platform = Some(val.to_owned()),
        "--arch" => flags.arch = Some(val.to_owned()),
        "--active" => flags.active_path = Some(PathBuf::from(val)),
        "--staged" => flags.staged_path = Some(PathBuf::from(val)),
        "--backup" => flags.backup_path = Some(PathBuf::from(val)),
        "--previous-msi" => flags.previous_msi_path = Some(PathBuf::from(val)),
        "--target-version" => flags.target_version = Some(val.to_owned()),
        "--cli-verify" => flags.cli_verify_path = Some(PathBuf::from(val)),
        "--origin" => flags.origin_override = Some(parse_origin(val)?),
        other => return Err(format!("update {other:?}: unexpected flag")),
    }
    Ok(())
}

fn parse_origin(raw: &str) -> Result<InstallOrigin, String> {
    match raw {
        "linux_deb" => Ok(InstallOrigin::LinuxDeb),
        "linux_rpm" => Ok(InstallOrigin::LinuxRpm),
        "linux_aur" => Ok(InstallOrigin::LinuxPacmanAur),
        "linux_appimage" => Ok(InstallOrigin::LinuxAppImage),
        "linux_standalone" => Ok(InstallOrigin::LinuxStandalone),
        "windows_msi_user" => Ok(InstallOrigin::WindowsMsiPerUser),
        "windows_msi_machine" => Ok(InstallOrigin::WindowsMsiPerMachine),
        "windows_portable" => Ok(InstallOrigin::WindowsPortable),
        "macos_app" => Ok(InstallOrigin::MacOsAppBundle),
        "macos_cask" => Ok(InstallOrigin::MacOsHomebrewCask),
        other => Err(format!("--origin {other:?}: unknown install origin")),
    }
}
