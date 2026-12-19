// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for explicit desktop binary resolution in `binary_locator`.

use crate::binary_locator::resolve_explicit_binary;
use std::fs;

#[test]
fn obk_bdd_bin_takes_precedence_over_desktop_binary() {
    let dir = tempfile::tempdir().expect("tempdir");
    let primary = dir.path().join("primary-bin");
    let fallback = dir.path().join("desktop-bin");
    fs::write(&primary, b"bin").expect("write primary");
    fs::write(&fallback, b"bin").expect("write fallback");

    let resolved = resolve_explicit_binary(|var| match var {
        "OBK_BDD_BIN" => Some(primary.to_string_lossy().into_owned()),
        "OBK_BDD_DESKTOP_BINARY" => Some(fallback.to_string_lossy().into_owned()),
        _ => None,
    });
    assert_eq!(resolved, Some(Ok(primary)));
}

#[test]
fn falls_back_to_obk_bdd_desktop_binary_when_obk_bdd_bin_unset() {
    let dir = tempfile::tempdir().expect("tempdir");
    let fallback = dir.path().join("desktop-bin");
    fs::write(&fallback, b"bin").expect("write fallback");

    let resolved = resolve_explicit_binary(|var| match var {
        "OBK_BDD_DESKTOP_BINARY" => Some(fallback.to_string_lossy().into_owned()),
        _ => None,
    });
    assert_eq!(resolved, Some(Ok(fallback)));
}

#[test]
fn missing_explicit_binary_reports_var_and_expected_shape() {
    let missing = "/nonexistent/oblikovati-sealed-desktop";
    let err =
        resolve_explicit_binary(|var| (var == "OBK_BDD_DESKTOP_BINARY").then(|| missing.into()))
            .expect("explicit var set")
            .expect_err("missing path must fail");
    assert!(err.contains("OBK_BDD_DESKTOP_BINARY"), "{err}");
    assert!(err.contains(missing), "{err}");
    assert!(err.contains("expected an existing file"), "{err}");
}

#[test]
fn returns_none_when_neither_env_var_is_set() {
    assert_eq!(resolve_explicit_binary(|_| None), None);
}
