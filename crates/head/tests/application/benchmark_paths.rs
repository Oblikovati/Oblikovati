// SPDX-License-Identifier: GPL-2.0-only
//! Feature-root resolution and scenario-source verification for native application BDD runs.
use super::{PathBuf, scenario_matches, scenario_source};

pub(super) fn scenario_root() -> PathBuf {
    scenario_source::root(std::env::var_os("OBK_BDD_ROOT"))
}

pub(super) fn verify_scenario_source(root: &std::path::Path) -> Result<(), String> {
    let strict = std::env::var_os("OBK_BDD_REQUIRE_PINNED").is_some();
    scenario_source::validate_gate_filters(strict, &scenario_source::configured_filters())?;
    scenario_source::verify_required(root, std::env::var_os("OBK_BDD_ROOT").is_some(), strict)
}

pub(super) fn feature_root(area: &str) -> PathBuf {
    let root = scenario_root();
    verify_scenario_source(&root).unwrap_or_else(|error| panic!("{error}"));
    assert!(
        root.is_absolute(),
        "scenario root {root:?}: expected absolute"
    );
    let features = root.join("features").join(area);
    assert!(
        features.is_dir(),
        "scenario root {root:?}: expected features/{area}"
    );
    let Some(feature) = std::env::var_os("OBK_BDD_FEATURE") else {
        return features;
    };
    let feature = feature.to_str().expect("BDD feature: expected UTF-8");
    assert!(
        !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'),
        "BDD feature {feature:?}: expected a folder name"
    );
    let selected = features.join(feature);
    assert!(
        selected.is_dir(),
        "BDD feature {feature:?}: expected feature folder"
    );
    selected
}

#[test]
fn scenario_filter_matches_expanded_outline_names() {
    assert!(scenario_matches("Value one ends", "Value <x> ends"));
    assert!(scenario_matches("Value two ends", "Value <x> ends"));
    assert!(!scenario_matches("Value one stops", "Value <x> ends"));
    assert!(scenario_matches("regular scenario", "regular"));
}

#[test]
fn default_scenario_source_is_the_pinned_checkout() {
    let root = scenario_source::root(None);
    assert!(root.join(".git").is_dir(), "expected pinned Git checkout");
    scenario_source::verify_required(&root, false, false).unwrap();
}
