// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-cli update <status|check|download|apply|rollback>` subcommand (`#4315`).

use crate::{
    BUILD_MANIFEST, BuildIdentity,
    update_flags::{
        UpdateFlags, parse_update_flags, resolve_feed_urls, resolve_native_sig_policy,
        resolve_pinned_keys,
    },
};
use oblikovati_updater::{
    ApplyOutcome, ApplyRequest, CommandExecutor, FileSystem, HttpTransport, InstallOrigin,
    ManifestPolicy, NativeSignaturePolicy, NativeSignatureVerifier, OriginProbe, OsCommandExecutor,
    OsFileSystem, OsSignatureVerifier, PackageManagerAction, RangeChunk, SystemHttpTransport,
    UpdateArtifact, UpdateChannel, UpdateManifest, UpdaterError, apply_staged_update,
    compare_versions, detect_install_origin, download_verified_artifact, rollback_from_backup,
    verify_signed_manifest,
};
use serde::Serialize;
use std::{
    cmp::Ordering,
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct CliUpdateStatus {
    current_version: String,
    channel: String,
    origin: String,
    origin_badge: String,
    package_managed: bool,
    package_manager_command: Option<String>,
    manifest_url: String,
}

/// Dispatch `oblikovati-cli update <status|check|download|apply|rollback> [...]`.
pub(crate) fn run(operands: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    run_with_executor(operands, &OsCommandExecutor, output)
}

/// Dispatch `update` subcommands using an injectable `CommandExecutor` (for hermetic tests).
pub fn run_with_executor(
    operands: &[OsString],
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    let Some((action, rest)) = operands.split_first() else {
        return Err("update: expected status, check, download, apply, or rollback".into());
    };
    match action.to_str() {
        Some("status") => run_status(rest, cmd, output),
        Some("check") => run_check(rest, output),
        Some("download") => run_download(rest, output),
        Some("apply") => run_apply(rest, cmd, output),
        Some("rollback") => run_rollback(rest, cmd, output),
        _ => Err(format!(
            "update {action:?}: expected status, check, download, apply, or rollback"
        )),
    }
}

fn run_status(
    args: &[OsString],
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel, cmd);
    let version = resolve_version(opts.current_version.as_deref())?;
    let (manifest_url, _) = resolve_feed_urls(
        opts.channel,
        opts.manifest_url.as_deref(),
        opts.sig_url.as_deref(),
    );
    let report = build_status_report(version, opts.channel, origin, manifest_url);
    write_status_report(&report, opts.json, output)
}

fn build_status_report(
    current_version: String,
    channel: UpdateChannel,
    origin: InstallOrigin,
    manifest_url: String,
) -> CliUpdateStatus {
    let action = origin.package_manager_action(channel);
    CliUpdateStatus {
        current_version,
        channel: channel.as_str().into(),
        origin: format!("{origin:?}"),
        origin_badge: origin.badge_label().into(),
        package_managed: origin.is_package_managed(),
        package_manager_command: action.map(|a| a.command),
        manifest_url,
    }
}

