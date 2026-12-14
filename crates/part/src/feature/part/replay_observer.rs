// SPDX-License-Identifier: GPL-2.0-only
//! Observe each completed feature boundary during ordered replay.
use super::evaluate::require_replay_current;
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramError,
};
use crate::feature::{
    AuthoredFeature, FeatureHealthRecord, FeatureId, FeatureReadKey, FeatureReplayController,
    FeatureReplayStep,
    sketch_prism::{SketchPrismCause, SketchPrismError},
};
use crate::history::DocumentSnapshot;
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId, SketchError};
use std::borrow::Cow;

type PartReplayController<'c> =
    FeatureReplayController<'c, PartFeatureDefinition, PartFeatureFailure<EvaluationFailure>>;

struct ObservedReplayContext<'a, 's, 'k, 'c, F> {
    snapshot: &'a mut Cow<'s, DocumentSnapshot>,
    backend: &'a mut PartKernelEvaluator<'k>,
    controller: &'a mut PartReplayController<'c>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: &'a mut F,
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replay_observed(
        &mut self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        controller: &mut PartReplayController<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        observe: &mut impl FnMut(&Self, &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>]),
    ) -> Result<(), PartFeatureProgramError> {
        let mut ctx = ObservedReplayContext {
            snapshot,
            backend,
            controller,
            options,
            cancelled,
        };
        self.run_observed_replay(&mut ctx, observe)
    }

    fn run_observed_replay(
        &mut self,
        ctx: &mut ObservedReplayContext<'_, '_, '_, '_, impl FnMut() -> bool>,
        observe: &mut impl FnMut(&Self, &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>]),
    ) -> Result<(), PartFeatureProgramError> {
        loop {
            require_replay_current((ctx.cancelled)(), ctx.controller.records().len())?;
            let Some(step) = ctx
                .controller
                .advance()
                .map_err(PartFeatureProgramError::Reads)?
            else {
                return Ok(());
            };
            if let FeatureReplayStep::Evaluate(id) = step {
                self.evaluate_observed_step(ctx, id)?;
            }
            observe(self, ctx.controller.records());
        }
    }

    fn evaluate_observed_step(
        &mut self,
        ctx: &mut ObservedReplayContext<'_, '_, '_, '_, impl FnMut() -> bool>,
        id: FeatureId,
    ) -> Result<(), PartFeatureProgramError> {
        self.refresh_sketch_references(ctx.snapshot, ctx.backend);
        if let Some(opts) = ctx.options {
            let count = ctx.controller.records().len();
            self.solve_feature_sketch_only(ctx.snapshot, id, opts, count, ctx.cancelled)?;
        }
        let outcome = self
            .recompute_spatial_planar_links(ctx.snapshot, id)
            .map_err(PartFeatureFailure::Inputs)
            .and_then(|()| self.evaluate_entry_timed(ctx.snapshot, ctx.backend, id));
        ctx.controller
            .record_result(id, outcome)
            .map_err(PartFeatureProgramError::Reads)
    }

    pub(super) fn recompute_spatial_planar_links(
        &self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        id: FeatureId,
    ) -> Result<(), SketchPrismError> {
        let linked = linked_spatial_sketches_for_feature(snapshot, id);
        if linked.is_empty() {
            return Ok(());
        }
        let sketches = &mut snapshot.to_mut().sketches;
        for spatial_id in linked {
            self.recompute_one_spatial_sketch(sketches, spatial_id)?;
        }
        Ok(())
    }

    fn recompute_one_spatial_sketch(
        &self,
        sketches: &mut DocumentSketches,
        spatial_id: DocumentSketchId,
    ) -> Result<(), SketchPrismError> {
        let Some(spatial) = sketches.spatial(spatial_id).cloned() else {
            return Ok(());
        };
        let updated = spatial
            .recompute_planar_point_links(|src_sk, src_pt| {
                self.resolve_linked_planar_point(sketches, src_sk, src_pt)
            })
            .map_err(|msg| spatial_link_error(spatial_id, SketchError::Definition(msg)))?;
        sketches
            .replace_spatial(updated)
            .map_err(|cause| spatial_link_error(spatial_id, cause))
    }

    fn resolve_linked_planar_point(
        &self,
        sketches: &DocumentSketches,
        source_sketch: DocumentSketchId,
        source_point: SketchEntityId,
    ) -> Result<[f64; 3], String> {
        let placed = sketches
            .get(source_sketch)
            .map_err(|cause| cause.to_string())?;
        let point = placed
            .geometry()
            .point(source_point)
            .map_err(|cause| cause.to_string())?;
        placed
            .plane_with_axes(Some(&self.datums), &self.datums)
            .map_err(|cause| cause.to_string())?
            .to_model(point.position)
            .map_err(|cause| cause.to_string())
    }
}

