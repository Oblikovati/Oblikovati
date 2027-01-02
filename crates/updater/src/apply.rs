// SPDX-License-Identifier: GPL-2.0-only
//! Atomic swap trampoline and automatic rollback across Linux, Windows MSI, and macOS `.app`.

use crate::{
    error::UpdaterError,
    native_sig::{NativeSignaturePolicy, NativeSignatureVerifier},
    origin::{InstallOrigin, PackageManagerAction, UpdateChannel},
    ports::{CommandExecutor, FileSystem},
    windows_msi::{apply_windows_msi, rollback_windows_msi},
};
use std::path::{Path, PathBuf};

/// Inputs describing a staged update ready for atomic application.
#[derive(Clone, Debug)]
pub struct ApplyRequest {
    pub origin: InstallOrigin,
    pub channel: UpdateChannel,
    pub active_path: PathBuf,
    pub staged_path: PathBuf,
    pub backup_path: PathBuf,
    pub previous_msi_path: Option<PathBuf>,
    pub target_version: String,
    pub cli_verify_path: PathBuf,
}

/// Outcome of an `apply_staged_update` invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApplyOutcome {
    Upgraded {
        version: String,
        backup_path: PathBuf,
    },
    DeferredRestart {
        version: String,
        backup_path: PathBuf,
        trampoline_path: PathBuf,
    },
    RolledBack {
        reason: String,
    },
    ManagedByPackageManager(PackageManagerAction),
}

/// Apply a staged, verified update or emit package-manager instructions without mutating owned files.
pub fn apply_staged_update(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
    sig_verifier: &dyn NativeSignatureVerifier,
    sig_policy: &NativeSignaturePolicy,
) -> Result<ApplyOutcome, UpdaterError> {
    if let Some(action) = req.origin.package_manager_action(req.channel) {
        return Ok(ApplyOutcome::ManagedByPackageManager(action));
    }
    sig_verifier.verify(req.origin, &req.staged_path, sig_policy)?;
    dispatch_self_upgrade(req, fs, cmd)
}

