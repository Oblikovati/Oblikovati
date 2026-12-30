// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for uniform fail-closed strictly `>80%` production line coverage (`#4308`).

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
fn every_non_bdd_crate_enforces_strictly_above_eighty_percent() {
    let root = Path::new("/repo");
    let ws = make_metadata(
        root,
        &[
            ("oblikovati-gui", "crates/gui"),
            ("oblikovati-head", "crates/head"),
            ("oblikovati-new-bc", "crates/new-bc"),
        ],
    );
    for (name, rel) in [
        ("oblikovati-gui", "crates/gui"),
        ("oblikovati-head", "crates/head"),
        ("oblikovati-new-bc", "crates/new-bc"),
    ] {
        let pkgs = vec![name.into()];
        let at_eighty = cov_json(&[
            (&format!("/repo/{rel}/src/lib.rs"), 80, 100),
            (&format!("/repo/{rel}/src/tests.rs"), 500, 500),
        ]);
        let err = check_packages_coverage(&at_eighty, &ws, &pkgs).unwrap_err();
        assert!(err.contains("strictly greater than 80%"), "{name}: {err}");

        let above_eighty = cov_json(&[(&format!("/repo/{rel}/src/lib.rs"), 81, 100)]);
        let metrics = check_packages_coverage_metrics(&above_eighty, &ws, &pkgs).unwrap();
        assert_eq!(metrics.get(name), Some(&81.0));
    }
}

#[test]
fn missing_coverage_files_fail_closed() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-head", "crates/head")]);
    let pkgs = vec!["oblikovati-head".into()];
    let empty = cov_json(&[]);
    let err = check_packages_coverage(&empty, &ws, &pkgs).unwrap_err();
    assert!(err.contains("strictly greater than 80%"), "{err}");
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

/// The files that `#[cfg(test)] mod name;` (with or without `#[path = "..."]`) lines of `source` name.
fn test_module_files(path: &Path, source: &str) -> Vec<std::path::PathBuf> {
    let parent = path.parent().unwrap();
    let folder = match path.file_stem().and_then(|stem| stem.to_str()) {
        Some("mod" | "lib" | "main") => parent.to_owned(),
        _ => path.with_extension(""),
    };
    let mut found = Vec::new();
    for after in source.split("#[cfg(test)]\n").skip(1) {
        let mut custom_path = None;
        let mut module_line = None;
        for line in after.lines().map(str::trim) {
            if let Some(rest) = line.strip_prefix("#[path") {
                if let Some(quoted) = rest.split('"').nth(1) {
                    custom_path = Some(parent.join(quoted));
                }
            } else if !line.starts_with("#[") {
                module_line = Some(line);
                break;
            }
        }
        let Some(module) = module_line.and_then(|line| line.strip_suffix(';')) else {
            continue;
        };
        if let Some(file) = custom_path {
            found.push(file);
        } else if let Some(name) = module.rsplit_once("mod ").map(|it| it.1) {
            found.push(folder.join(format!("{name}.rs")));
        }
    }
    found.retain(|file| file.is_file());
    found
}

/// A test helper that the filter does not know counts as covered production code (#4308).
#[test]
fn each_test_module_of_the_workspace_is_a_test_source() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut open = vec![crates.clone()];
    let (mut checked, mut unknown) = (0, Vec::new());
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if path.is_dir() && !name.starts_with("bdd") && name != "target" {
                open.push(path);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                let files = test_module_files(&path, &std::fs::read_to_string(&path).unwrap());
                checked += files.len();
                unknown.extend(
                    files
                        .into_iter()
                        .filter(|file| !is_test_source(&crates, file)),
                );
            }
        }
    }
    assert!(
        checked > 50,
        "expected the test modules of the crates, got {checked}"
    );
    assert!(
        unknown.is_empty(),
        "expected test_*.rs or *_tests.rs, got {unknown:?}"
    );
}
