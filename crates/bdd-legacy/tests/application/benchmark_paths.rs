// SPDX-License-Identifier: GPL-2.0-only
//! Feature-root resolution and scenario-source verification for native application BDD runs.
use super::{PathBuf, scenario_source};
use cucumber::Parser;
use futures::StreamExt;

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
        !feature.is_empty()
            && feature
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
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

pub(super) fn report_parser_errors(root: &std::path::Path) {
    let parsed = cucumber::parser::Basic::default().parse(root, Default::default());
    let errors = futures::executor::block_on(parsed.collect::<Vec<_>>());
    for error in errors.into_iter().filter_map(Result::err) {
        eprintln!("{}", parser_diagnostic(&error));
    }
}

fn parser_diagnostic(error: &cucumber::parser::Error) -> String {
    format!("scenario source error: {error:#?}")
}

#[test]
fn parser_diagnostic_includes_the_underlying_read_error() {
    let cause = std::io::Error::new(std::io::ErrorKind::NotFound, "fixture absent");
    let error = cucumber::parser::Error::from(cucumber::gherkin::ParseFileError::Reading {
        path: "broken.feature".into(),
        source: cause,
    });
    let message = parser_diagnostic(&error);
    assert!(message.contains("broken.feature"));
    assert!(message.contains("fixture absent"));
}

pub(super) fn scenario_selected(name: &str) -> bool {
    std::env::var("OBK_BDD_SCENARIO").map_or(true, |wanted| {
        wanted.split('|').any(|part| scenario_matches(name, part))
    })
}

fn scenario_matches(name: &str, wanted: &str) -> bool {
    let mut remainder = name;
    for part in wanted.split('<') {
        let literal = part.split_once('>').map_or(part, |(_, suffix)| suffix);
        let Some((_, after)) = remainder.split_once(literal) else {
            return false;
        };
        remainder = after;
    }
    true
}
