// SPDX-License-Identifier: GPL-2.0-only
//! Automated `vN -> vN+1` install, self-upgrade, fault-injected rollback & add-in verification (`#4320`, `ADR-0013` R9).

use super::verify_upgrade_flow::{
    build_and_verify_signed_manifest, stage_real_candidate_binary, stage_user_design_and_addin,
    verify_cli_and_thumbnailer, verify_post_upgrade_state, verify_updater_download_swap_rollback,
};
use super::verify_upgrade_platform::run_platform_lifecycle;
use crate::{
    executable_names::{CLI_BINARY, CLI_PACKAGE, THUMBNAILER_BINARY, THUMBNAILER_PACKAGE},
    platform::validate_version,
    process::{BuildResult, Runner, execute},
    tree::write_text,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Supported verification target platform for `cargo xtask release verify-upgrade`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum UpgradePlatform {
    Linux,
    Windows,
    Macos,
}

impl UpgradePlatform {
    pub(crate) fn parse(raw: &str) -> BuildResult<Self> {
        match raw {
            "linux" => Ok(Self::Linux),
            "windows" => Ok(Self::Windows),
            "macos" => Ok(Self::Macos),
            "host" => Ok(Self::host()),
            other => Err(format!(
                "verify-upgrade platform {other:?}: expected linux|windows|macos|host"
            )),
        }
    }

    pub(crate) fn host() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Macos => "macos",
        }
    }

    pub(crate) const fn exe_suffix(self) -> &'static str {
        match self {
            Self::Windows => ".exe",
            Self::Linux | Self::Macos => "",
        }
    }
}

/// CLI options for `cargo xtask release verify-upgrade`.
#[derive(Clone, Debug)]
pub(crate) struct VerifyUpgradeOptions {
    pub(crate) from_version: String,
    pub(crate) to_version: String,
    pub(crate) platform: UpgradePlatform,
    pub(crate) dist_dir: Option<PathBuf>,
    pub(crate) bin_dir: Option<PathBuf>,
    pub(crate) work_dir: PathBuf,
    pub(crate) signed: bool,
}

/// Auditable R9 upgrade/rollback verification receipt.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct UpgradeReceipt {
    pub(crate) platform: UpgradePlatform,
    pub(crate) from_version: String,
    pub(crate) to_version: String,
    pub(crate) manifest_signature_verified: bool,
    pub(crate) anti_downgrade_verified: bool,
    pub(crate) atomic_upgrade_verified: bool,
    pub(crate) tamper_rejection_verified: bool,
    pub(crate) fault_rollback_verified: bool,
    pub(crate) design_and_addin_preserved: bool,
    pub(crate) thumbnail_preview_verified: bool,
    pub(crate) clean_uninstall_verified: bool,
    pub(crate) container_package_checks: bool,
}

pub(super) struct ToolBinaries {
    pub(super) cli: PathBuf,
    pub(super) thumbnailer: PathBuf,
}

#[derive(Default)]
struct ArgsDraft {
    from: Option<String>,
    to: Option<String>,
    platform: Option<UpgradePlatform>,
    dist: Option<PathBuf>,
    bin_dir: Option<PathBuf>,
    work: Option<PathBuf>,
    signed: bool,
}

/// CLI entrypoint for `cargo xtask release verify-upgrade`.
pub(crate) fn run_verify_upgrade_cli(
    root: &Path,
    runner: &dyn Runner,
    args: &[&str],
) -> BuildResult<()> {
    let opts = parse_args(root, args)?;
    let receipt = verify_upgrade(root, runner, &opts)?;
    println!(
        "verify-upgrade ({:?}): {} -> {} PASSED",
        receipt.platform, receipt.from_version, receipt.to_version
    );
    Ok(())
}

/// Increment patch component of `MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]` for default `--to`.
pub(crate) fn next_patch_version(version: &str) -> BuildResult<String> {
    validate_version(version)?;
    let (base, suffix) = match version.split_once('-') {
        Some((b, s)) => (b, Some(s)),
        None => (version, None),
    };
    let mut parts: Vec<&str> = base.split('.').collect();
    let patch: u64 = parts[3]
        .parse()
        .map_err(|err| format!("version {version:?}: invalid patch: {err}"))?;
    let next = (patch + 1).to_string();
    parts[3] = &next;
    let joined = parts.join(".");
    Ok(suffix.map_or(joined.clone(), |s| format!("{joined}-{s}")))
}

fn parse_args(root: &Path, args: &[&str]) -> BuildResult<VerifyUpgradeOptions> {
    let mut draft = ArgsDraft::default();
    let mut i = 0;
    while i < args.len() {
        i = consume_arg(root, args, i, &mut draft)?;
    }
    finalize_options(root, draft)
}

fn consume_arg(
    root: &Path,
    args: &[&str],
    idx: usize,
    draft: &mut ArgsDraft,
) -> BuildResult<usize> {
    if args[idx] == "--signed" {
        draft.signed = true;
        return Ok(idx + 1);
    }
    let val = args
        .get(idx + 1)
        .copied()
        .ok_or_else(|| format!("verify-upgrade {}: missing value", args[idx]))?;
    apply_value_flag(root, args[idx], val, draft)?;
    Ok(idx + 2)
}

