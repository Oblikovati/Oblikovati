// SPDX-License-Identifier: GPL-2.0-only
//! Strict black-box Tier-3 BDD runner tests (T11 #4274).

use oblikovati_bdd::{
    BddArea, InputProvenance, discover_area_features, pump_until, run_blackbox_cucumber,
    selected_areas_from_env,
};
use std::path::Path;

#[test]
fn bdd_runner_defaults_to_all_three_areas_and_enforces_provenance_and_bounded_pump() {
    assert_eq!(
        BddArea::ALL,
        &[BddArea::Application, BddArea::Sketch, BddArea::SolidModel]
    );
    let areas = selected_areas_from_env().unwrap();
    assert!(areas.contains(&BddArea::Application));
    assert!(areas.contains(&BddArea::Sketch));
    assert!(areas.contains(&BddArea::SolidModel));

    // Synthetic event injection is strictly rejected in acceptance runs.
    assert!(
        InputProvenance::NativeOs
            .assert_acceptance_allowed()
            .is_ok()
    );
    assert!(
        InputProvenance::CliBlackBox
            .assert_acceptance_allowed()
            .is_ok()
    );
    assert!(
        InputProvenance::Synthetic
            .assert_acceptance_allowed()
            .is_err()
    );

    // Bounded pump_until succeeds when predicate holds and fails deterministically on timeout.
    let counter = std::cell::Cell::new(0usize);
    let frames = pump_until(
        10,
        |_| counter.set(counter.get() + 1),
        || counter.get() >= 3,
    )
    .unwrap();
    assert_eq!(frames, 3);
    assert!(pump_until(2, |_| {}, || false).is_err());

    // Feature discovery scans test-utilities/ cleanly across all 3 areas.
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let test_utils = repo_root.join("test-utilities");
    for &area in BddArea::ALL {
        let _features = discover_area_features(&test_utils, area);
    }
}

#[test]
fn blackbox_cucumber_executes_pinned_m50_feature_end_to_end() {
    let feature = Path::new(env!("CARGO_MANIFEST_DIR")).join("features/m50_blackbox.feature");
    run_blackbox_cucumber(&feature);
}
