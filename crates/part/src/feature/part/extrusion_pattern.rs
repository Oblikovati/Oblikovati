// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    pattern_tool_sources::ToolPatternEvalRequest, pattern_trace::resolve_boundary,
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternPrismSource,
            ResolvedPatternBoundary,
        },
        rectangular_pattern::{PatternTargetMode, RectangularPatternDefinition},
        sketch_prism::{PrismBoolean, SketchPrismDefinition},
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;
type PatternSpec<'a> = (
    &'a [FeatureId],
    Result<Vec<ExtrusionPatternOccurrence>, String>,
    Option<&'a RectangularPatternDefinition>,
);

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_extrusion_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &PartFeatureDefinition,
    ) -> Result<(), EvalFail> {
        let (source_ids, raw_occ, rect) = extract_pattern_spec(snapshot, definition)?;
        let occ = raw_occ.map_err(PartFeatureFailure::Unsupported)?;
        let boundary = resolve_boundary(rect);
        self.trace_occurrences(backend, (feature, source_ids), &occ, boundary.as_ref());
        let req = ToolPatternEvalRequest {
            feature,
            source_ids,
            occurrences: &occ,
            boundary: boundary.as_ref(),
            solid_mode: is_solid_pattern_mode(rect),
        };
        self.dispatch_extrusion_pattern(snapshot, backend, req)
    }

    fn dispatch_extrusion_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        req: ToolPatternEvalRequest<'_>,
    ) -> Result<(), EvalFail> {
        if !req.solid_mode && has_multibody_prism_source(snapshot, req.source_ids) {
            return self.evaluate_multibody_prism_pattern(snapshot, backend, req);
        }
        self.evaluate_tool_pattern_sources(snapshot, backend, req)
    }

    pub(super) fn require_common_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        slot: &mut Option<BodySlot>,
        source: FeatureId,
        target_source: FeatureId,
        target_key: &[u8],
    ) -> Result<BodySlot, EvalFail> {
        let current = self.resolve_slot(backend, target_source, target_key)?;
        let invalid = slot.is_some_and(|other| current != other)
            || !self.body_lineage.candidates(source).any(|id| id == current);
        if invalid {
            return Err(PartFeatureFailure::BodyReference(format!(
                "extrusion pattern source {source:?}: expected a healthy source on the common current body"
            )));
        }
        *slot = Some(current);
        Ok(current)
    }

    pub(super) fn require_source_owner(
        &self,
        slot: &mut Option<BodySlot>,
        source: FeatureId,
    ) -> Result<BodySlot, EvalFail> {
        let owners: Vec<_> = self.body_lineage.candidates(source).collect();
        let [current] = owners.as_slice() else {
            return Err(PartFeatureFailure::BodyReference(format!(
                "pattern source {source:?}: expected one live solid body"
            )));
        };
        if slot.is_some_and(|other| *current != other) {
            return Err(PartFeatureFailure::BodyReference(format!(
                "pattern source {source:?}: expected a common target body"
            )));
        }
        *slot = Some(*current);
        Ok(*current)
    }

    pub(super) fn evaluate_multibody_prism_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        req: ToolPatternEvalRequest<'_>,
    ) -> Result<(), EvalFail> {
        let slots = self.collect_multibody_pattern_slots(req.source_ids)?;
        let results = slots
            .iter()
            .map(|&slot| self.eval_one_multibody_slot(snapshot, backend, req, slot))
            .collect::<Result<Vec<_>, _>>()?;
        self.commit_multibody_pattern_results(req.feature, &slots, results)
    }

    fn eval_one_multibody_slot(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        req: ToolPatternEvalRequest<'_>,
        slot: BodySlot,
    ) -> Result<NamedSolid, EvalFail> {
        let src = self.resolve_prism_sources_for_slot(snapshot, backend, req.source_ids, slot)?;
        evaluate_pattern_backend(
            backend,
            req.feature,
            &self.bodies[&slot],
            src,
            req.occurrences,
            req.boundary,
        )
    }

    fn commit_multibody_pattern_results(
        &mut self,
        feature: FeatureId,
        slots: &[BodySlot],
        mut results: Vec<NamedSolid>,
    ) -> Result<(), EvalFail> {
        if slots.len() == 1 {
            return self.commit_replaced_body(slots[0], feature, results.remove(0));
        }
        self.commit_replaced_many_bodies(feature, slots, results)
    }

    fn collect_multibody_pattern_slots(
        &self,
        source_ids: &[FeatureId],
    ) -> Result<Vec<BodySlot>, EvalFail> {
        let mut slots = Vec::new();
        for &source in source_ids {
            for slot in self.body_lineage.candidates(source) {
                if !slots.contains(&slot) {
                    slots.push(slot);
                }
            }
        }
        if slots.is_empty() {
            return Err(PartFeatureFailure::BodyReference(
                "extrusion pattern: expected at least one live target body".into(),
            ));
        }
        Ok(slots)
    }

    fn resolve_prism_sources_for_slot<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        slot: BodySlot,
    ) -> Result<Vec<PatternFeatureSource<'a>>, EvalFail> {
        let body = &self.bodies[&slot];
        source_ids
            .iter()
            .map(|&s| self.resolve_one_multibody_prism_source(snapshot, backend, s, body))
            .collect()
    }

    fn resolve_one_multibody_prism_source<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source: FeatureId,
        body: &NamedSolid,
    ) -> Result<PatternFeatureSource<'a>, EvalFail> {
        let (prism, operation) = lookup_multibody_prism_source(snapshot, source)?;
        let input = self.resolve_prism_for_pattern_body(snapshot, backend, prism, body)?;
        Ok(PatternFeatureSource::Prism(Box::new(PatternPrismSource {
            source,
            prism: input,
            operation,
        })))
    }
}

