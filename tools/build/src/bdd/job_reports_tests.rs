// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the join of the job reports.

use super::{join_job_reports, read_json};
use crate::tree::tests::FixtureTree;
use serde_json::json;

fn put_job(tree: &FixtureTree, job: &str, line: usize, changed: bool) {
    let uri = format!("tmp/{job}/checkout/features/sketch/fillet/scenario.feature");
    let elements =
        json!([{"line": line, "type": "background"}, {"line": line, "type": "scenario"}]);
    let report = json!([{"uri": uri, "elements": elements}]);
    let summary = json!({"area": "sketch", "passed_steps": line, "failed_steps": 1,
        "provenance_entries": [{"action": job}]});
    let suite = format!("<?xml?><testsuites><testsuite name=\"{job}\"/></testsuites>");
    let revision = json!({"before": {"commit": "8197edb"}, "source_changed": changed});
    for (name, text) in [
        ("cucumber.json", report.to_string()),
        ("sketch-run-summary.json", summary.to_string()),
        ("junit.xml", suite),
        ("source-revision.json", revision.to_string()),
        ("scenarios/steps/view.png", job.to_owned()),
        (
            &format!("scenarios/round-{line}/final/final.png"),
            job.to_owned(),
        ),
    ] {
        tree.put(&format!("jobs/{job}/{name}"), &text);
    }
}

#[test]
fn the_joined_report_has_one_feature_with_its_scenarios_in_source_order() {
    let tree = FixtureTree::new();
    put_job(&tree, "a", 20, false);
    put_job(&tree, "b", 5, true);
    let jobs = ["a", "b", "without-scenario"].map(|job| tree.root().join("jobs").join(job));
    join_job_reports(tree.root(), &jobs).unwrap();
    let read = |name: &str| read_json(&tree.root().join(name)).unwrap();
    let features = read("cucumber.json");
    assert_eq!(features.as_array().unwrap().len(), 1);
    let elements = features[0]["elements"].as_array().unwrap();
    let order: Vec<_> = elements
        .iter()
        .map(|one| (&one["line"], &one["type"]))
        .collect();
    let wanted = [5, 20].map(|line| [(line, "background"), (line, "scenario")]);
    assert_eq!(json!(order), json!(wanted.concat()));
    let summary = read("sketch-run-summary.json");
    assert_eq!(summary["passed_steps"], 25);
    assert_eq!(summary["provenance_entries"].as_array().unwrap().len(), 2);
    assert_eq!(read("source-revision.json")["source_changed"], true);
}

#[test]
fn the_pictures_and_the_test_suites_of_all_jobs_stay() {
    let tree = FixtureTree::new();
    put_job(&tree, "a", 20, false);
    put_job(&tree, "b", 5, false);
    let jobs = ["a", "b"].map(|job| tree.root().join("jobs").join(job));
    join_job_reports(tree.root(), &jobs).unwrap();
    let read = |name: &str| std::fs::read_to_string(tree.root().join(name)).unwrap();
    let suites = r#"<testsuites><testsuite name="a"/><testsuite name="b"/></testsuites>"#;
    assert!(read("junit.xml").ends_with(suites));
    assert_eq!(read("scenarios/round-20/final/final.png"), "a");
    assert_eq!(read("scenarios/round-5/final/final.png"), "b");
    assert_eq!(read("scenarios/steps/view.png"), "a");
    assert_eq!(read("jobs/b/scenarios/steps/view.png"), "b");
}
