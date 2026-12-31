// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of problems that Sketch Doctor finds, and what the user can do about each (#4430).

use super::checks::examine_all;
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_foundation::{Defect, Diagnostic, DomainError, Severity};

/// The text of the entities in a `Defect` starts with this, and then has the identities.
const ENTITIES: &str = "sketch-entities:";

/// A condition that keeps a sketch from a closed profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SketchProblem {
    OpenLoop,
    SelfIntersectingLoop,
    OverlappingCurves,
    MissingCoincident,
    RedundantPoints,
    InvalidCurve,
}

/// The texts of one kind of problem.
struct Texts {
    /// It stays the same in all versions: other programs can compare it.
    code: &'static str,
    test: &'static str,
    title: &'static str,
    expected: &'static str,
    /// What is wrong, and how the user can correct it.
    message: &'static str,
}

const OPEN_LOOP: Texts = Texts {
    code: "sketch.open-loop",
    test: "Open loops",
    title: "Open loop",
    expected: "a closed loop",
    message: "The curves do not make a closed loop. Join the free ends of the curves, or change \
              the curves to construction geometry.",
};
const SELF_INTERSECTING_LOOP: Texts = Texts {
    code: "sketch.self-intersecting-loop",
    test: "Self-intersecting loops",
    title: "Self-intersecting loop",
    expected: "a loop that does not cross itself",
    message: "The curves of the loop cross each other. Add a point at the intersection and divide \
              the curves there, or change one curve to construction geometry.",
};
const OVERLAPPING_CURVES: Texts = Texts {
    code: "sketch.overlapping-curves",
    test: "Overlapping curves",
    title: "Overlapping curves",
    expected: "curves without a common part",
    message: "The curves have a common part. Edit the overlapping geometry: delete or trim one of \
              the curves.",
};
const MISSING_COINCIDENT: Texts = Texts {
    code: "sketch.missing-coincident",
    test: "Missing coincident constraints",
    title: "Missing coincident constraint",
    expected: "a coincident constraint between the ends",
    message: "The ends of the curves are at one position, but no constraint joins them. Add a \
              coincident constraint.",
};
const REDUNDANT_POINTS: Texts = Texts {
    code: "sketch.redundant-points",
    test: "Redundant points",
    title: "Redundant points",
    expected: "one point at each position",
    message: "The points are at one position. Delete one of the points.",
};
const INVALID_CURVE: Texts = Texts {
    code: "sketch.invalid-curve",
    test: "Invalid curves",
    title: "Invalid curve",
    expected: "a curve with a valid shape",
    message: "The curve has no valid shape. Edit or delete the curve.",
};

impl SketchProblem {
    /// The tests that the user can select, in the order of the dialog. A curve without a valid
    /// shape has no test: each test reports it.
    pub(super) const TESTS: [Self; 5] = [
        Self::RedundantPoints,
        Self::MissingCoincident,
        Self::OverlappingCurves,
        Self::OpenLoop,
        Self::SelfIntersectingLoop,
    ];

    fn texts(self) -> &'static Texts {
        match self {
            Self::OpenLoop => &OPEN_LOOP,
            Self::SelfIntersectingLoop => &SELF_INTERSECTING_LOOP,
            Self::OverlappingCurves => &OVERLAPPING_CURVES,
            Self::MissingCoincident => &MISSING_COINCIDENT,
            Self::RedundantPoints => &REDUNDANT_POINTS,
            Self::InvalidCurve => &INVALID_CURVE,
        }
    }

    pub(super) fn code(self) -> &'static str {
        self.texts().code
    }

    /// The name of the test that looks for this problem.
    pub(super) fn test(self) -> &'static str {
        self.texts().test
    }

    pub(super) fn title(self) -> &'static str {
        self.texts().title
    }

    /// The test for loops that cross themselves needs closed loops. It reports an open one,
    /// because it cannot examine it (scenarios sketch-doctor-12 and 13).
    fn is_found_by(self, tests: &[&str]) -> bool {
        let has = |problem: Self| tests.contains(&problem.code());
        match self {
            Self::InvalidCurve => !tests.is_empty(),
            Self::OpenLoop => has(self) || has(Self::SelfIntersectingLoop),
            _ => has(self),
        }
    }
}

/// One problem and the entities that have it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SketchFinding {
    pub(super) problem: SketchProblem,
    pub(super) entities: Vec<SketchEntityId>,
}

impl SketchFinding {
    fn diagnostic(&self) -> Diagnostic {
        let texts = self.problem.texts();
        let entities = self.entities.iter().map(|entity| entity.0.to_string());
        let entities = entities.collect::<Vec<_>>().join(",");
        let entity = format!("{ENTITIES}{entities}");
        let defect = Defect::new(texts.code, entity, texts.title, texts.expected);
        Diagnostic::new(Severity::Warning, texts.code, texts.message).with_defect(defect)
    }
}

/// The problems of `sketch` that the tests with these codes find.
pub(in crate::slices) fn diagnose(
    sketch: &Sketch2D,
    tests: &[&str],
) -> Result<Vec<Diagnostic>, DomainError> {
    if tests.is_empty() {
        return Ok(Vec::new());
    }
    let findings = examine_all(sketch)?.into_iter();
    let found = findings.filter(|finding| finding.problem.is_found_by(tests));
    Ok(found.map(|finding| finding.diagnostic()).collect())
}

/// The entities of a problem that [`diagnose`] found; none for a different diagnostic.
pub(in crate::slices) fn entities_of(problem: &Diagnostic) -> Vec<u64> {
    let defect = problem.defect.as_ref();
    let list = defect.and_then(|defect| defect.entity.strip_prefix(ENTITIES));
    let numbers = list.into_iter().flat_map(|list| list.split(','));
    numbers.filter_map(|number| number.parse().ok()).collect()
}

/// Close Loop is a treatment for this problem.
pub(in crate::slices) fn can_close(problem: &Diagnostic) -> bool {
    let closed = [SketchProblem::OpenLoop, SketchProblem::SelfIntersectingLoop];
    closed.iter().any(|kind| kind.code() == problem.code)
}
