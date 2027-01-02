// SPDX-License-Identifier: GPL-2.0-only
//! Monitor benchmark inputs without treating discovery as scenario acceptance.
mod checks;
mod ledger;
mod source;
use crate::archguard::unchecked_steps::UncheckedSteps;
use crate::bdd_crates::bdd_crate_dirs;
use crate::process::BuildResult;
use serde::Serialize;
use source::{NativeScenarioSource, ScenarioSource};
use std::path::Path;
#[derive(Debug, Serialize, PartialEq, Eq)]
struct ScenarioFeatureSource {
    path: String,
    area: String,
    feature: String,
    sha256: String,
}
#[derive(Debug, Serialize, PartialEq, Eq)]
struct ScenarioInventory {
    features: Vec<ScenarioFeatureSource>,
}
pub(crate) fn print_ledger(
    root: &Path,
    revision: &str,
    runner: &dyn crate::process::Runner,
) -> BuildResult<()> {
    ledger::verify_checkout(root, revision, runner)?;
    let ledger = ledger::inventory(root, revision, &mut NativeScenarioSource)?;
    let second = ledger::inventory(root, revision, &mut NativeScenarioSource)?;
    ledger::verify_checkout(root, revision, runner)?;
    if ledger != second {
        return Err(format!(
            "scenario root {root:?}: expected unchanged files during inventory"
        ));
    }
    let json = serde_json::to_string(&ledger)
        .map_err(|error| format!("scenario ledger: expected JSON: {error}"))?;
    println!("{json}");
    Ok(())
}
pub(crate) fn print_local_ledger(root: &Path) -> BuildResult<()> {
    let ledger = ledger::local_inventory(root, &mut NativeScenarioSource)?;
    let second = ledger::local_inventory(root, &mut NativeScenarioSource)?;
    if ledger != second {
        return Err(format!(
            "scenario root {root:?}: expected unchanged files during local inventory"
        ));
    }
    println!(
        "{}",
        serde_json::to_string(&ledger)
            .map_err(|error| format!("local scenario inventory: expected JSON: {error}"))?
    );
    Ok(())
}
/// Print the scenarios and the `#[then]` bindings without a check for each area of `root` (#4405).
/// Example: `print_checks(Path::new("features-checkout"), Path::new("."))?`.
pub(crate) fn print_checks(root: &Path, repository: &Path) -> BuildResult<()> {
    let unchecked = UncheckedSteps::read(&bdd_crate_dirs(repository))?;
    let report = checks::check_report(root, &mut NativeScenarioSource, &unchecked)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|cause| format!("scenario checks: expected JSON: {cause}"))?
    );
    Ok(())
}
pub(crate) fn print_inventory(root: &Path) -> BuildResult<()> {
    let inventory = scan(root, &mut NativeScenarioSource)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&inventory)
            .map_err(|cause| format!("scenario inventory: expected JSON: {cause}"))?
    );
    Ok(())
}
fn scan(root: &Path, source: &mut impl ScenarioSource) -> BuildResult<ScenarioInventory> {
    let mut paths = source.feature_paths(root)?;
    paths.sort();
    let features = paths
        .into_iter()
        .map(|path| describe(root, &path, source))
        .collect::<BuildResult<Vec<_>>>()?;
    if features.is_empty() {
        return Err(format!(
            "scenario root {root:?}: expected features/<area>/<feature>/*.feature files"
        ));
    }
    Ok(ScenarioInventory { features })
}
fn describe(
    root: &Path,
    path: &Path,
    source: &mut impl ScenarioSource,
) -> BuildResult<ScenarioFeatureSource> {
    let relative = path
        .strip_prefix(root)
        .map_err(|e| format!("scenario path {path:?}: expected a child of {root:?}: {e}"))?;
    let components = utf8_components(path, relative)?;
    let (area, feature) = area_and_feature(&components).ok_or_else(|| {
        format!("scenario path {relative:?}: expected features/<area>/[<feature>/]<name>.feature")
    })?;
    let bytes = source.read(path)?;
    Ok(ScenarioFeatureSource {
        path: components.join("/"),
        area: area.into(),
        feature: feature.into(),
        sha256: crate::digest_text::sha256_hex(bytes),
    })
}

fn utf8_components<'a>(path: &Path, relative: &'a Path) -> BuildResult<Vec<&'a str>> {
    relative
        .iter()
        .map(|p| {
            p.to_str()
                .ok_or_else(|| format!("scenario path {path:?}: expected UTF-8 components"))
        })
        .collect()
}
/// A file directly in an area, such as `advanced-surfacing/integration.feature`, uses the functions
/// of many features; its name is its feature.
fn area_and_feature<'a>(components: &[&'a str]) -> Option<(&'a str, &'a str)> {
    let name = components.last()?.strip_suffix(".feature")?;
    match components {
        ["features", area, _] => Some((area, name)),
        ["features", area, feature, _] => Some((area, feature)),
        _ => None,
    }
}
#[cfg(test)]
#[path = "inventory_tests.rs"]
mod tests;
