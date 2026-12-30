// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the files that keep the live results of a commit.

use super::{
    ResultStore, StoredRun, history_of, is_below, known_plan, last_results, stored_results,
};
use crate::{
    bdd::summary::{PlannedScenario, Results, ScenarioResult},
    tree::tests::FixtureTree,
};

const FILLET: &str = "features/sketch/fillet/scenario.feature";
const TRIM: &str = "features/sketch/trim/scenario.feature";

fn planned(feature: &str, line: u64, name: &str) -> PlannedScenario {
    PlannedScenario {
        feature: feature.into(),
        line,
        name: name.into(),
    }
}

fn run_of(selection: &str, failure: Option<&str>) -> StoredRun {
    let result = ScenarioResult {
        name: "Round".into(),
        failure: failure.map(str::to_owned),
    };
    let results = Results::from([((FILLET.to_owned(), 3), result)]);
    StoredRun {
        selection: vec![selection.into()],
        scenario: None,
        plan: vec![planned(FILLET, 3, "Round"), planned(TRIM, 5, "Cut")],
        results: stored_results(&results),
    }
}

#[test]
fn the_store_keeps_each_run_of_one_commit_in_its_order() {
    let tree = FixtureTree::new();
    let store = |commit: &str| ResultStore::new(tree.root(), commit, "8197edb");
    assert!(store("a").runs().unwrap().is_empty());
    store("a").add(&run_of("sketch", Some("no arc"))).unwrap();
    store("a").add(&run_of("sketch", None)).unwrap();
    store("b").add(&run_of("sketch", None)).unwrap();
    let history = history_of(&store("a").runs().unwrap());
    let key = (FILLET.to_owned(), 3);
    let failures: Vec<_> = history[&key].iter().map(|one| &one.failure).collect();
    assert_eq!(failures, [&Some("no arc".to_owned()), &None]);
    assert_eq!(last_results(&history)[&key].failure, None);
}

#[test]
fn a_run_of_an_area_knows_the_plan_of_each_feature() {
    let runs = [run_of("sketch", None)];
    let plan = |wanted: &str, text: Option<&str>| {
        let plan = known_plan(&runs, &[wanted.to_owned()], text)?;
        Some(plan.iter().map(|one| one.line).collect::<Vec<_>>())
    };
    assert_eq!(plan("sketch", None), Some(vec![3, 5]));
    assert_eq!(plan("sketch/trim", None), Some(vec![5]));
    assert_eq!(plan("sketch", Some(" round ")), Some(vec![3]));
    assert_eq!(plan("sketch/trim", Some("round")), None);
    assert_eq!(plan("sketch3d", None), None);
}

#[test]
fn a_run_of_a_part_of_a_feature_does_not_know_its_plan() {
    let mut run = run_of("sketch/fillet", None);
    run.scenario = Some("Round".into());
    assert!(known_plan(&[run], &["sketch/fillet".to_owned()], None).is_none());
}

#[test]
fn a_longer_name_is_not_below_a_feature() {
    assert!(is_below("sketch/fillet/scenario.feature", "sketch/fillet"));
    assert!(is_below("drawing/views/crop.feature", "drawing/views/crop"));
    assert!(!is_below(
        "sketch/fillet-3d/scenario.feature",
        "sketch/fillet"
    ));
}
