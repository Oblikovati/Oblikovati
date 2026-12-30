// SPDX-License-Identifier: GPL-2.0-only
//! `Sketch.Doctor`: find the problems that keep a sketch from a closed profile (#4395).

mod checks;
mod contacts;
mod continuation;
mod curves;

use crate::sketch::{Sketch2D, SketchEntityId};
use checks::examine_all;
use oblikovati_foundation::DomainError;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Problem {
    OpenLoop,
    SelfIntersectingLoop,
    OverlappingCurves,
    MissingCoincident,
    RedundantPoints,
    InvalidCurve,
}

impl Problem {
    fn check(self) -> &'static str {
        SKETCH_CHECKS[self as usize + 1]
    }

    fn title(self) -> &'static str {
        match self {
            Self::OpenLoop => "Open loop",
            Self::SelfIntersectingLoop => "Self-intersecting loop",
            Self::OverlappingCurves => "Overlapping curves",
            Self::MissingCoincident => "Missing coincident constraint",
            Self::RedundantPoints => "Redundant points",
            Self::InvalidCurve => "Invalid curve",
        }
    }
}

/// One problem and the entities that have it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Finding {
    pub problem: Problem,
    pub entities: Vec<SketchEntityId>,
}

/// The problems that `check` looks for, as text, and the entities that have them.
pub(super) fn examine(sketch: &Sketch2D, check: &str) -> Result<(String, Vec<u64>), DomainError> {
    let mut findings = examine_all(sketch)?;
    findings.retain(|finding| check == SKETCH_CHECKS[0] || check == finding.problem.check());
    let entities = findings.iter().flat_map(|finding| &finding.entities);
    let mut entities: Vec<u64> = entities.map(|entity| entity.0).collect();
    entities.sort_unstable();
    entities.dedup();
    Ok((report(&findings), entities))
}

fn report(findings: &[Finding]) -> String {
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