fn spatial_link_error(sketch: DocumentSketchId, cause: SketchError) -> SketchPrismError {
    SketchPrismError {
        sketch,
        cause: Box::new(SketchPrismCause::Sketch(cause)),
    }
}

fn linked_spatial_sketches_for_feature(
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Vec<DocumentSketchId> {
    let Ok(feature) = snapshot.work_geometry.get(id) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for sk_id in feature_referenced_sketches(feature) {
        if !ids.contains(&sk_id) && has_planar_links(snapshot, sk_id) {
            ids.push(sk_id);
        }
    }
    ids
}

fn feature_referenced_sketches(
    feature: &AuthoredFeature<PartFeatureDefinition>,
) -> impl Iterator<Item = DocumentSketchId> + '_ {
    let from_reads = feature.reads().keys().iter().filter_map(|key| match key {
        FeatureReadKey::Sketch(raw) => Some(DocumentSketchId(*raw)),
        _ => None,
    });
    let from_def = feature_sketch_ids(feature.definition())
        .into_iter()
        .flatten()
        .flatten();
    from_reads.chain(from_def)
}

fn has_planar_links(snapshot: &DocumentSnapshot, id: DocumentSketchId) -> bool {
    snapshot
        .sketches
        .spatial(id)
        .is_some_and(|sk| !sk.planar_point_links().is_empty())
}

pub(super) fn feature_sketch_ids(
    def: &PartFeatureDefinition,
) -> Option<[Option<oblikovati_sketch::DocumentSketchId>; 3]> {
    match def {
        PartFeatureDefinition::SketchPrism(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::SketchRevolve(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::SketchCoil(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::SketchEmboss(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::SketchRib(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::SketchDecal(d) => Some([Some(d.sketch()), None, None]),
        PartFeatureDefinition::Split(d) => split_sketch_id(d),
        PartFeatureDefinition::SketchLoft(d) => Some(loft_sketch_ids(d)),
        PartFeatureDefinition::SketchSweep(d) => Some(sweep_sketch_ids(d)),
        PartFeatureDefinition::BoundaryPatch(d) => Some(boundary_patch_sketch_ids(d)),
        _ => None,
    }
}

fn split_sketch_id(
    d: &crate::feature::split::SplitDefinition,
) -> Option<[Option<oblikovati_sketch::DocumentSketchId>; 3]> {
    match d.tool() {
        crate::feature::split::SplitTool::SketchCurve { sketch, .. } => {
            Some([Some(*sketch), None, None])
        }
        _ => None,
    }
}

fn loft_sketch_ids(
    d: &crate::feature::sketch_loft::SketchLoftDefinition,
) -> [Option<oblikovati_sketch::DocumentSketchId>; 3] {
    let recipe = d.recipe();
    let [first, last] = recipe.sections;
    [
        Some(first.sketch),
        Some(last.sketch),
        recipe.center_line.map(|p| p.sketch),
    ]
}

fn sweep_sketch_ids(
    d: &crate::feature::sketch_sweep::SketchSweepDefinition,
) -> [Option<oblikovati_sketch::DocumentSketchId>; 3] {
    let r = d.recipe();
    [
        Some(r.profile_sketch),
        (r.profile_sketch != r.path_sketch).then_some(r.path_sketch),
        None,
    ]
}

fn boundary_patch_sketch_ids(
    d: &crate::feature::boundary_patch::BoundaryPatchDefinition,
) -> [Option<oblikovati_sketch::DocumentSketchId>; 3] {
    let mut iter = d.referenced_sketches().into_iter();
    [iter.next(), iter.next(), iter.next()]
}

pub(super) fn collect_sketch_solve_order(
    candidate: &DocumentSnapshot,
    sketches: [Option<oblikovati_sketch::DocumentSketchId>; 3],
) -> Vec<oblikovati_sketch::DocumentSketchId> {
    let mut order = Vec::new();
    for sketch in sketches.into_iter().flatten() {
        if let Some(spatial) = candidate.sketches.spatial(sketch) {
            order.extend(spatial.linked_planar_sketches());
        }
    }
    order.extend(sketches.into_iter().flatten());
    order
}

#[cfg(test)]
#[path = "replay_observer_tests.rs"]
mod tests;
