// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for fail-closed >80% coverage defaults, required M50 subtrees, and #4298 floors.

use super::*;
use crate::cargo_tree::Package;
use serde_json::json;

fn make_metadata(root: &Path, crates: &[(&str, &str)]) -> Metadata {
    let packages: Vec<Package> = crates
        .iter()
        .map(|(name, rel)| Package {
            id: format!("path+file://{}/{rel}#{name}@0.1.0", root.display()),
            name: (*name).into(),
            manifest_path: root.join(rel).join("Cargo.toml"),
            license: None,
            dependencies: Vec::new(),
            targets: Vec::new(),
        })
        .collect();
    let workspace_members = packages.iter().map(|p| p.id.clone()).collect();
    Metadata {
        workspace_root: root.to_path_buf(),
        workspace_members,
        packages,
    }
}

fn cov_json(entries: &[(&str, u64, u64)]) -> String {
    let files: Vec<_> = entries
        .iter()
        .map(|(path, covered, count)| {
            json!({
                "filename": path,
                "summary": { "lines": { "covered": covered, "count": count } }
            })
        })
        .collect();
    json!({ "data": [{ "files": files }] }).to_string()
}

#[test]
fn unknown_or_new_crate_defaults_strictly_above_eighty_percent() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-new-bc", "crates/new-bc")]);
    let pkgs = vec!["oblikovati-new-bc".into()];

    let at_eighty = cov_json(&[("/repo/crates/new-bc/src/lib.rs", 80, 100)]);
    let err = check_packages_coverage(&at_eighty, &ws, &pkgs).unwrap_err();
    assert!(err.contains("strictly greater than 80%"), "{err}");

    let above_eighty = cov_json(&[("/repo/crates/new-bc/src/lib.rs", 81, 100)]);
    let metrics = check_packages_coverage_metrics(&above_eighty, &ws, &pkgs).unwrap();
    assert_eq!(metrics.get("oblikovati-new-bc"), Some(&81.0));
}

#[test]
fn gui_declarative_subtree_regression_fails_even_when_whole_crate_passes_floor() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-gui", "crates/gui")]);
    let pkgs = vec!["oblikovati-gui".into()];

    let regressed = cov_json(&[
        ("/repo/crates/gui/src/legacy.rs", 500, 1000),
        ("/repo/crates/gui/src/declarative/shell.rs", 80, 100),
        ("/repo/crates/gui/src/declarative/tests.rs", 500, 500),
    ]);
    let err = check_packages_coverage(&regressed, &ws, &pkgs).unwrap_err();
    assert!(
        err.contains("oblikovati-gui::src/declarative")
            && err.contains("strictly greater than 80%"),
        "{err}"
    );

    let healthy = cov_json(&[
        ("/repo/crates/gui/src/legacy.rs", 350, 1000),
        ("/repo/crates/gui/src/declarative/shell.rs", 85, 100),
    ]);
    let metrics = check_packages_coverage_metrics(&healthy, &ws, &pkgs).unwrap();
    assert_eq!(metrics.get("oblikovati-gui::src/declarative"), Some(&85.0));
}

#[test]
fn head_runtime_subtree_regression_or_missing_files_fails_closed() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-head", "crates/head")]);
    let pkgs = vec!["oblikovati-head".into()];

    let regressed = cov_json(&[
        ("/repo/crates/head/src/owner.rs", 600, 1000),
        ("/repo/crates/head/src/runtime/mod.rs", 79, 100),
        ("/repo/crates/head/src/runtime/tests/unit.rs", 400, 400),
    ]);
    let err = check_packages_coverage(&regressed, &ws, &pkgs).unwrap_err();
    assert!(
        err.contains("oblikovati-head::src/runtime") && err.contains("strictly greater than 80%"),
        "{err}"
    );

    let missing_runtime = cov_json(&[("/repo/crates/head/src/owner.rs", 500, 1000)]);
    let err = check_packages_coverage(&missing_runtime, &ws, &pkgs).unwrap_err();
    assert!(err.contains("oblikovati-head::src/runtime"), "{err}");

    let healthy = cov_json(&[
        ("/repo/crates/head/src/owner.rs", 390, 1000),
        ("/repo/crates/head/src/runtime/mod.rs", 90, 100),
    ]);
    let metrics = check_packages_coverage_metrics(&healthy, &ws, &pkgs).unwrap();
    assert_eq!(metrics.get("oblikovati-head::src/runtime"), Some(&90.0));
}

#[test]
fn legacy_strangler_floor_rejects_drop_below_frozen_floor() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-model", "crates/model")]);
    let pkgs = vec!["oblikovati-model".into()];

    let dropped = cov_json(&[("/repo/crates/model/src/lib.rs", 67, 100)]);
    let err = check_packages_coverage(&dropped, &ws, &pkgs).unwrap_err();
    assert!(err.contains("#4298"), "{err}");

    let at_floor = cov_json(&[("/repo/crates/model/src/lib.rs", 68, 100)]);
    assert!(check_packages_coverage(&at_floor, &ws, &pkgs).is_ok());
}

#[test]
fn excludes_tests_prefixed_files_and_test_suffix_dirs_while_keeping_production_files() {
    let pkg = Path::new("/repo/crates/part");
    for excluded in [
        "/repo/crates/part/src/feature/surfacing_feature/tests_ext.rs",
        "/repo/crates/part/src/feature/surfacing_feature/tests_s1_s28.rs",
        "/repo/crates/part/src/surfacing/trim_extend/tests_uv_notch.rs",
        "/repo/crates/part/src/part_update/freshness_tests/fakes.rs",
        "/repo/crates/part/src/kernel/edge_test/helper.rs",
    ] {
        assert!(
            is_test_source(pkg, Path::new(excluded)),
            "expected {excluded} to be excluded from production coverage"
        );
    }
    for included in [
        "/repo/crates/part/src/lib.rs",
        "/repo/crates/part/src/surfacing/trim_extend/mod.rs",
        "/repo/crates/part/src/contest_solver.rs",
        "/repo/crates/part/src/attestation.rs",
    ] {
        assert!(
            !is_test_source(pkg, Path::new(included)),
            "expected production file {included} to be included in coverage"
        );
    }

    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-part", "crates/part")]);
    let pkgs = vec!["oblikovati-part".into()];
    let inflated = cov_json(&[
        ("/repo/crates/part/src/lib.rs", 70, 100),
        (
            "/repo/crates/part/src/feature/surfacing_feature/tests_ext.rs",
            500,
            500,
        ),
        (
            "/repo/crates/part/src/feature/surfacing_feature/tests_s1_s28.rs",
            500,
            500,
        ),
    ]);
    let err = check_packages_coverage(&inflated, &ws, &pkgs).unwrap_err();
    assert!(
        err.contains("70/100"),
        "expected 70/100 without test inflation, got: {err}"
    );
}
