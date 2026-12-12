// SPDX-License-Identifier: GPL-2.0-only
//! Observe each completed feature boundary during ordered replay.
use super::evaluate::require_replay_current;
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramError,
};
use crate::feature::{FeatureHealthRecord, FeatureReplayController, FeatureReplayStep};
use crate::history::DocumentSnapshot;
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use std::borrow::Cow;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replay_observed(
        &mut self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        controller: &mut FeatureReplayController<
            '_,
            PartFeatureDefinition,
            PartFeatureFailure<EvaluationFailure>,
        >,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        observe: &mut impl FnMut(&Self, &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>]),
    ) -> Result<(), PartFeatureProgramError> {
        loop {
            require_replay_current(cancelled(), controller.records().len())?;
            let Some(step) = controller
                .advance()
                .map_err(PartFeatureProgramError::Reads)?
            else {
                return Ok(());
            };
            if let FeatureReplayStep::Evaluate(id) = step {
                self.evaluate_observed_step(snapshot, backend, controller, id, options, cancelled)?;
            }
            observe(self, controller.records());
        }
    }

    fn evaluate_observed_step(
        &mut self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        controller: &mut FeatureReplayController<
            '_,
            PartFeatureDefinition,
            PartFeatureFailure<EvaluationFailure>,
        >,
        id: crate::feature::FeatureId,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PartFeatureProgramError> {
        self.refresh_sketch_references(snapshot, backend);
        if let Some(opts) = options {
            self.solve_feature_sketch(snapshot, id, opts, controller.records().len(), cancelled)?;
        }
        self.recompute_linked_spatial_sketches(snapshot);
        let outcome = self.evaluate_entry_timed(snapshot, backend, id);
        controller
            .record_result(id, outcome)
            .map_err(PartFeatureProgramError::Reads)
    }

    fn recompute_linked_spatial_sketches(&self, snapshot: &mut Cow<'_, DocumentSnapshot>) {
        let has_links = snapshot
            .sketches
            .spatial_sketches()
            .iter()
            .any(|sk| !sk.planar_point_links().is_empty());
        if !has_links {
            return;
        }
        let _ = snapshot
            .to_mut()
            .sketches
            .recompute_spatial_planar_links(|placed| {
                placed
                    .plane_with_axes(Some(&self.datums), &self.datums)
                    .map_err(|cause| cause.to_string())
            });
    }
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