fn dispatch_self_upgrade(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<ApplyOutcome, UpdaterError> {
    match req.origin {
        InstallOrigin::LinuxAppImage
        | InstallOrigin::LinuxStandalone
        | InstallOrigin::WindowsPortable => apply_atomic_swap(req, fs, cmd, true),
        InstallOrigin::MacOsAppBundle => apply_macos_app_bundle(req, fs, cmd),
        InstallOrigin::WindowsMsiPerUser => apply_windows_msi(req, fs, cmd, true),
        InstallOrigin::WindowsMsiPerMachine => apply_windows_msi(req, fs, cmd, false),
        _ => Err(UpdaterError::UpgradeFailed(
            "unexpected package-managed origin reached apply path".into(),
        )),
    }
}

/// Explicitly roll back `active_path` from `backup_path` (e.g. `oblikovati-cli update rollback`).
pub fn rollback_from_backup(
    origin: InstallOrigin,
    active_path: &Path,
    backup_path: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    if origin.is_package_managed() {
        let badge = origin.badge_label();
        return Err(UpdaterError::RollbackFailed(format!(
            "origin {badge:?}: use your OS package manager to downgrade"
        )));
    }
    match origin {
        InstallOrigin::WindowsMsiPerUser => rollback_msi(active_path, backup_path, true, cmd),
        InstallOrigin::WindowsMsiPerMachine => rollback_msi(active_path, backup_path, false, cmd),
        _ => restore_swapped_path(active_path, backup_path, fs),
    }
}

fn rollback_msi(
    active: &Path,
    backup: &Path,
    per_user: bool,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    rollback_windows_msi(active, backup, per_user, cmd)
}

fn apply_macos_app_bundle(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<ApplyOutcome, UpdaterError> {
    validate_macos_bundle_paths(req)?;
    if !fs.exists(&req.staged_path) {
        return Err(UpdaterError::UpgradeFailed(format!(
            "staged macOS app bundle {} does not exist",
            req.staged_path.display()
        )));
    }
    apply_atomic_swap(req, fs, cmd, false)
}

fn validate_macos_bundle_paths(req: &ApplyRequest) -> Result<(), UpdaterError> {
    for path in [&req.active_path, &req.staged_path, &req.backup_path] {
        require_app_extension(path)?;
    }
    if req.staged_path.parent() != req.active_path.parent()
        || req.backup_path.parent() != req.active_path.parent()
    {
        return Err(UpdaterError::UpgradeFailed(format!(
            "macOS staged/backup bundles must sit beside {} on the same volume",
            req.active_path.display()
        )));
    }
    Ok(())
}

fn require_app_extension(path: &Path) -> Result<(), UpdaterError> {
    if has_app_extension(path) {
        return Ok(());
    }
    Err(UpdaterError::UpgradeFailed(format!(
        "macOS bundle path {}: expected extracted .app bundle (never a flat .pkg)",
        path.display()
    )))
}

fn has_app_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
}

fn apply_atomic_swap(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
    pre_smoke_staged: bool,
) -> Result<ApplyOutcome, UpdaterError> {
    if let Some(rollback) = pre_swap_smoke(req, fs, cmd, pre_smoke_staged)? {
        return Ok(rollback);
    }
    swap_paths(&req.active_path, &req.staged_path, &req.backup_path, fs)?;
    verify_or_rollback(req, fs, cmd)
}

fn pre_swap_smoke(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
    enabled: bool,
) -> Result<Option<ApplyOutcome>, UpdaterError> {
    if !enabled {
        return Ok(None);
    }
    fs.set_executable(&req.staged_path)?;
    match smoke_version(&req.staged_path, &req.target_version, cmd) {
        Ok(()) => Ok(None),
        Err(reason) => Ok(Some(ApplyOutcome::RolledBack {
            reason: format!("pre-swap smoke check failed: {reason}"),
        })),
    }
}

fn verify_or_rollback(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<ApplyOutcome, UpdaterError> {
    if let Err(reason) = smoke_version(&req.cli_verify_path, &req.target_version, cmd) {
        restore_swapped_path(&req.active_path, &req.backup_path, fs)?;
        return Ok(ApplyOutcome::RolledBack {
            reason: format!("post-swap verification failed: {reason}"),
        });
    }
    Ok(ApplyOutcome::Upgraded {
        version: req.target_version.clone(),
        backup_path: req.backup_path.clone(),
    })
}

fn swap_paths(
    active: &Path,
    staged: &Path,
    backup: &Path,
    fs: &dyn FileSystem,
) -> Result<(), UpdaterError> {
    if fs.exists(backup) {
        fs.remove_path(backup)?;
    }
    if fs.exists(active) {
        fs.rename(active, backup)?;
    }
    if let Err(err) = fs.rename(staged, active) {
        if fs.exists(backup) {
            let _ = fs.rename(backup, active);
        }
        return Err(err);
    }
    Ok(())
}

fn restore_swapped_path(
    active: &Path,
    backup: &Path,
    fs: &dyn FileSystem,
) -> Result<(), UpdaterError> {
    if !fs.exists(backup) {
        return Err(UpdaterError::RollbackFailed(format!(
            "backup {} does not exist",
            backup.display()
        )));
    }
    if fs.exists(active) {
        fs.remove_path(active)?;
    }
    fs.rename(backup, active)
        .map_err(|e| UpdaterError::RollbackFailed(format!("restore failed: {e}")))
}

fn smoke_version(
    executable: &Path,
    expected_version: &str,
    cmd: &dyn CommandExecutor,
) -> Result<(), String> {
    let exe = executable.to_string_lossy();
    let out = cmd
        .run(&exe, &["--version"])
        .map_err(|e| format!("spawn {exe}: {e}"))?;
    if out.status != 0 {
        return Err(format!("{exe} --version exited {}", out.status));
    }
    if !out.stdout.contains(expected_version) {
        return Err(format!(
            "output {:?}: expected version {expected_version:?}",
            out.stdout.trim()
        ));
    }
    Ok(())
}
