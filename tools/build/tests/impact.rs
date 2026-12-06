// SPDX-License-Identifier: GPL-2.0-only
//! Unit and integration tests for Git-diff & reverse Cargo DAG impact classification (`impact.rs`).

use oblikovati_build::impact::{
    CrateNode, ImpactReport, WorkspaceGraph, classify, load_workspace_graph,
};
use std::{collections::BTreeMap, path::Path, process::Command};

fn node(name: &str, rel_dir: &str, requires_display: bool, deps: &[&str]) -> (String, CrateNode) {
    (
        name.to_owned(),
        CrateNode {
            name: name.to_owned(),
            rel_dir: rel_dir.to_owned(),
            requires_display,
            forward_deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        },
    )
}

fn sample_workspace_graph() -> WorkspaceGraph {
    WorkspaceGraph::from_nodes(BTreeMap::from([
        node("oblikovati-foundation", "crates/foundation", false, &[]),
        node(
            "oblikovati-parameters",
            "crates/parameters",
            false,
            &["oblikovati-foundation"],
        ),
        node(
            "oblikovati-sketch",
            "crates/sketch",
            false,
            &["oblikovati-foundation", "oblikovati-parameters"],
        ),
        node(
            "oblikovati-viewport",
            "crates/viewport",
            true,
            &["oblikovati-foundation"],
        ),
        node(
            "oblikovati-head",
            "crates/head",
            true,
            &["oblikovati-viewport", "oblikovati-sketch"],
        ),
        node(
            "oblikovati-web",
            "crates/web",
            false,
            &["oblikovati-viewport"],
        ),
        node("oblikovati-build", "tools/build", false, &[]),
    ]))
}

#[test]
fn markdown_only_changes_require_zero_cargo_builds() {
    let graph = sample_workspace_graph();
    let changed = vec![
        "README.md".into(),
        "architecture/decisions/0048-bc-architecture.md".into(),
        "CHANGELOG.md".into(),
    ];
    let report = classify(&graph, "origin/rust-work", &changed);
    assert!(report.docs_only);
    assert!(!report.full_workspace);
    assert!(report.headless_crates.is_empty());
    assert!(report.display_crates.is_empty());
    assert!(!report.wasm_impacted);
    assert!(report.all_crates().is_empty());
}

#[test]
fn leaf_crate_edit_selects_only_reverse_dependents_and_partitions_display() {
    let graph = sample_workspace_graph();
    let changed = vec!["crates/sketch/src/solver.rs".into()];
    let report = classify(&graph, "origin/rust-work", &changed);
    assert!(!report.docs_only);
    assert!(!report.full_workspace);
    assert_eq!(report.directly_changed_crates, ["oblikovati-sketch"]);
    assert_eq!(report.headless_crates, ["oblikovati-sketch"]);
    assert_eq!(report.display_crates, ["oblikovati-head"]);
    assert!(!report.wasm_impacted);
}

#[test]
fn shared_foundation_edit_propagates_across_reverse_dag_and_flags_wasm() {
    let graph = sample_workspace_graph();
    let changed = vec!["crates/foundation/src/id.rs".into()];
    let report = classify(&graph, "origin/rust-work", &changed);
    assert!(!report.docs_only);
    assert!(!report.full_workspace);
    assert_eq!(
        report.headless_crates,
        [
            "oblikovati-foundation",
            "oblikovati-parameters",
            "oblikovati-sketch",
            "oblikovati-web"
        ]
    );
    assert_eq!(
        report.display_crates,
        ["oblikovati-head", "oblikovati-viewport"]
    );
    assert!(report.wasm_impacted);
}

#[test]
fn lockfile_workspace_and_build_tool_edits_escalate_to_full_workspace() {
    let graph = sample_workspace_graph();
    for trigger in [
        "Cargo.lock",
        "Cargo.toml",
        ".cargo/config.toml",
        ".config/nextest.toml",
        "release.toml",
        "tools/build/src/impact.rs",
    ] {
        let report = classify(&graph, "origin/rust-work", &[trigger.into()]);
        assert!(report.full_workspace, "expected escalation for {trigger}");
        assert!(!report.docs_only);
        assert!(report.wasm_impacted);
        assert_eq!(report.all_crates().len(), graph.nodes.len());
        assert!(!report.escalation_reasons.is_empty());
    }
}

#[test]
fn unclassified_non_doc_non_crate_files_fail_closed_to_full_workspace() {
    let graph = sample_workspace_graph();
    for trigger in [
        ".github/workflows/ci.yml",
        ".github/actions/setup/action.yml",
        ".jscpd.json",
        ".markdownlint-cli2.jsonc",
        "package.json",
        "package-lock.json",
        ".githooks/pre-commit",
        "tools/with-xvfb.sh",
        "tools/git/commit_message.py",
        "tools/bdd/runner.rs",
        "architecture/rust-port/behavior-parity.json",
    ] {
        let report = classify(&graph, "origin/rust-work", &[trigger.into()]);
        assert!(
            report.full_workspace,
            "expected fail-closed escalation for {trigger}"
        );
        assert!(!report.docs_only);
        assert!(report.wasm_impacted);
        assert_eq!(report.all_crates().len(), graph.nodes.len());
        assert!(
            report
                .escalation_reasons
                .iter()
                .any(|reason| reason.contains(trigger)),
            "expected escalation reason citing {trigger}, got {:?}",
            report.escalation_reasons
        );
    }
}

#[test]
fn web_asset_edits_select_oblikovati_web_and_flag_wasm_without_full_escalation() {
    let graph = sample_workspace_graph();
    let report = classify(&graph, "origin/rust-work", &["web/index.html".into()]);
    assert!(!report.docs_only);
    assert!(!report.full_workspace);
    assert!(report.wasm_impacted);
    assert_eq!(report.directly_changed_crates, ["oblikovati-web"]);
    assert_eq!(report.all_crates(), ["oblikovati-web"]);
}

#[test]
fn live_workspace_metadata_classifies_foundation_docs_and_cli_json() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let graph = load_workspace_graph(&repo_root).unwrap();
    let foundation = classify(
        &graph,
        "origin/rust-work",
        &["crates/foundation/src/lib.rs".into()],
    );
    assert!(
        foundation
            .headless_crates
            .contains(&"oblikovati-sketch".to_owned())
    );
    assert!(foundation.wasm_impacted);
    let md_only = classify(&graph, "origin/rust-work", &["AGENTS.md".into()]);
    assert!(md_only.docs_only && md_only.all_crates().is_empty());

    let output = Command::new(env!("CARGO_BIN_EXE_oblikovati-build"))
        .args(["affected", "--base", "HEAD", "--json"])
        .current_dir(&repo_root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "affected --json failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: ImpactReport = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed.base_ref, "HEAD");
}