fn is_solid_pattern_mode(rect: Option<&RectangularPatternDefinition>) -> bool {
    rect.is_some_and(|p| p.recipe().options.pattern_mode == PatternTargetMode::Solid)
}

fn extract_pattern_spec<'a>(
    snapshot: &DocumentSnapshot,
    definition: &'a PartFeatureDefinition,
) -> Result<PatternSpec<'a>, EvalFail> {
    use PartFeatureDefinition as D;
    match definition {
        D::RectangularPattern(p) => Ok((&p.recipe().sources, p.occurrences(), Some(p.as_ref()))),
        D::Mirror(m) => Ok((&m.recipe().sources, Ok(vec![m.occurrence()]), None)),
        D::CircularPattern(p) => Ok((
            &p.recipe().sources,
            p.occurrences(&snapshot.parameters),
            None,
        )),
        _ => Err(PartFeatureFailure::Unsupported(
            "expected an extrusion pattern".into(),
        )),
    }
}

fn lookup_multibody_prism_source(
    snapshot: &DocumentSnapshot,
    source: FeatureId,
) -> Result<(&SketchPrismDefinition, PrismBoolean), EvalFail> {
    let authored = snapshot
        .work_geometry
        .get(source)
        .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
    let PartFeatureDefinition::SketchPrism(prism) = authored.definition() else {
        return Err(PartFeatureFailure::Unsupported(format!(
            "multibody pattern source {source:?}: expected a SketchPrism Boolean feature"
        )));
    };
    let op = prism.boolean_operation().ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!(
            "multibody pattern source {source:?}: expected a Join or Cut extrusion"
        ))
    })?;
    Ok((prism, op))
}

pub(super) fn has_multibody_prism_source(
    snapshot: &DocumentSnapshot,
    source_ids: &[FeatureId],
) -> bool {
    source_ids.iter().any(|&id| {
        snapshot.work_geometry.get(id).ok().is_some_and(|feat| {
            matches!(
                feat.definition(),
                PartFeatureDefinition::SketchPrism(prism)
                    if prism.is_auto_boolean() || !prism.additional_boolean_targets().is_empty()
            )
        })
    })
}

pub(super) fn evaluate_pattern_backend_multi(
    backend: &mut PartKernelEvaluator<'_>,
    feature: FeatureId,
    body: &NamedSolid,
    sources: Vec<PatternFeatureSource<'_>>,
    occurrences: &[ExtrusionPatternOccurrence],
    boundary: Option<&ResolvedPatternBoundary>,
) -> Result<Vec<NamedSolid>, EvalFail> {
    let all_prisms = sources
        .iter()
        .all(|s| matches!(s, PatternFeatureSource::Prism(_)));
    if all_prisms && boundary.is_none() {
        let prisms: Vec<_> = sources.into_iter().filter_map(into_prism_source).collect();
        return backend.evaluate_extrusion_pattern_multi(feature, body, &prisms, occurrences);
    }
    backend
        .evaluate_feature_pattern(feature, body, sources, occurrences, boundary)
        .map(|solid| vec![solid])
}

pub(super) fn evaluate_pattern_backend(
    backend: &mut PartKernelEvaluator<'_>,
    feature: FeatureId,
    body: &NamedSolid,
    sources: Vec<PatternFeatureSource<'_>>,
    occurrences: &[ExtrusionPatternOccurrence],
    boundary: Option<&ResolvedPatternBoundary>,
) -> Result<NamedSolid, EvalFail> {
    let all_prisms = sources
        .iter()
        .all(|s| matches!(s, PatternFeatureSource::Prism(_)));
    if all_prisms && boundary.is_none() {
        let prisms: Vec<_> = sources.into_iter().filter_map(into_prism_source).collect();
        return backend.evaluate_extrusion_pattern(feature, body, &prisms, occurrences);
    }
    backend.evaluate_feature_pattern(feature, body, sources, occurrences, boundary)
}

fn into_prism_source(source: PatternFeatureSource<'_>) -> Option<PatternPrismSource<'_>> {
    match source {
        PatternFeatureSource::Prism(prism) => Some(*prism),
        _ => None,
    }
}
