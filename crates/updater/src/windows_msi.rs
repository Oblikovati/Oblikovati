// SPDX-License-Identifier: GPL-2.0-only
//! Windows detached post-exit MSI upgrade trampoline and downgrade-safe rollback (`#4314`).

use crate::{
    apply::{ApplyOutcome, ApplyRequest},
    error::UpdaterError,
    ports::{CommandExecutor, FileSystem},
};
use std::path::{Path, PathBuf};

/// Stage the previous MSI cache, write a detached PowerShell trampoline, and launch it post-exit.
pub(crate) fn apply_windows_msi(
    req: &ApplyRequest,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
    per_user: bool,
) -> Result<ApplyOutcome, UpdaterError> {
    cache_previous_msi(req, fs)?;
    let trampoline = msi_trampoline_path(&req.staged_path);
    let script = render_msi_trampoline_script(req, per_user);
    fs.write(&trampoline, script.as_bytes())?;
    spawn_detached_trampoline(&trampoline, per_user, cmd)?;
    Ok(ApplyOutcome::DeferredRestart {
        version: req.target_version.clone(),
        backup_path: req.backup_path.clone(),
        trampoline_path: trampoline,
    })
}

/// Roll back a Windows MSI against `<MajorUpgrade AllowDowngrades="no"/>` by uninstalling `vN+1`
/// (`msiexec /x`) BEFORE reinstalling the cached `vN` MSI (`msiexec /i`).
pub(crate) fn rollback_windows_msi(
    installed_new_msi: &Path,
    backup_msi: &Path,
    per_user: bool,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let new_str = installed_new_msi.to_string_lossy();
    let uninstall = cmd.run("msiexec", &["/x", &new_str, "/qn"])?;
    if uninstall.status != 0 {
        return Err(UpdaterError::RollbackFailed(format!(
            "msiexec /x {} exited {}: {}",
            installed_new_msi.display(),
            uninstall.status,
            uninstall.stderr
        )));
    }
    reinstall_cached_msi(backup_msi, per_user, cmd)
}

fn cache_previous_msi(req: &ApplyRequest, fs: &dyn FileSystem) -> Result<(), UpdaterError> {
    let Some(prev) = &req.previous_msi_path else {
        return Ok(());
    };
    if prev != &req.backup_path && fs.exists(prev) {
        fs.copy(prev, &req.backup_path)?;
    }
    Ok(())
}

fn msi_trampoline_path(staged_msi: &Path) -> PathBuf {
    let mut os = staged_msi.as_os_str().to_os_string();
    os.push(".trampoline.ps1");
    PathBuf::from(os)
}

fn msi_scope_arg(per_user: bool) -> &'static str {
    if per_user {
        "MSIINSTALLPERUSER=1"
    } else {
        "ALLUSERS=1"
    }
}

fn ps_escape(value: &str) -> String {
    value.replace('\'', "''")
}

/// Generate a self-contained PowerShell trampoline that upgrades post-exit and auto-rolls back.
pub(crate) fn render_msi_trampoline_script(req: &ApplyRequest, per_user: bool) -> String {
    let staged = ps_escape(&req.staged_path.to_string_lossy());
    let backup = ps_escape(&req.backup_path.to_string_lossy());
    let verify = ps_escape(&req.cli_verify_path.to_string_lossy());
    let version = ps_escape(&req.target_version);
    let scope = msi_scope_arg(per_user);
    format!(
        "Start-Sleep -Seconds 2\n\
         $install = Start-Process -FilePath msiexec.exe -Wait -PassThru -ArgumentList '/i','{staged}','{scope}','/qb-'\n\
         $ok = ($install.ExitCode -eq 0)\n\
         if ($ok) {{ $out = & '{verify}' --version 2>&1 | Out-String; \
           $ok = ($LASTEXITCODE -eq 0) -and ($out -like '*{version}*') }}\n\
         if (-not $ok) {{\n\
           Start-Process -FilePath msiexec.exe -Wait -ArgumentList '/x','{staged}','/qn'\n\
           Start-Process -FilePath msiexec.exe -Wait -ArgumentList '/i','{backup}','{scope}','/qn'\n\
           exit 1\n\
         }}\n"
    )
}

const PS_HIDDEN_ARGS: &[&str] = &[
    "-NoProfile",
    "-NonInteractive",
    "-WindowStyle",
    "Hidden",
    "-Command",
];

fn spawn_detached_trampoline(
    script_path: &Path,
    per_user: bool,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let launch = detached_launch_command(script_path, per_user);
    let mut args = PS_HIDDEN_ARGS.to_vec();
    args.push(&launch);
    let out = cmd.run("powershell", &args)?;
    if out.status != 0 {
        return Err(UpdaterError::UpgradeFailed(format!(
            "detached MSI trampoline launch failed (exit {}): {}",
            out.status, out.stderr
        )));
    }
    Ok(())
}

fn detached_launch_command(script_path: &Path, per_user: bool) -> String {
    let escaped = ps_escape(&script_path.to_string_lossy());
    let verb = if per_user { "" } else { " -Verb RunAs" };
    format!(
        "Start-Process -FilePath powershell{verb} -WindowStyle Hidden \
         -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{escaped}'"
    )
}

fn reinstall_cached_msi(
    backup_msi: &Path,
    per_user: bool,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let msi_str = backup_msi.to_string_lossy();
    let scope = msi_scope_arg(per_user);
    let out = cmd.run("msiexec", &["/i", &msi_str, scope, "/qn"])?;
    if out.status != 0 {
        return Err(UpdaterError::RollbackFailed(format!(
            "cached MSI reinstall exited {}: {}",
            out.status, out.stderr
        )));
    }
    Ok(())
}
