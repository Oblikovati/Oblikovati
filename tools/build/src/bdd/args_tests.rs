// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the feature and job options of `cargo xtask bdd run`.

use super::{BddArea, FeatureChoice, parse_run};

fn choice(area: BddArea, feature: Option<&str>) -> FeatureChoice {
    FeatureChoice {
        area,
        feature: feature.map(str::to_owned),
    }
}

#[test]
fn each_feature_belongs_to_the_area_before_it() {
    let line = "--area sketch --feature fillet --feature trim --area drawing --jobs 8";
    let options = parse_run(&line.split(' ').collect::<Vec<_>>()).unwrap();
    let wanted = [
        choice(BddArea::Sketch, Some("fillet")),
        choice(BddArea::Sketch, Some("trim")),
        choice(BddArea::Drawing, None),
    ];
    assert_eq!(options.choices, wanted);
    assert_eq!(options.jobs, Some(8));
}

#[test]
fn a_feature_before_the_only_area_is_still_correct() {
    let options = parse_run(&["--feature", "fillet", "--area", "sketch"]).unwrap();
    assert_eq!(options.choices, [choice(BddArea::Sketch, Some("fillet"))]);
    assert!(!options.uses_queue());
    let refusal = parse_run(&["--feature", "fillet"]).unwrap_err();
    assert!(refusal.contains("fillet"), "{refusal}");
}

#[test]
fn a_baseline_uses_the_queue_and_a_comparison_does_not_need_it() {
    let parse = |line: &str| parse_run(&line.split(' ').collect::<Vec<_>>());
    let options = parse("--area sketch --feature fillet --baseline HEAD").unwrap();
    assert_eq!(options.baseline.as_deref(), Some("HEAD"));
    assert!(options.uses_queue());
    let options = parse("--area sketch --feature fillet --compare 7719d60a61").unwrap();
    assert_eq!(options.compare.as_deref(), Some("7719d60a61"));
    assert!(!options.uses_queue());
    assert!(parse("--area sketch --baseline").is_err());
}

#[test]
fn jobs_need_a_number_and_private_displays() {
    for wrong in ["0", "many"] {
        let refusal = parse_run(&["--area", "sketch", "--jobs", wrong]).unwrap_err();
        assert!(refusal.contains(wrong), "{refusal}");
    }
    let shared: [&[&str]; 3] = [
        &["--area", "sketch", "--jobs", "2", "--desktop"],
        &["--area", "sketch", "--jobs", "2", "--compositor", "atspi"],
        &["--test", "live_click", "--jobs", "2"],
    ];
    for arguments in shared {
        assert!(parse_run(arguments).unwrap_err().contains("--jobs"));
    }
}