fn write_status_report(
    report: &CliUpdateStatus,
    as_json: bool,
    output: &mut dyn Write,
) -> Result<(), String> {
    if as_json {
        let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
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
    let manifest = load_and_verify_manifest(&opts, &version)?;
    let latest = resolve_host_manifest_version(&manifest, &opts);
    let available = match &latest {
        Some(ver) => {
            compare_versions(ver, &version).map_err(|e| e.to_string())? == Ordering::Greater
        }
        None => false,
    };
    let reported = latest.as_deref().unwrap_or(&version);
    write_check_result(
        &version,
        reported,
        manifest.channel,
        available,
        opts.json,
        output,
    )
}

fn resolve_host_manifest_version(manifest: &UpdateManifest, opts: &UpdateFlags) -> Option<String> {
    let platform = opts.platform.as_deref().unwrap_or(std::env::consts::OS);
    let arch = opts.arch.as_deref().unwrap_or(std::env::consts::ARCH);
    let origin = opts
        .origin_override
        .unwrap_or_else(|| default_origin_for_platform(platform));
    oblikovati_updater::manifest_version_for_host(manifest, platform, arch, origin)
}

fn write_check_result(
    version: &str,
    latest_version: &str,
    channel: UpdateChannel,
    available: bool,
    as_json: bool,
    output: &mut dyn Write,
) -> Result<(), String> {
    if as_json {
        let val = serde_json::json!({
            "current_version": version,
            "latest_version": latest_version,
            "channel": channel.as_str(),
            "update_available": available,
        });
        return writeln!(output, "{val}").map_err(|e| e.to_string());
    }
    let state = if available { "available" } else { "up-to-date" };
    writeln!(output, "{state}: {latest_version}").map_err(|e| e.to_string())
}

fn run_download(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let version = resolve_version(opts.current_version.as_deref())?;
    let dest = opts
        .dest_file
        .clone()
        .ok_or("update download: missing --dest-file")?;
    let manifest = load_and_verify_manifest(&opts, &version)?;
    let artifact = select_host_artifact(&manifest, &opts)?;
    let outcome = download_artifact(&artifact, &dest, opts.artifact_file)?;
    writeln!(
        output,
        "Staged {} ({} bytes)",
        outcome.staged_path.display(),
        outcome.bytes_written
    )
    .map_err(|e| e.to_string())
}

fn select_host_artifact(
    manifest: &UpdateManifest,
    opts: &UpdateFlags,
) -> Result<UpdateArtifact, String> {
    let platform = opts.platform.as_deref().unwrap_or(std::env::consts::OS);
    let arch = opts.arch.as_deref().unwrap_or(std::env::consts::ARCH);
    let origin = if let Some(ov) = opts.origin_override {
        ov
    } else if opts.platform.is_some() {
        default_origin_for_platform(platform)
    } else {
        resolve_origin(None, opts.channel, &OsCommandExecutor)
    };
    oblikovati_updater::select_artifact_for_origin(manifest, platform, arch, origin).ok_or_else(
        || format!("update download: no artifact matching host ({platform}, {arch}) in manifest"),
    )
}

fn default_origin_for_platform(platform: &str) -> InstallOrigin {
    match platform {
        "windows" => InstallOrigin::WindowsPortable,
        "macos" => InstallOrigin::MacOsAppBundle,
        _ => InstallOrigin::LinuxStandalone,
    }
}

fn download_artifact(
    artifact: &UpdateArtifact,
    dest: &Path,
    local_override: Option<PathBuf>,
) -> Result<oblikovati_updater::DownloadOutcome, String> {
    if let Some(source) = local_override {
        let transport = LocalFileTransport { source };
        return download_verified_artifact(artifact, dest, &OsFileSystem, &transport)
            .map_err(|e| e.to_string());
    }
    download_verified_artifact(artifact, dest, &OsFileSystem, &SystemHttpTransport)
        .map_err(|e| e.to_string())
}

fn load_and_verify_manifest(opts: &UpdateFlags, version: &str) -> Result<UpdateManifest, String> {
    let (m_bytes, sig_bytes) = fetch_manifest_pair(opts)?;
    let sig_text = std::str::from_utf8(&sig_bytes).map_err(|e| e.to_string())?;
    let policy = ManifestPolicy {
        expected_channel: opts.channel,
        current_version: version.to_owned(),
        min_published_at_unix: opts.min_published_unix,
        keys: resolve_pinned_keys(opts.pubkey.as_deref(), opts.secondary_pubkey.as_deref()),
    };
    verify_signed_manifest(&m_bytes, sig_text, &policy).map_err(|e| e.to_string())
}

fn fetch_manifest_pair(opts: &UpdateFlags) -> Result<(Vec<u8>, Vec<u8>), String> {
    if let Some(manifest_path) = &opts.manifest_file {
        let sig_path = opts
            .sig_file
            .as_ref()
            .ok_or("update: --manifest-file requires --sig-file")?;
        let m_bytes = OsFileSystem
            .read(manifest_path)
            .map_err(|e| e.to_string())?;
        let s_bytes = OsFileSystem.read(sig_path).map_err(|e| e.to_string())?;
        return Ok((m_bytes, s_bytes));
    }
    let (manifest_url, sig_url) = resolve_feed_urls(
        opts.channel,
        opts.manifest_url.as_deref(),
        opts.sig_url.as_deref(),
    );
    let m_bytes = SystemHttpTransport
        .get_bytes(&manifest_url)
        .map_err(|e| e.to_string())?;
    let s_bytes = SystemHttpTransport
        .get_bytes(&sig_url)
        .map_err(|e| e.to_string())?;
    Ok((m_bytes, s_bytes))
}

fn run_apply(
    args: &[OsString],
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel, cmd);
    if let Some(action) = origin.package_manager_action(opts.channel) {
        return handle_package_managed_apply(origin, &action, opts.privileged_pkg, cmd, output);
    }
    if !opts.yes {
        return Err("update apply: pass --yes to confirm replacing the active installation".into());
    }
    let req = build_apply_request(origin, &opts)?;
    let policy = resolve_native_sig_policy(opts.channel);
    let os_verifier = OsSignatureVerifier::new(cmd);
    let allow_unsigned = UnsignedRehearsalVerifier;
    let verifier: &dyn NativeSignatureVerifier = if opts.allow_unsigned {
        &allow_unsigned
    } else {
        &os_verifier
    };
    let outcome = apply_staged_update(&req, &OsFileSystem, cmd, verifier, &policy)
        .map_err(|e| e.to_string())?;
    format_apply_outcome(&outcome, output)
}

