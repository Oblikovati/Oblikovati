// SPDX-License-Identifier: GPL-2.0-only
//! The list of the fixtures that MCAD-Scenarios must get is complete and has no old entry (#4402).
#![allow(unused_crate_dependencies)]

use oblikovati_bdd::{BddArea, discover_features, missing_fixtures, snapshot};
use std::path::Path;

const LIST: &str = "../../test-utilities/benchmarks/scenario-snapshots/missing-fixtures.txt";

#[test]
fn missing_fixtures_are_the_listed_ones() {
    let root = snapshot::resolve_root_with(None, true).expect("the pinned snapshot");
    let features = BddArea::ALL.iter().flat_map(|area| {
        let folder = root.join("features").join(area.as_str());
        discover_features(&folder).expect("the features of the area")
    });
    let missing = missing_fixtures(&root, &features.collect::<Vec<_>>()).unwrap();
    let missing = missing.iter().map(|entry| entry.fixture.as_str());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(LIST);
    let listed = std::fs::read_to_string(&path).expect("the list of missing fixtures");
    let listed = listed.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(
        missing.collect::<Vec<_>>(),
        listed.collect::<Vec<_>>(),
        "correct {LIST}, or add the fixture to MCAD-Scenarios"
    );
}
