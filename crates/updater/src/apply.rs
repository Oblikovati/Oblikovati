// SPDX-License-Identifier: GPL-2.0-only
//! Atomic swap trampoline and automatic rollback across Linux, Windows MSI, and macOS `.app`.

use crate::{
    error::UpdaterError,
    native_sig::{NativeSignaturePolicy, NativeSignatureVerifier},
    origin::{InstallOrigin, PackageManagerAction, UpdateChannel},
    ports::{CommandExecutor, FileSystem},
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
    match req.origin {
        InstallOrigin::LinuxAppImage | InstallOrigin::LinuxStandalone => {
            apply_atomic_swap(req, fs, cmd, true)
        }
        InstallOrigin::MacOsAppBundle => apply_atomic_swap(req, fs, cmd, false),
        InstallOrigin::WindowsMsiPerUser => apply_windows_msi(req, cmd, true),
        InstallOrigin::WindowsMsiPerMachine => apply_windows_msi(req, cmd, false),
        InstallOrigin::WindowsPortable => apply_atomic_swap(req, fs, cmd, true),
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
        return Err(UpdaterError::RollbackFailed(format!(
            "origin {:?}: use your OS package manager to downgrade",
            origin.badge_label()
        )));
    }
    match origin {
        InstallOrigin::WindowsMsiPerUser => reinstall_msi(backup_path, true, cmd),
        InstallOrigin::WindowsMsiPerMachine => reinstall_msi(backup_path, false, cmd),
        _ => restore_swapped_path(active_path, backup_path, fs),
    }
}

fn apply_atomic_swap(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
    pre_smoke_staged: bool,
) -> Result<ApplyOutcome, UpdaterError> {
    if pre_smoke_staged
        && let Err(reason) = smoke_version(&req.staged_path, &req.target_version, cmd)
    {
        return Ok(ApplyOutcome::RolledBack {
            reason: format!("pre-swap smoke check failed: {reason}"),
        });
    }
    swap_paths(&req.active_path, &req.staged_path, &req.backup_path, fs)?;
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

fn apply_windows_msi(
    req: &ApplyRequest,
    cmd: &dyn CommandExecutor,
    per_user: bool,
) -> Result<ApplyOutcome, UpdaterError> {
    if let Err(reason) = run_msi_install(&req.staged_path, per_user, cmd) {
        reinstall_msi(&req.backup_path, per_user, cmd)?;
        return Ok(ApplyOutcome::RolledBack {
            reason: format!("MSI upgrade failed: {reason}"),
        });
    }
    if let Err(reason) = smoke_version(&req.cli_verify_path, &req.target_version, cmd) {
        reinstall_msi(&req.backup_path, per_user, cmd)?;
        return Ok(ApplyOutcome::RolledBack {
            reason: format!("post-MSI version check failed: {reason}"),
        });
    }
    Ok(ApplyOutcome::Upgraded {
        version: req.target_version.clone(),
        backup_path: req.backup_path.clone(),
    })
}

fn run_msi_install(msi: &Path, per_user: bool, cmd: &dyn CommandExecutor) -> Result<(), String> {
    let msi_str = msi.to_string_lossy();
    let scope_arg = if per_user {
        "MSIINSTALLPERUSER=1"
    } else {
        "ALLUSERS=1"
    };
    let out = cmd
        .run("msiexec", &["/i", &msi_str, scope_arg, "/qb-"])
        .map_err(|e| e.to_string())?;
    if out.status != 0 {
        return Err(format!("msiexec exit {}: {}", out.status, out.stderr));
    }
    Ok(())
}

fn reinstall_msi(
    backup_msi: &Path,
    per_user: bool,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    run_msi_install(backup_msi, per_user, cmd)
        .map_err(|reason| UpdaterError::RollbackFailed(format!("cached MSI reinstall: {reason}")))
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
