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
            ("oblikovati-head", "crates/head"),
            ("oblikovati-new-bc", "crates/new-bc"),
        ],
    );
    for (name, rel) in [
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
fn gui_wave8e_transition_floor_blocks_regression() {
    let root = Path::new("/repo");
    let ws = make_metadata(root, &[("oblikovati-gui", "crates/gui")]);
    let pkgs = vec!["oblikovati-gui".into()];
    let below = cov_json(&[("/repo/crates/gui/src/lib.rs", 34, 100)]);
    let err = check_packages_coverage(&below, &ws, &pkgs).unwrap_err();
    assert!(err.contains("#4308"), "{err}");
    let at_floor = cov_json(&[("/repo/crates/gui/src/lib.rs", 35, 100)]);
    assert!(check_packages_coverage(&at_floor, &ws, &pkgs).is_ok());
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
