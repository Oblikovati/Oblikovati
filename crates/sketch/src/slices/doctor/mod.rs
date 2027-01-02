// SPDX-License-Identifier: GPL-2.0-only
//! `Sketch.Doctor`: find the problems that keep a sketch from a closed profile (#4395).

mod checks;
mod contacts;
mod continuation;
mod curves;
mod problem;

use crate::sketch::Sketch2D;
use checks::examine_all;
use oblikovati_foundation::DomainError;
use problem::{SketchFinding, SketchProblem};
pub(super) use problem::{can_close, diagnose, entities_of};

/// The checks that the user can select.
pub(super) const SKETCH_CHECKS: &[&str] = &[
    "All",
    "Open loops",
    "Self-intersecting loops",
    "Overlapping curves",
    "Missing coincident constraints",
    "Redundant points",
    "Invalid curves",
];

/// The code and the name of each test, in the order of the dialog.
pub(super) fn tests() -> [(&'static str, &'static str); SketchProblem::TESTS.len()] {
    SketchProblem::TESTS.map(|problem| (problem.code(), problem.test()))
}

/// The problems that `check` looks for, as text, and the entities that have them.
pub(super) fn examine(sketch: &Sketch2D, check: &str) -> Result<(String, Vec<u64>), DomainError> {
    let mut findings = examine_all(sketch)?;
    findings.retain(|finding| check == SKETCH_CHECKS[0] || check == finding.problem.test());
    let entities = findings.iter().flat_map(|finding| &finding.entities);
    let mut entities: Vec<u64> = entities.map(|entity| entity.0).collect();
    entities.sort_unstable();
    entities.dedup();
    Ok((report(&findings), entities))
}

fn report(findings: &[SketchFinding]) -> String {
    let count = match findings.len() {
        0 => return "Sketch Doctor: no problems found".into(),
        1 => "1 problem".to_owned(),
        count => format!("{count} problems"),
    };
    let lines = findings.iter().map(|finding| {
        let entities = finding.entities.iter().map(|entity| entity.0.to_string());
        let entities = entities.collect::<Vec<_>>().join(", ");
        format!("{}: {entities}", finding.problem.title())
    });
    let lines = lines.collect::<Vec<_>>().join("; ");
    format!("Sketch Doctor: {count}. {lines}")
}
