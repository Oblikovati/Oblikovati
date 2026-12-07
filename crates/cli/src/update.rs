// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-cli update <status|check|download|apply|rollback>` subcommand (`#4315`).

use crate::{BUILD_MANIFEST, BuildIdentity};
use oblikovati_updater::{
    ApplyOutcome, ApplyRequest, FileSystem, HttpTransport, InstallOrigin, ManifestPolicy,
    NativeSignaturePolicy, OriginProbe, OsCommandExecutor, OsFileSystem, OsSignatureVerifier,
    PinnedKeys, RangeChunk, UpdateChannel, UpdaterError, apply_staged_update, compare_versions,
    detect_install_origin, download_verified_artifact, rollback_from_backup,
    verify_signed_manifest,
};
use serde::Serialize;
use std::{cmp::Ordering, ffi::OsString, io::Write, path::PathBuf};

#[derive(Serialize)]
struct CliUpdateStatus {
    current_version: String,
    channel: String,
    origin: String,
    origin_badge: String,
    package_managed: bool,
    package_manager_command: Option<String>,
}

/// Dispatch `oblikovati-cli update <status|check|download|apply|rollback> [...]`.
pub(crate) fn run(operands: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let Some((action, rest)) = operands.split_first() else {
        return Err("update: expected status, check, download, apply, or rollback".into());
    };
    match action.to_str() {
        Some("status") => run_status(rest, output),
        Some("check") => run_check(rest, output),
        Some("download") => run_download(rest, output),
        Some("apply") => run_apply(rest, output),
        Some("rollback") => run_rollback(rest, output),
        _ => Err(format!(
            "update {action:?}: expected status, check, download, apply, or rollback"
        )),
    }
}

fn run_status(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel);
    let version = resolve_version(opts.current_version.as_deref())?;
    let action = origin.package_manager_action(opts.channel);
    let report = CliUpdateStatus {
        current_version: version,
        channel: opts.channel.as_str().into(),
        origin: format!("{origin:?}"),
        origin_badge: origin.badge_label().into(),
        package_managed: origin.is_package_managed(),
        package_manager_command: action.map(|a| a.command),
    };
    if opts.json {
        let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        return writeln!(output, "{json}").map_err(|e| e.to_string());
    }
    writeln!(
        output,
        "Oblikovati {} [channel: {}, origin: {}]",
        report.current_version, report.channel, report.origin_badge
    )
    .map_err(|e| e.to_string())
}

fn run_check(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let version = resolve_version(opts.current_version.as_deref())?;
    let manifest_path = opts
        .manifest_file
        .ok_or("update check: pass --manifest-file <path> --sig-file <path> --pubkey <hex>")?;
    let sig_path = opts.sig_file.ok_or("update check: missing --sig-file")?;
    let pubkey = opts.pubkey.ok_or("update check: missing --pubkey")?;
    let m_bytes = OsFileSystem
        .read(&manifest_path)
        .map_err(|e| e.to_string())?;
    let sig_bytes = OsFileSystem.read(&sig_path).map_err(|e| e.to_string())?;
    let sig_text = std::str::from_utf8(&sig_bytes).map_err(|e| e.to_string())?;
    let policy = ManifestPolicy {
        expected_channel: opts.channel,
        current_version: version.clone(),
        min_published_at_unix: opts.min_published_unix,
        keys: PinnedKeys {
            primary_hex: pubkey,
            secondary_hex: opts.secondary_pubkey,
        },
    };
    let manifest =
        verify_signed_manifest(&m_bytes, sig_text, &policy).map_err(|e| e.to_string())?;
    let available = compare_versions(&manifest.product_version, &version)
        .map_err(|e| e.to_string())?
        == Ordering::Greater;
    if opts.json {
        let val = serde_json::json!({
            "current_version": version,
            "latest_version": manifest.product_version,
            "channel": manifest.channel.as_str(),
            "update_available": available,
        });
        return writeln!(output, "{val}").map_err(|e| e.to_string());
    }
    let state = if available { "available" } else { "up-to-date" };
    writeln!(output, "{state}: {}", manifest.product_version).map_err(|e| e.to_string())
}