fn apply_value_flag(root: &Path, flag: &str, val: &str, draft: &mut ArgsDraft) -> BuildResult<()> {
    match flag {
        "--from" => draft.from = Some(val.to_owned()),
        "--to" => draft.to = Some(val.to_owned()),
        "--platform" => draft.platform = Some(UpgradePlatform::parse(val)?),
        "--dist" => draft.dist = Some(resolve_path(root, val)),
        "--bin-dir" => draft.bin_dir = Some(resolve_path(root, val)),
        "--work-dir" => draft.work = Some(resolve_path(root, val)),
        other => return Err(format!("verify-upgrade: unexpected argument {other:?}")),
    }
    Ok(())
}

fn finalize_options(root: &Path, draft: ArgsDraft) -> BuildResult<VerifyUpgradeOptions> {
    let from_version = draft
        .from
        .ok_or("verify-upgrade: missing --from <version>")?;
    validate_version(&from_version)?;
    let to_version = resolve_to_version(&from_version, draft.to)?;
    Ok(VerifyUpgradeOptions {
        from_version,
        to_version,
        platform: draft.platform.unwrap_or_else(UpgradePlatform::host),
        dist_dir: draft.dist,
        bin_dir: draft.bin_dir,
        work_dir: draft
            .work
            .unwrap_or_else(|| root.join("target/verify-upgrade")),
        signed: draft.signed,
    })
}

fn resolve_to_version(from: &str, explicit: Option<String>) -> BuildResult<String> {
    let Some(ver) = explicit else {
        return next_patch_version(from);
    };
    validate_version(&ver)?;
    Ok(ver)
}

fn resolve_path(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}

/// Run the end-to-end `vN -> vN+1` install, signed manifest, updater swap/rollback, thumbnailer & teardown checks.
pub(crate) fn verify_upgrade(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<UpgradeReceipt> {
    reset_work_dir(&opts.work_dir)?;
    let tools = resolve_tools(root, runner, opts)?;
    let design = stage_user_design_and_addin(&opts.work_dir)?;
    verify_cli_and_thumbnailer(root, runner, &tools, &design, &opts.work_dir)?;
    let payload = stage_real_candidate_binary(opts, &tools.cli)?;
    let bundle = build_and_verify_signed_manifest(root, runner, opts, &tools.cli, &payload)?;
    verify_updater_download_swap_rollback(root, runner, opts, &tools.cli, &payload, &bundle)?;
    verify_post_upgrade_state(root, runner, &tools.cli, &design, &opts.work_dir)?;
    let container_ok = run_platform_lifecycle(root, runner, opts)?;
    let receipt = build_receipt(opts, container_ok);
    write_receipt(&opts.work_dir, &receipt)?;
    Ok(receipt)
}

fn reset_work_dir(work_dir: &Path) -> BuildResult<()> {
    if work_dir.exists() {
        fs::remove_dir_all(work_dir).map_err(|err| format!("{}: {err}", work_dir.display()))?;
    }
    fs::create_dir_all(work_dir).map_err(|err| format!("{}: {err}", work_dir.display()))
}

fn resolve_tools(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<ToolBinaries> {
    let cli = resolve_tool_binary(root, runner, opts, CLI_PACKAGE, CLI_BINARY)?;
    let thumbnailer =
        resolve_tool_binary(root, runner, opts, THUMBNAILER_PACKAGE, THUMBNAILER_BINARY)?;
    Ok(ToolBinaries { cli, thumbnailer })
}

fn resolve_tool_binary(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    package: &str,
    binary: &str,
) -> BuildResult<PathBuf> {
    let name = format!("{binary}{}", opts.platform.exe_suffix());
    if let Some(existing) = find_prebuilt_binary(root, opts.bin_dir.as_deref(), &name) {
        return Ok(existing);
    }
    execute(
        runner,
        root,
        &["cargo", "build", "--locked", "-p", package, "--bin", binary],
    )?;
    Ok(root.join("target/debug").join(name))
}

fn find_prebuilt_binary(root: &Path, bin_dir: Option<&Path>, name: &str) -> Option<PathBuf> {
    if let Some(dir) = bin_dir {
        return Some(dir.join(name));
    }
    ["target/release", "target/debug"]
        .into_iter()
        .map(|sub| root.join(sub).join(name))
        .find(|path| path.is_file())
}

fn build_receipt(opts: &VerifyUpgradeOptions, container_ok: bool) -> UpgradeReceipt {
    UpgradeReceipt {
        platform: opts.platform,
        from_version: opts.from_version.clone(),
        to_version: opts.to_version.clone(),
        manifest_signature_verified: true,
        anti_downgrade_verified: true,
        atomic_upgrade_verified: true,
        tamper_rejection_verified: true,
        fault_rollback_verified: true,
        design_and_addin_preserved: true,
        thumbnail_preview_verified: true,
        clean_uninstall_verified: true,
        container_package_checks: container_ok,
    }
}

fn write_receipt(work_dir: &Path, receipt: &UpgradeReceipt) -> BuildResult<()> {
    let json = serde_json::to_string_pretty(receipt).map_err(|e| e.to_string())?;
    write_text(
        &work_dir.join("verify-upgrade-receipt.json"),
        &(json + "\n"),
    )
}

#[cfg(test)]
#[path = "verify_upgrade_tests.rs"]
mod tests;
