// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the plan and the claims of the parallel scenario queue.

use crate::scenario_queue::{SelectedFeature, claim_next, plan_scenarios};
use std::path::Path;

const OUTLINE: &str = "Feature: Round
  Scenario: Make one
    Given a part
  Scenario Outline: Make <size>
    Given a part of <size>
    Examples:
      | size |
      | 2    |
      | 3    |
";

fn source_with(files: &[&str]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    for name in files {
        let path = root.path().join("features").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, OUTLINE).unwrap();
    }
    root
}

fn select(area: &str, feature: Option<&str>) -> SelectedFeature {
    SelectedFeature {
        area: area.into(),
        feature: feature.map(str::to_owned),
    }
}

fn plan_of(root: &Path, selection: &[SelectedFeature], text: Option<&str>) -> Vec<String> {
    let plan = plan_scenarios(root, selection, text).unwrap();
    let label = |one: &crate::scenario_queue::QueuedScenario| {
        format!("{}:{} {}", one.feature, one.line, one.name)
    };
    plan.iter().map(label).collect()
}

#[test]
fn the_plan_has_each_example_of_an_outline_one_time() {
    let root = source_with(&["sketch/fillet/a.feature", "drawing/view/b.feature"]);
    let selection = [
        select("sketch", Some("fillet")),
        select("drawing", None),
        select("drawing", Some("view")),
    ];
    let plan = plan_of(root.path(), &selection, None);
    let names = ["2 Make one", "8 Make 2", "9 Make 3"];
    let wanted: Vec<String> = ["sketch/fillet/a", "drawing/view/b"]
        .iter()
        .flat_map(|file| names.map(|name| format!("features/{file}.feature:{name}")))
        .collect();
    assert_eq!(plan, wanted);
    let one = plan_of(root.path(), &selection[..1], Some(" make 3 "));
    assert_eq!(one, ["features/sketch/fillet/a.feature:9 Make 3"]);
}

#[test]
fn a_wrong_feature_name_is_refused() {
    let root = source_with(&["sketch/fillet/a.feature"]);
    let refusal = plan_scenarios(root.path(), &[select("sketch", Some("filet"))], None);
    assert!(refusal.unwrap_err().contains("filet"));
}

#[test]
fn two_jobs_never_get_the_same_scenario() {
    let folder = tempfile::tempdir().unwrap();
    let claims = |_| {
        let path = folder.path().to_path_buf();
        std::thread::spawn(move || {
            std::iter::from_fn(|| claim_next(&path, 40).unwrap()).collect::<Vec<_>>()
        })
    };
    let jobs: Vec<_> = (0..4).map(claims).collect();
    let mut all: Vec<usize> = jobs
        .into_iter()
        .flat_map(|job| job.join().unwrap())
        .collect();
    all.sort_unstable();
    assert_eq!(all, (0..40).collect::<Vec<_>>());
}
