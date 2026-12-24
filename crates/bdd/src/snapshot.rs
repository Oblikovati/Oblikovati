// SPDX-License-Identifier: GPL-2.0-only
//! Pinned `MCAD-Scenarios` snapshot restoration and strict `OBK_BDD_REQUIRE_PINNED=1` enforcement.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

static RESTORED_CHECKOUT: OnceLock<Result<RestoredSnapshot, String>> = OnceLock::new();

struct RestoredSnapshot {
    _dir: tempfile::TempDir,
    checkout: PathBuf,
}

/// Return true when `OBK_BDD_REQUIRE_PINNED=1` enforces a strict, unfiltered pinned snapshot run.
pub fn is_strict_pinned() -> bool {
    std::env::var("OBK_BDD_REQUIRE_PINNED")
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"))
}

/// Resolve and verify the `MCAD-Scenarios` checkout root for the current run.
pub fn resolve_verified_root() -> Result<PathBuf, String> {
    let strict = is_strict_pinned();
    let filters = configured_filters();
    validate_gate_filters(strict, &filters)?;
    let explicit = std::env::var_os("OBK_BDD_ROOT");
    resolve_root_with(explicit, strict)
}

/// Resolve a root with explicit override and strictness flag (unit-testable entry point).
pub fn resolve_root_with(explicit: Option<OsString>, strict: bool) -> Result<PathBuf, String> {
    if let Some(raw) = explicit {
        let path = PathBuf::from(raw);
        verify_required(&path, true, strict)?;
        return Ok(path);
    }
    restored_default_checkout()
}

/// Resolve a fixture file inside the verified pinned `MCAD-Scenarios` checkout.
///
/// A file that the snapshot describes but does not have is made by `made_fixtures` (#4402).
/// Outside strict `OBK_BDD_REQUIRE_PINNED=1` runs a fixture missing from the snapshot falls
/// back to the repository's `test-utilities/fixtures`; strict runs never do, because such a
/// fixture is not pinned acceptance evidence.
///
/// # Example
/// ```no_run
/// let root = std::path::Path::new("/tmp/mcad-scenarios");
/// let _ = oblikovati_bdd::snapshot::pinned_fixture_path(root, "fixtures/cad/blank-metric-part.opd");
/// ```
pub fn pinned_fixture_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    pinned_fixture_path_with(root, relative, is_strict_pinned())
}

/// [`pinned_fixture_path`] with an explicit strictness flag (unit-testable entry point).
///
/// # Example
/// ```
/// let root = std::path::Path::new("/nonexistent-root");
/// let err = oblikovati_bdd::snapshot::pinned_fixture_path_with(root, "missing.opd", true).unwrap_err();
/// assert!(err.contains("missing.opd"));
/// ```
pub fn pinned_fixture_path_with(
    root: &Path,
    relative: &str,
    strict: bool,
) -> Result<PathBuf, String> {
    let path = root.join(relative);
    // A fixture can be a directory: a configuration profile or a folder of documents.
    if path.exists() {
        return Ok(path);
    }
    if let Some(made) = crate::made_fixtures::find(relative)? {
        return Ok(made);
    }
    if !strict && let Some(bundled) = bundled_fixture_fallback(relative) {
        return Ok(bundled);
    }
    Err(format!(
        "pinned fixture {relative:?}: missing at {} (strict pinned run: {strict}; expected the \
         file or directory inside the pinned MCAD-Scenarios snapshot)",
        path.display()
    ))
}

fn bundled_fixture_fallback(relative: &str) -> Option<PathBuf> {
    let sub = relative
        .strip_prefix("features/")
        .or_else(|| relative.strip_prefix("fixtures/cad/"))
        .unwrap_or(relative);
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-utilities/fixtures");
    let candidate = base.join(sub);
    candidate.is_file().then_some(candidate)
}

/// Reject ad-hoc filter or diagnostic environment overrides during strict pinned gate runs.
pub fn validate_gate_filters(strict: bool, configured: &[&str]) -> Result<(), String> {
    if strict && !configured.is_empty() {
        return Err(format!(
            "scenario filters {configured:?}: expected an unfiltered pinned gate run"
        ));
    }
    Ok(())
}

/// Return any active BDD filter or diagnostic environment variable names.
pub fn configured_filters() -> Vec<&'static str> {
    [
        "OBK_BDD_DIAGNOSTIC",
        "OBK_BDD_FEATURE",
        "OBK_BDD_SCENARIO",
        "OBK_BDD_AREA",
    ]
    .into_iter()
    .filter(|name| std::env::var_os(name).is_some())
    .collect()
}

/// Verify `root` against `tools/bdd/verify_snapshot.py` whenever strict or default.
pub fn verify_required(root: &Path, explicit: bool, strict: bool) -> Result<(), String> {
    if explicit && !strict {
        return Ok(());
    }
    verify_command(root, false)
}

fn restored_default_checkout() -> Result<PathBuf, String> {
    let slot = RESTORED_CHECKOUT.get_or_init(restore_fresh_snapshot);
    slot.as_ref()
        .map(|s| s.checkout.clone())
        .map_err(Clone::clone)
}

fn restore_fresh_snapshot() -> Result<RestoredSnapshot, String> {
    let dir = tempfile::Builder::new()
        .prefix("oblikovati-bdd-")
        .tempdir()
        .map_err(|e| format!("scenario checkout tempdir: {e}"))?;
    let checkout = dir.path().join("checkout");
    verify_command(&checkout, true)?;
    Ok(RestoredSnapshot {
        _dir: dir,
        checkout,
    })
}

/// Restore or verify a snapshot directory via `tools/bdd/verify_snapshot.py`.
pub fn verify_command(root: &Path, restore: bool) -> Result<(), String> {
    let output = verifier_command(restore).arg(root).output().map_err(|e| {
        format!(
            "scenario source {}: verifier launch failed: {e}",
            root.display()
        )
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "scenario source {}: expected pinned clean checkout: {stderr}",
            root.display()
        ));
    }
    Ok(())
}

fn verifier_command(restore: bool) -> Command {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut cmd = Command::new(python);
    cmd.arg("-B").arg(repo.join("tools/bdd/verify_snapshot.py"));
    if restore {
        cmd.arg("--restore");
    }
    cmd
}
