// SPDX-License-Identifier: GPL-2.0-only
//! Layer-2 native OS code-signature verification (Windows `WinVerifyTrust` & macOS `codesign`).

use crate::{error::UpdaterError, origin::InstallOrigin, ports::CommandExecutor};
use std::path::Path;

/// Expected publisher / developer identity for Layer-2 native code signature checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeSignaturePolicy {
    pub windows_publisher_subject: String,
    pub windows_cert_thumbprint: Option<String>,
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
            | InstallOrigin::WindowsPortable => {
                verify_windows_if_required(self.cmd, staged_path, policy)
            }
            InstallOrigin::MacOsAppBundle => verify_macos_codesign(self.cmd, staged_path, policy),
            InstallOrigin::LinuxAppImage | InstallOrigin::LinuxStandalone => Ok(()),
            managed => Err(UpdaterError::NativeSignature(format!(
                "origin {:?}: native self-upgrade signature check does not apply to package-managed installs",
                managed.badge_label()
            ))),
        }
    }
}

fn verify_windows_if_required(
    cmd: &dyn CommandExecutor,
    staged_path: &Path,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    if !requires_windows_authenticode(policy) {
        return Ok(());
    }
    verify_windows_authenticode(cmd, staged_path, policy)
}

/// Strip an optional leading `CN=` prefix and trim whitespace from an expected publisher subject.
pub(crate) fn normalize_expected_cn(expected: &str) -> &str {
    let trimmed = expected.trim();
    if trimmed.len() >= 3 && trimmed[..3].eq_ignore_ascii_case("cn=") {
        return trimmed[3..].trim();
    }
    trimmed
}

/// Verify that an X.509 Distinguished Name has a single exact `CN` matching `expected_publisher`.
#[cfg(not(windows))]
pub(crate) fn matches_exact_publisher_cn(subject_dn: &str, expected_publisher: &str) -> bool {
    let expected = normalize_expected_cn(expected_publisher);
    if expected.is_empty() {
        return false;
    }
    let cns: Vec<String> = split_rdns(subject_dn)
        .into_iter()
        .filter_map(|rdn| parse_cn_value(&rdn))
        .collect();
    cns.len() == 1 && cns[0] == expected
}

/// Verify exact hex thumbprint equality (40-char SHA-1 or 64-char SHA-256, case-insensitive).
pub(crate) fn matches_exact_thumbprint(actual: &str, expected: &str) -> bool {
    let a = normalize_hex_fp(actual);
    let e = normalize_hex_fp(expected);
    (e.len() == 40 || e.len() == 64) && a == e
}

fn normalize_hex_fp(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace() && *c != ':')
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(not(windows))]
fn split_rdns(dn: &str) -> Vec<String> {
    let (mut parts, mut cur, mut in_quotes) = (Vec::new(), String::new(), false);
    for ch in dn.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == ',' && !in_quotes {
            parts.push(std::mem::take(&mut cur));
            continue;
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

#[cfg(not(windows))]
fn parse_cn_value(rdn: &str) -> Option<String> {
    let (key, val) = rdn.split_once('=')?;
    if !key.trim().eq_ignore_ascii_case("cn") {
        return None;
    }
    let trimmed = val.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(trimmed);
    Some(unquoted.to_owned())
}

#[cfg(windows)]
fn verify_windows_authenticode(
    _cmd: &dyn CommandExecutor,
    path: &Path,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    crate::native_sig_win32::verify_file_authenticode(path, policy)
}

#[cfg(not(windows))]
fn verify_windows_authenticode(
    cmd: &dyn CommandExecutor,
    path: &Path,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    let script = authenticode_probe_script(path);
    let out = cmd.run("powershell", &["-NoProfile", "-Command", &script])?;
    if out.status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode probe failed (exit {}): {}",
            out.status, out.stderr
        )));
    }
    check_authenticode_output(&out.stdout, policy)
}

#[cfg(not(windows))]
fn authenticode_probe_script(path: &Path) -> String {
    let escaped = path.to_string_lossy().replace('\'', "''");
    format!(
        "$s = Get-AuthenticodeSignature -LiteralPath '{escaped}'; \
         Write-Output ('Status=' + $s.Status); \
         Write-Output ('Subject=' + $s.SignerCertificate.Subject); \
         Write-Output ('Thumbprint=' + $s.SignerCertificate.Thumbprint); \
         Write-Output ('Timestamp=' + ($null -ne $s.TimeStamperCertificate))"
    )
}

#[cfg(not(windows))]
fn check_authenticode_output(
    stdout: &str,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    let valid = stdout.lines().any(|l| l.trim() == "Status=Valid");
    let timestamped = stdout.lines().any(|l| l.trim() == "Timestamp=True");
    let subject_ok = field_value(stdout, "Subject=")
        .is_some_and(|subj| matches_exact_publisher_cn(subj, &policy.windows_publisher_subject));
    let fp_ok = policy.windows_cert_thumbprint.as_deref().is_none_or(|exp| {
        field_value(stdout, "Thumbprint=").is_some_and(|fp| matches_exact_thumbprint(fp, exp))
    });
    if !valid || !timestamped || !subject_ok || !fp_ok {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode verification failed (valid={valid}, timestamped={timestamped}, expected publisher {:?})",
            policy.windows_publisher_subject
        )));
    }
    Ok(())
}

#[cfg(not(windows))]
fn field_value<'a>(stdout: &'a str, prefix: &str) -> Option<&'a str> {
    stdout
        .lines()
        .find_map(|line| line.trim().strip_prefix(prefix))
}

fn verify_macos_codesign(
    cmd: &dyn CommandExecutor,
    app_path: &Path,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    let target = app_path.to_string_lossy();
    run_codesign(
        cmd,
        &["--verify", "--deep", "--strict", &target],
        "--verify",
    )?;
    let info = run_codesign(cmd, &["-dv", "--verbose=4", &target], "-dv")?;
    check_codesign_identity(&info.stderr, &policy.macos_team_id, &policy.macos_bundle_id)
}

fn run_codesign(
    cmd: &dyn CommandExecutor,
    args: &[&str],
    label: &str,
) -> Result<crate::CommandOutput, UpdaterError> {
    let out = cmd.run("codesign", args)?;
    if out.status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "codesign {label} failed (exit {}): {}",
            out.status, out.stderr
        )));
    }
    Ok(out)
}

fn requires_windows_authenticode(policy: &NativeSignaturePolicy) -> bool {
    !normalize_expected_cn(&policy.windows_publisher_subject).is_empty()
        || policy
            .windows_cert_thumbprint
            .as_deref()
            .is_some_and(|fp| !fp.trim().is_empty())
}

fn check_codesign_identity(
    stderr: &str,
    expected_team: &str,
    expected_bundle: &str,
) -> Result<(), UpdaterError> {
    let id_line = format!("Identifier={expected_bundle}");
    let has_id = stderr.lines().any(|l| l.trim() == id_line);
    let team_trimmed = expected_team.trim();
    let has_team = team_trimmed.is_empty()
        || stderr
            .lines()
            .any(|l| l.trim() == format!("TeamIdentifier={team_trimmed}"));
    if !has_team || !has_id {
        return Err(UpdaterError::NativeSignature(format!(
            "codesign identity mismatch: expected TeamIdentifier={team_trimmed:?} and {id_line:?}"
        )));
    }
    Ok(())
}
