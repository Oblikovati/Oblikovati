// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    body_resolution::resolve_body_face,
};
use crate::{
    feature::{
        FeatureId,
        sketch_prism::{SketchPrismDefinition, SketchPrismTarget},
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;

type PrismResolveRes<'a> = Result<
    crate::feature::sketch_prism::ResolvedSketchPrism<'a>,
    crate::feature::sketch_prism::SketchPrismError,
>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replace_with_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        target: &SketchPrismTarget,
        definition: &SketchPrismDefinition,
    ) -> Result<(), EvalFail> {
        let slot = self.resolve_slot(backend, target.source(), target.key())?;
        let result =
            self.evaluate_prism_replacement(snapshot, backend, feature, target, definition, slot)?;
        self.accept_body_replacements(backend, feature, slot, target.key(), result)
    }

    fn evaluate_prism_replacement(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        target: &SketchPrismTarget,
        definition: &SketchPrismDefinition,
        slot: BodySlot,
    ) -> Result<Vec<NamedSolid>, EvalFail> {
        let body = &self.bodies[&slot];
        match self.resolve_prism_for_pattern_body_raw(snapshot, backend, definition, body) {
            Ok(input) => backend.evaluate_prism_boolean(feature, body, input, target.operation()),
            Err(err) => self.evaluate_prism_surface_replacement(
                snapshot, backend, feature, target, definition, body, err,
            ),
        }
    }

    fn resolve_prism_for_pattern_body_raw<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        definition: &'a SketchPrismDefinition,
        body: &NamedSolid,
    ) -> PrismResolveRes<'a> {
        let resolve_face = |r: &WorkPlaneFaceReference| {
            resolve_body_face(&self.bodies, &self.body_lineage, backend, r)
        };
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &resolve_face,
        };
        definition.resolve_with_datums(snapshot, &self.datums, &resolver, |p, d| {
            backend.prism_through_all_span(body, p, d)
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_prism_surface_replacement(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        target: &SketchPrismTarget,
        definition: &SketchPrismDefinition,
        body: &NamedSolid,
        planar_err: crate::feature::sketch_prism::SketchPrismError,
    ) -> Result<Vec<NamedSolid>, EvalFail> {
        let Some(bounds) =
            self.try_resolve_surface_bounds(snapshot, backend, definition, Some(body))?
        else {
            return Err(PartFeatureFailure::Inputs(planar_err));
        };
        let input = definition
            .resolve_for_surface_extent(snapshot, &self.datums)
            .map_err(PartFeatureFailure::Inputs)?;
        backend.evaluate_prism_to_surface(feature, Some((body, target.operation())), input, bounds)
    }

    pub(super) fn accept_body_replacement(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: BodySlot,
        key: &[u8],
        result: NamedSolid,
    ) -> Result<(), EvalFail> {
        self.verify_and_commit_replaced(backend, slot, feature, key, result)
    }

    pub(super) fn apply_multi_boolean_replacement(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        source: FeatureId,
        key: &[u8],
        evaluate: impl FnOnce(
            &mut PartKernelEvaluator<'_>,
            &NamedSolid,
        ) -> Result<Vec<NamedSolid>, EvalFail>,
    ) -> Result<(), EvalFail> {
        let slot = self.resolve_slot(backend, source, key)?;
        let results = evaluate(backend, &self.bodies[&slot])?;
        self.accept_body_replacements(backend, feature, slot, key, results)
    }

    pub(super) fn accept_body_replacements(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: BodySlot,
        key: &[u8],
        mut results: Vec<NamedSolid>,
    ) -> Result<(), EvalFail> {
        if results.is_empty() {
            return Err(PartFeatureFailure::BodyReference(format!(
                "body replacement {feature:?}: expected at least one output solid"
            )));
        }
        if results.len() == 1 {
            return self.accept_body_replacement(backend, feature, slot, key, results.remove(0));
        }
        self.commit_split_replaced_body(slot, feature, results)
    }

    pub(super) fn commit_split_replaced_body(
        &mut self,
        slot: BodySlot,
        feature: FeatureId,
        results: Vec<NamedSolid>,
    ) -> Result<(), EvalFail> {
        let slots = allocate_split_slots(feature, results.len())?;
        let slot_set = slots.iter().copied().collect();
        self.body_lineage
            .replace_with_outputs(slot, feature, slot_set)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }
}

fn allocate_split_slots(feature: FeatureId, count: usize) -> Result<Vec<BodySlot>, EvalFail> {
    (0..count)
        .map(|index| {
            let output = u32::try_from(index).map_err(|_| {
                PartFeatureFailure::BodyReference(format!(
                    "split output index {index}: expected u32 slot index"
                ))
            })?;
            Ok(BodySlot { feature, output })
        })
        .collect()
}
