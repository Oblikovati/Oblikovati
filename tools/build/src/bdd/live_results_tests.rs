// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the shared results in a real Git repository.

use super::LiveResults;
use crate::{
    bdd::{args::parse_run, summary::PlannedScenario},
    process::{BuildResult, Runner, SystemRunner},
    tree::tests::FixtureTree,
};

const FEATURE: &str = "features/sketch/fillet/scenario.feature";
const RUN: &str = "--area sketch --feature fillet";

fn git(tree: &FixtureTree, line: &str) -> String {
    let arguments: Vec<&str> = line.split(' ').collect();
    SystemRunner.output(tree.root(), "git", &arguments).unwrap()
}

/// A repository with one commit and the reports of a run with one pass.
fn repository() -> (FixtureTree, FixtureTree) {
    let (tree, reports) = (FixtureTree::new(), FixtureTree::new());
    tree.put(super::PIN, r#"{"snapshot_commit": "8197edb"}"#);
    git(&tree, "init -q");
    git(&tree, "add .");
    commit(&tree);
    let steps = r#"[{"result": {"status": "passed"}}]"#;
    let elements = format!(r#"[{{"line": 3, "name": "Round", "steps": {steps}}}]"#);
    let report = format!(r#"[{{"uri": "{FEATURE}", "elements": {elements}}}]"#);
    reports.put("cucumber.json", &report);
    let revision = r#"{"before": {"commit": "8197edb", "dirty": false}, "source_changed": false}"#;
    reports.put("source-revision.json", revision);
    (tree, reports)
}

fn commit(tree: &FixtureTree) {
    let identity = "-c user.name=t -c user.email=t@example.com -c commit.gpgsign=false";
    git(
        tree,
        &format!("{identity} -c core.hooksPath=/dev/null commit -q --allow-empty -m one"),
    );
}

fn open(tree: &FixtureTree, line: &str) -> BuildResult<LiveResults> {
    let options = parse_run(&line.split(' ').collect::<Vec<_>>())?;
    LiveResults::open((tree.root(), &SystemRunner), &options, &|_| None)
}

fn planned(line: u64) -> PlannedScenario {
    PlannedScenario {
        feature: FEATURE.into(),
        line,
        name: "Round".into(),
    }
}

fn close(tree: &FixtureTree, live: &LiveResults, reports: &FixtureTree, lines: &[u64]) -> usize {
    let plan: Vec<_> = lines.iter().copied().map(planned).collect();
    live.close((tree.root(), &SystemRunner), reports.root(), &plan)
        .unwrap()
}

fn has_answer(tree: &FixtureTree, name: &str) -> BuildResult<bool> {
    let live = open(tree, &format!("{RUN} --baseline {name}"))?;
    Ok(live.complete().is_some())
}

#[test]
fn a_normal_run_of_a_clean_commit_gives_the_next_baseline() {
    let (tree, reports) = repository();
    assert!(!has_answer(&tree, "HEAD").unwrap());
    let live = open(&tree, RUN).unwrap();
    assert_eq!(close(&tree, &live, &reports, &[3]), 0);
    assert!(has_answer(&tree, "HEAD").unwrap());
    commit(&tree);
    assert!(!has_answer(&tree, "HEAD").unwrap());
    assert!(has_answer(&tree, "HEAD~1").unwrap());
}

#[test]
fn a_changed_tree_reads_a_baseline_and_does_not_store_a_result() {
    let (tree, reports) = repository();
    tree.put("new.rs", "fn new() {}");
    let refusal = has_answer(&tree, "HEAD").unwrap_err();
    assert!(refusal.contains("new.rs"), "{refusal}");
    let live = open(&tree, RUN).unwrap();
    close(&tree, &live, &reports, &[3]);
    std::fs::remove_file(tree.root().join("new.rs")).unwrap();
    assert!(!has_answer(&tree, "HEAD").unwrap());
    let live = open(&tree, RUN).unwrap();
    close(&tree, &live, &reports, &[3]);
    tree.put("new.rs", "fn new() {}");
    assert!(has_answer(&tree, "HEAD").unwrap());
}

#[test]
fn an_edit_during_the_run_makes_the_result_unknown() {
    let (tree, reports) = repository();
    let live = open(&tree, RUN).unwrap();
    commit(&tree);
    close(&tree, &live, &reports, &[3]);
    assert!(!has_answer(&tree, "HEAD").unwrap());
    assert!(has_answer(&tree, "HEAD~1").is_err());
}

#[test]
fn a_scenario_without_a_result_stays_absent_in_the_store() {
    let (tree, reports) = repository();
    let live = open(&tree, RUN).unwrap();
    assert_eq!(close(&tree, &live, &reports, &[3, 9]), 1);
    let next = open(&tree, &format!("{RUN} --baseline HEAD")).unwrap();
    assert!(next.complete().is_none());
    let known: Vec<_> = next.known().into_keys().map(|(_, line)| line).collect();
    assert_eq!(known, [3]);
}

#[test]
fn a_special_run_has_no_baseline() {
    let (tree, _) = repository();
    for flag in ["--diagnostic", "--root /scenarios"] {
        let refusal = open(&tree, &format!("{RUN} --baseline HEAD {flag}"));
        let refusal = refusal.err().unwrap();
        assert!(refusal.contains(&flag[..6]), "{refusal}");
    }
}
