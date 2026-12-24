// SPDX-License-Identifier: GPL-2.0-only
//! A check of all fixture names in the selected steps before the application starts (#4402).

use crate::snapshot::pinned_fixture_path_with;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const STEP_STARTS: [&str; 7] = ["Given ", "When ", "Then ", "And ", "But ", "* ", "|"];

/// A fixture that a step names, and that neither the snapshot nor the harness has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MissingFixture {
    pub fixture: String,
    /// The number of steps with this name.
    pub steps: usize,
    /// The first step, as `feature:line`.
    pub first_step: String,
}

/// List each missing fixture of `features` one time, in the order of the names.
///
/// # Example
/// ```
/// use std::path::Path;
/// let missing = oblikovati_bdd::missing_fixtures(Path::new("/tmp/snapshot"), &[]);
/// assert!(missing.unwrap().is_empty());
/// ```
pub fn missing_fixtures(root: &Path, features: &[PathBuf]) -> Result<Vec<MissingFixture>, String> {
    let mut missing = BTreeMap::new();
    for feature in features {
        let text = std::fs::read_to_string(feature)
            .map_err(|cause| format!("read the feature {}: {cause}", feature.display()))?;
        let name = feature.strip_prefix(root).unwrap_or(feature).display();
        for (index, line) in text.lines().enumerate() {
            let step = format!("{name}:{}", index + 1);
            note_missing(root, line, &step, &mut missing);
        }
    }
    Ok(missing.into_values().collect())
}

fn note_missing(
    root: &Path,
    line: &str,
    step: &str,
    missing: &mut BTreeMap<String, MissingFixture>,
) {
    for fixture in fixture_names(line) {
        // The strict lookup: a file of this repository is not evidence from the snapshot.
        if pinned_fixture_path_with(root, fixture, true).is_ok() {
            continue;
        }
        let entry = missing.entry(fixture.to_owned());
        let entry = entry.or_insert_with(|| MissingFixture {
            fixture: fixture.to_owned(),
            steps: 0,
            first_step: step.to_owned(),
        });
        entry.steps += 1;
    }
}

/// The fixture paths between quotation marks or backticks. A `<name>` of an outline is not a path.
pub(crate) fn fixture_names(line: &str) -> impl Iterator<Item = &str> {
    let line = line.trim_start();
    let is_step = STEP_STARTS.iter().any(|start| line.starts_with(start));
    line.split(['`', '"', '|'])
        .map(str::trim)
        .filter(move |_| is_step)
        .filter(|name| name.starts_with("fixtures/") || name.starts_with("features/"))
        .filter(|name| !name.contains('<'))
}

/// One message with all names, for the start and the end of a run.
pub(crate) fn describe(missing: &[MissingFixture]) -> String {
    let lines = missing.iter().map(|entry| {
        let MissingFixture {
            fixture,
            steps,
            first_step,
        } = entry;
        format!("\n  {fixture}: {steps} step(s), first {first_step}")
    });
    format!(
        "{} fixture(s) are not in the MCAD-Scenarios snapshot:{}",
        missing.len(),
        lines.collect::<String>()
    )
}
