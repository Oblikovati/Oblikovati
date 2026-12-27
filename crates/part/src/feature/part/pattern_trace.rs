// SPDX-License-Identifier: GPL-2.0-only
//! The places that a pattern feature gave to its copies. A component pattern of an assembly follows
//! them (#4378).

use super::PartFeatureEvaluation;
use crate::{
    feature::{
        FeatureEvaluationStatus, FeatureId,
        extrusion_pattern::{ExtrusionPatternOccurrence, ResolvedPatternBoundary},
        move_body::ResolvedBodyMotion,
        rectangular_pattern::{PatternBoundaryInclusion, RectangularPatternDefinition},
    },
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type Occurrences = Vec<ExtrusionPatternOccurrence>;

/// The boundary face that a rectangular pattern must not leave.
pub(super) fn resolve_boundary(
    pattern: Option<&RectangularPatternDefinition>,
) -> Option<ResolvedPatternBoundary> {
    let boundary = pattern?.recipe().options.boundary.as_ref()?;
    Some(ResolvedPatternBoundary {
        face: boundary.face.clone(),
        offset_cm: boundary.offset_cm,
        inclusion: boundary.inclusion,
        occurrence_base: boundary.occurrence_base.map(|pt| pt.coordinates()),
        needs_contact: boundary.inclusion == PatternBoundaryInclusion::OccurrenceBase,
        pattern: "rectangular",
    })
}

/// One evaluated pattern feature.
#[derive(Clone, Debug)]
pub(crate) struct PatternTrace {
    pub(crate) sources: Vec<FeatureId>,
    /// From the sources to each copy, or why nothing can follow this pattern.
    pub(crate) motions: Result<Vec<ResolvedBodyMotion>, String>,
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    /// Keep the occurrences of a pattern that are inside its boundary. Call it before the pattern
    /// changes the body, because the boundary face is on that body.
    pub(super) fn trace_occurrences(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        (feature, sources): (FeatureId, &[FeatureId]),
        occurrences: &[ExtrusionPatternOccurrence],
        boundary: Option<&ResolvedPatternBoundary>,
    ) {
        let is_reflection = |one: &ExtrusionPatternOccurrence| {
            matches!(one.motion, ResolvedBodyMotion::Reflection { .. })
        };
        // A mirror uses the same evaluation, but it is not a pattern.
        if occurrences.iter().any(is_reflection) {
            return;
        }
        let kept = match boundary {
            Some(boundary) => self.occurrences_on_sources(backend, sources, boundary, occurrences),
            None => Ok(occurrences.to_vec()),
        };
        let motions = kept.map(|kept| kept.iter().map(|one| one.motion).collect());
        self.trace_pattern(feature, sources, motions);
    }

    pub(super) fn trace_pattern(
        &mut self,
        feature: FeatureId,
        sources: &[FeatureId],
        motions: Result<Vec<ResolvedBodyMotion>, String>,
    ) {
        let sources = sources.to_vec();
        let trace = PatternTrace { sources, motions };
        let _ = self.patterns.insert(feature, trace);
    }

    fn occurrences_on_sources(
        &self,
        backend: &PartKernelEvaluator<'_>,
        sources: &[FeatureId],
        boundary: &ResolvedPatternBoundary,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Occurrences, String> {
        let slots = sources.iter();
        let mut slots = slots.flat_map(|source| self.body_lineage.candidates(*source));
        let body = slots.find_map(|slot| self.bodies.get(&slot));
        let body = body.ok_or_else(|| format!("sources {sources:?}: expected a live body"))?;
        backend.occurrences_inside(body, sources, boundary, occurrences)
    }

    /// The patterns without a failure, the newest one first.
    pub(crate) fn pattern_traces(&self) -> impl Iterator<Item = (FeatureId, &PatternTrace)> {
        let healthy = |feature: &FeatureId| {
            let mut records = self.health.iter();
            let own = records.find(|record| record.feature == *feature);
            own.is_some_and(|own| matches!(own.status, FeatureEvaluationStatus::Healthy))
        };
        let traces = self.patterns.iter().rev();
        traces
            .filter(move |(feature, _)| healthy(feature))
            .map(|(feature, trace)| (*feature, trace))
    }
}