fn run_download(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let version = resolve_version(opts.current_version.as_deref())?;
    let manifest_path = opts
        .manifest_file
        .ok_or("update download: missing --manifest-file")?;
    let sig_path = opts.sig_file.ok_or("update download: missing --sig-file")?;
    let pubkey = opts.pubkey.ok_or("update download: missing --pubkey")?;
    let artifact_file = opts
        .artifact_file
        .ok_or("update download: missing --artifact-file")?;
    let dest = opts
        .dest_file
        .ok_or("update download: missing --dest-file")?;
    let m_bytes = OsFileSystem
        .read(&manifest_path)
        .map_err(|e| e.to_string())?;
    let sig_bytes = OsFileSystem.read(&sig_path).map_err(|e| e.to_string())?;
    let sig_text = std::str::from_utf8(&sig_bytes).map_err(|e| e.to_string())?;
    let policy = ManifestPolicy {
        expected_channel: opts.channel,
        current_version: version,
        min_published_at_unix: opts.min_published_unix,
        keys: PinnedKeys {
            primary_hex: pubkey,
            secondary_hex: opts.secondary_pubkey,
        },
    };
    let manifest =
        verify_signed_manifest(&m_bytes, sig_text, &policy).map_err(|e| e.to_string())?;
    let artifact = manifest
        .artifacts
        .first()
        .ok_or("update download: manifest contains no artifacts")?;
    let transport = LocalFileTransport {
        source: artifact_file,
    };
    let outcome = download_verified_artifact(artifact, &dest, &OsFileSystem, &transport)
        .map_err(|e| e.to_string())?;
    writeln!(
        output,
        "Staged {} ({} bytes)",
        outcome.staged_path.display(),
        outcome.bytes_written
    )
    .map_err(|e| e.to_string())
}

fn run_apply(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel);
    if let Some(action) = origin.package_manager_action(opts.channel) {
        if opts.privileged_pkg {
            let cmd = action
                .privileged_command
                .unwrap_or_else(|| action.command.clone());
            return writeln!(output, "Privileged package upgrade command: {cmd}")
                .map_err(|e| e.to_string());
        }
        return writeln!(
            output,
            "Managed by {}: run `{}`",
            origin.badge_label(),
            action.command
        )
        .map_err(|e| e.to_string());
    }
    if !opts.yes {
        return Err("update apply: pass --yes to confirm replacing the active installation".into());
    }
    let req = build_apply_request(origin, &opts)?;
    let verifier = OsSignatureVerifier::new(&OsCommandExecutor);
    let policy = default_sig_policy();
    let outcome = apply_staged_update(&req, &OsFileSystem, &OsCommandExecutor, &verifier, &policy)
        .map_err(|e| e.to_string())?;
    format_apply_outcome(&outcome, output)
}

fn run_rollback(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel);
    let active = opts
        .active_path
        .ok_or("update rollback: missing --active")?;
    let backup = opts
        .backup_path
        .ok_or("update rollback: missing --backup")?;
    rollback_from_backup(origin, &active, &backup, &OsFileSystem, &OsCommandExecutor)
        .map_err(|e| e.to_string())?;
    writeln!(
        output,
        "Rolled back {} from {}",
        active.display(),
        backup.display()
    )
    .map_err(|e| e.to_string())
}

fn build_apply_request(origin: InstallOrigin, opts: &UpdateFlags) -> Result<ApplyRequest, String> {
    let active_path = opts
        .active_path
        .clone()
        .ok_or("update apply: missing --active")?;
    let staged_path = opts
        .staged_path
        .clone()
        .ok_or("update apply: missing --staged")?;
    let backup_path = opts
        .backup_path
        .clone()
        .ok_or("update apply: missing --backup")?;
    let target_version = opts
        .target_version
        .clone()
        .ok_or("update apply: missing --target-version")?;
    let cli_verify_path = opts
        .cli_verify_path
        .clone()
        .unwrap_or_else(|| active_path.clone());
    Ok(ApplyRequest {
        origin,
        channel: opts.channel,
        active_path,
        staged_path,
        backup_path,
        target_version,
        cli_verify_path,
    })
}

fn format_apply_outcome(outcome: &ApplyOutcome, output: &mut dyn Write) -> Result<(), String> {
    match outcome {
        ApplyOutcome::Upgraded {
            version,
            backup_path,
        } => writeln!(
            output,
            "Upgraded to {version} (backup at {})",
            backup_path.display()
        )
        .map_err(|e| e.to_string()),
        ApplyOutcome::RolledBack { reason } => {
            Err(format!("update apply rolled back automatically: {reason}"))
        }
        ApplyOutcome::ManagedByPackageManager(action) => {
            writeln!(output, "Run `{}`", action.command).map_err(|e| e.to_string())
        }
    }
}

struct LocalFileTransport {
    source: PathBuf,
}

impl HttpTransport for LocalFileTransport {
    fn get_bytes(&self, _url: &str) -> Result<Vec<u8>, UpdaterError> {
        OsFileSystem.read(&self.source)
    }

