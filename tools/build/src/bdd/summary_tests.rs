// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the lines that a live run prints at its end.

use super::{PlannedScenario, add_lost_scenarios, failures, print_summary, run_results};
use crate::tree::tests::FixtureTree;

fn report_summary(tree: &FixtureTree, plan: &[PlannedScenario]) -> usize {
    let mut results = run_results(tree.root()).unwrap();
    add_lost_scenarios(&mut results, plan);
    print_summary(tree.root(), &results).unwrap();
    failures(&results)
}

/// The first scenario has a background, and the second one fails in its second step.
const REPORT: &str = r#"[{"uri": "tmp/x/checkout/features/sketch/fillet/scenario.feature", "elements": [
  {"line": 5, "name": "Round", "type": "background", "steps": [{"result": {"status": "passed"}}]},
  {"line": 5, "name": "Round", "type": "scenario", "steps": [{"result": {"status": "passed"}}],
   "after": [{"result": {"status": "passed"}}]},
  {"line": 9, "name": "Undo", "type": "scenario", "steps": [
    {"keyword": "When ", "line": 10, "name": "I undo", "result": {"status": "passed"}},
    {"keyword": "Then ", "line": 11, "name": "it is gone", "result": {"status": "failed",
     "error_message": "Matched: a.rs:3:1\nStep panicked. Captured output: arcs: expected 0,\n got 1"}}
  ]}]}]"#;

#[test]
fn the_summary_has_a_line_for_each_scenario_and_a_total() {
    let tree = FixtureTree::new();
    tree.put("cucumber.json", REPORT);
    assert_eq!(report_summary(&tree, &[]), 1);
    let text = std::fs::read_to_string(tree.root().join("summary.txt")).unwrap();
    let wanted = "PASS sketch/fillet:5 Round
FAIL sketch/fillet:9 Undo | line 11 Then it is gone: failed: arcs: expected 0, got 1
TOTAL sketch/fillet: 1 of 2 passed
";
    assert_eq!(text, wanted);
}

#[test]
fn a_feature_has_the_name_that_the_options_accept() {
    for (path, name) in [
        ("features/sketch/text/scenario.feature", "sketch/text"),
        ("features/solid-model/rib/rib.feature", "solid-model/rib"),
        ("features/drawing/views/crop.feature", "drawing/views/crop"),
    ] {
        assert_eq!(super::short(path), name);
    }
}

#[test]
fn a_planned_scenario_without_a_result_is_a_failure() {
    let tree = FixtureTree::new();
    let lost = PlannedScenario {
        feature: "features/drawing/view.feature".into(),
        line: 3,
        name: "Scale".into(),
    };
    assert_eq!(report_summary(&tree, &[lost]), 1);
    let text = std::fs::read_to_string(tree.root().join("summary.txt")).unwrap();
    assert!(
        text.starts_with("FAIL drawing/view:3 Scale | no result"),
        "{text}"
    );
}