struct UnsignedRehearsalVerifier;

impl NativeSignatureVerifier for UnsignedRehearsalVerifier {
    fn verify(
        &self,
        _origin: InstallOrigin,
        _artifact: &Path,
        _policy: &NativeSignaturePolicy,
    ) -> Result<(), UpdaterError> {
        Ok(())
    }
}

fn handle_package_managed_apply(
    origin: InstallOrigin,
    action: &PackageManagerAction,
    privileged: bool,
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    if !privileged {
        return writeln!(
            output,
            "Managed by {}: run `{}`",
            origin.badge_label(),
            action.command
        )
        .map_err(|e| e.to_string());
    }
    let priv_cmd = action.privileged_command.as_deref().ok_or_else(|| {
        format!(
            "{}: privileged upgrade unsupported; run `{}`",
            origin.badge_label(),
            action.command
        )
    })?;
    execute_privileged_pkg_command(priv_cmd, cmd, output)
}

fn execute_privileged_pkg_command(
    priv_cmd: &str,
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    let tokens: Vec<&str> = priv_cmd.split_whitespace().collect();
    let Some((program, args)) = tokens.split_first() else {
        return Err("privileged package command is empty".into());
    };
    let out = cmd.run(program, args).map_err(|e| e.to_string())?;
    if out.status != 0 {
        return Err(format!(
            "{program} exited {}: {}",
            out.status,
            out.stderr.trim()
        ));
    }
    writeln!(output, "Executed privileged package upgrade: {priv_cmd}").map_err(|e| e.to_string())
}

fn run_rollback(
    args: &[OsString],
    cmd: &dyn CommandExecutor,
    output: &mut dyn Write,
) -> Result<(), String> {
    let opts = parse_update_flags(args)?;
    let origin = resolve_origin(opts.origin_override, opts.channel, cmd);
    let active = opts
        .active_path
        .ok_or("update rollback: missing --active")?;
    let backup = opts
        .backup_path
        .ok_or("update rollback: missing --backup")?;
    rollback_from_backup(origin, &active, &backup, &OsFileSystem, cmd)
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
    let active_path = req_path(&opts.active_path, "--active")?;
    let staged_path = req_path(&opts.staged_path, "--staged")?;
    let backup_path = req_path(&opts.backup_path, "--backup")?;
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
        previous_msi_path: opts.previous_msi_path.clone(),
        target_version,
        cli_verify_path,
    })
}

fn req_path(slot: &Option<PathBuf>, flag: &str) -> Result<PathBuf, String> {
    slot.clone()
        .ok_or_else(|| format!("update apply: missing {flag}"))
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
        ApplyOutcome::DeferredRestart {
            version,
            trampoline_path,
            ..
        } => writeln!(
            output,
            "Scheduled post-exit upgrade to {version} via {}",
            trampoline_path.display()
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

fn resolve_origin(
    override_origin: Option<InstallOrigin>,
    channel: UpdateChannel,
    cmd: &dyn CommandExecutor,
) -> InstallOrigin {
    if let Some(origin) = override_origin {
        return origin;
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("oblikovati-cli"));
    detect_install_origin(&OriginProbe::current(exe, channel), &OsFileSystem, cmd)
}

fn resolve_version(explicit: Option<&str>) -> Result<String, String> {
    if let Some(v) = explicit {
        return Ok(v.to_owned());
    }
    let identity = BuildIdentity::parse(BUILD_MANIFEST)?;
    Ok(identity.version)
}