    fn get_range(&self, _url: &str, offset: u64) -> Result<RangeChunk, UpdaterError> {
        let data = OsFileSystem.read(&self.source)?;
        let total = Some(data.len() as u64);
        if offset > 0 && (offset as usize) <= data.len() {
            return Ok(RangeChunk {
                bytes: data[offset as usize..].to_vec(),
                total_size: total,
                resumed: true,
            });
        }
        Ok(RangeChunk {
            bytes: data,
            total_size: total,
            resumed: false,
        })
    }
}

struct UpdateFlags {
    json: bool,
    yes: bool,
    privileged_pkg: bool,
    channel: UpdateChannel,
    current_version: Option<String>,
    manifest_file: Option<PathBuf>,
    sig_file: Option<PathBuf>,
    pubkey: Option<String>,
    secondary_pubkey: Option<String>,
    min_published_unix: u64,
    artifact_file: Option<PathBuf>,
    dest_file: Option<PathBuf>,
    active_path: Option<PathBuf>,
    staged_path: Option<PathBuf>,
    backup_path: Option<PathBuf>,
    target_version: Option<String>,
    cli_verify_path: Option<PathBuf>,
    origin_override: Option<InstallOrigin>,
}

impl Default for UpdateFlags {
    fn default() -> Self {
        Self {
            json: false,
            yes: false,
            privileged_pkg: false,
            channel: UpdateChannel::Stable,
            current_version: None,
            manifest_file: None,
            sig_file: None,
            pubkey: None,
            secondary_pubkey: None,
            min_published_unix: 0,
            artifact_file: None,
            dest_file: None,
            active_path: None,
            staged_path: None,
            backup_path: None,
            target_version: None,
            cli_verify_path: None,
            origin_override: None,
        }
    }
}

fn parse_update_flags(args: &[OsString]) -> Result<UpdateFlags, String> {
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
    match args[idx].to_str() {
        Some("--json") => {
            flags.json = true;
            return Ok(idx + 1);
        }
        Some("--yes") => {
            flags.yes = true;
            return Ok(idx + 1);
        }
        Some("--privileged-pkg") => {
            flags.privileged_pkg = true;
            return Ok(idx + 1);
        }
        _ => {}
    }
    let val = args
        .get(idx + 1)
        .and_then(|v| v.to_str())
        .ok_or_else(|| format!("update {:?}: expected UTF-8 flag value", args[idx]))?;
    apply_value_flag(args[idx].to_str().unwrap_or(""), val, flags)?;
    Ok(idx + 2)
}

fn apply_value_flag(flag: &str, val: &str, flags: &mut UpdateFlags) -> Result<(), String> {
    match flag {
        "--channel" => {
            flags.channel = UpdateChannel::parse(val)
                .ok_or_else(|| format!("--channel {val:?}: expected stable or nightly"))?;
        }
        "--current-version" => flags.current_version = Some(val.to_owned()),
        "--manifest-file" => flags.manifest_file = Some(PathBuf::from(val)),
        "--sig-file" => flags.sig_file = Some(PathBuf::from(val)),
        "--pubkey" => flags.pubkey = Some(val.to_owned()),
        "--secondary-pubkey" => flags.secondary_pubkey = Some(val.to_owned()),
        "--min-published-unix" => {
            flags.min_published_unix = val.parse().map_err(|e| format!("{val:?}: {e}"))?;
        }
        "--artifact-file" => flags.artifact_file = Some(PathBuf::from(val)),
        "--dest-file" => flags.dest_file = Some(PathBuf::from(val)),
        "--active" => flags.active_path = Some(PathBuf::from(val)),
        "--staged" => flags.staged_path = Some(PathBuf::from(val)),
        "--backup" => flags.backup_path = Some(PathBuf::from(val)),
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

fn resolve_origin(override_origin: Option<InstallOrigin>, channel: UpdateChannel) -> InstallOrigin {
    if let Some(origin) = override_origin {
        return origin;
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("oblikovati-cli"));
    detect_install_origin(
        &OriginProbe::current(exe, channel),
        &OsFileSystem,
        &OsCommandExecutor,
    )
}

fn resolve_version(explicit: Option<&str>) -> Result<String, String> {
    if let Some(v) = explicit {
        return Ok(v.to_owned());
    }
    let identity = BuildIdentity::parse(BUILD_MANIFEST)?;
    Ok(identity.version)
}

fn default_sig_policy() -> NativeSignaturePolicy {
    NativeSignaturePolicy {
        windows_publisher_subject: "CN=Oblikovati Project".into(),
        macos_team_id: "OBKTEAM000".into(),
        macos_bundle_id: "org.oblikovati.app".into(),
    }
}
