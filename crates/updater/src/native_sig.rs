// SPDX-License-Identifier: GPL-2.0-only
//! Layer-2 native OS code-signature verification (Windows Authenticode & macOS codesign).

use crate::{error::UpdaterError, origin::InstallOrigin, ports::CommandExecutor};
use std::path::Path;

/// Expected publisher / developer identity for Layer-2 native code signature checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeSignaturePolicy {
    pub windows_publisher_subject: String,
    pub macos_team_id: String,
    pub macos_bundle_id: String,
}

/// Injectable Layer-2 native OS signature verifier.
pub trait NativeSignatureVerifier: Send + Sync {
    fn verify(
        &self,
        origin: InstallOrigin,
        staged_path: &Path,
        policy: &NativeSignaturePolicy,
    ) -> Result<(), UpdaterError>;
}

/// Production OS verifier delegating to `WinVerifyTrust` (Windows) and `codesign` (macOS).
pub struct OsSignatureVerifier<'a> {
    cmd: &'a dyn CommandExecutor,
}

impl<'a> OsSignatureVerifier<'a> {
    /// Create a verifier backed by `cmd`.
    pub fn new(cmd: &'a dyn CommandExecutor) -> Self {
        Self { cmd }
    }
}

impl NativeSignatureVerifier for OsSignatureVerifier<'_> {
    fn verify(
        &self,
        origin: InstallOrigin,
        staged_path: &Path,
        policy: &NativeSignaturePolicy,
    ) -> Result<(), UpdaterError> {
        match origin {
            InstallOrigin::WindowsMsiPerUser
            | InstallOrigin::WindowsMsiPerMachine
            | InstallOrigin::WindowsPortable => verify_windows_authenticode(
                self.cmd,
                staged_path,
                &policy.windows_publisher_subject,
            ),
            InstallOrigin::MacOsAppBundle => verify_macos_codesign(
                self.cmd,
                staged_path,
                &policy.macos_team_id,
                &policy.macos_bundle_id,
            ),
            InstallOrigin::LinuxAppImage | InstallOrigin::LinuxStandalone => Ok(()),
            managed => Err(UpdaterError::NativeSignature(format!(
                "origin {:?}: native self-upgrade signature check does not apply to package-managed installs",
                managed.badge_label()
            ))),
        }
    }
}

fn verify_windows_authenticode(
    cmd: &dyn CommandExecutor,
    path: &Path,
    expected_publisher: &str,
) -> Result<(), UpdaterError> {
    let escaped = path.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$s = Get-AuthenticodeSignature -LiteralPath '{escaped}'; \
         Write-Output ('Status=' + $s.Status); \
         Write-Output ('Subject=' + $s.SignerCertificate.Subject); \
         Write-Output ('Timestamp=' + ($null -ne $s.TimeStamperCertificate))"
    );
    let out = cmd.run("powershell", &["-NoProfile", "-Command", &script])?;
    if out.status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode probe failed (exit {}): {}",
            out.status, out.stderr
        )));
    }
    check_authenticode_output(&out.stdout, expected_publisher)
}

fn check_authenticode_output(stdout: &str, expected_publisher: &str) -> Result<(), UpdaterError> {
    let valid = stdout.lines().any(|l| l.trim() == "Status=Valid");
    let timestamped = stdout.lines().any(|l| l.trim() == "Timestamp=True");
    let subject_ok = stdout
        .lines()
        .find_map(|l| l.trim().strip_prefix("Subject="))
        .is_some_and(|subj| subj.contains(expected_publisher));
    if !valid || !timestamped || !subject_ok {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode verification failed (valid={valid}, timestamped={timestamped}, expected publisher {expected_publisher:?})"
        )));
    }
    Ok(())
}

fn verify_macos_codesign(
    cmd: &dyn CommandExecutor,
    app_path: &Path,
    expected_team: &str,
    expected_bundle: &str,
) -> Result<(), UpdaterError> {
    let target = app_path.to_string_lossy();
    let verify = cmd.run("codesign", &["--verify", "--deep", "--strict", &target])?;
    if verify.status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "codesign --verify failed (exit {}): {}",
            verify.status, verify.stderr
        )));
    }
    let info = cmd.run("codesign", &["-dv", "--verbose=4", &target])?;
    if info.status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "codesign -dv failed (exit {}): {}",
            info.status, info.stderr
        )));
    }
    check_codesign_identity(&info.stderr, expected_team, expected_bundle)
}

fn check_codesign_identity(
    stderr: &str,
    expected_team: &str,
    expected_bundle: &str,
) -> Result<(), UpdaterError> {
    let team_line = format!("TeamIdentifier={expected_team}");
    let id_line = format!("Identifier={expected_bundle}");
    let has_team = stderr.lines().any(|l| l.trim() == team_line);
    let has_id = stderr.lines().any(|l| l.trim() == id_line);
    if !has_team || !has_id {
        return Err(UpdaterError::NativeSignature(format!(
            "codesign identity mismatch: expected {team_line:?} and {id_line:?}"
        )));
    }
    Ok(())
}
