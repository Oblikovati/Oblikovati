// SPDX-License-Identifier: GPL-2.0-only
//! Direct prism naming and certified extrusion evaluation on `PartKernelEvaluator`.
use super::*;
use crate::feature::sketch_prism::ResolvedSketchPrism;

/// Kernel feature evaluation counts recorded by `PartKernelEvaluator`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartEvalCounts {
    pub prisms: usize,
    pub blends: usize,
    pub total: usize,
}

impl<'a> PartKernelEvaluator<'a> {
    /// Bind a document and fixed resolution; example: `PartKernelEvaluator::new(&history, document, resolution)`.
    pub fn new(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        resolution: PrismResolution,
    ) -> Self {
        Self::with_policy(history, document, PrismResolutionPolicy::Fixed(resolution))
    }

    /// Inspect the exact kernel feature evaluation counts recorded on this evaluator.
    pub fn eval_counts(&self) -> PartEvalCounts {
        self.eval_counts
    }

    pub(crate) fn record_evaluation(&mut self) {
        self.eval_counts.total += 1;
    }

    pub(crate) fn record_prism_evaluation(&mut self) {
        self.eval_counts.prisms += 1;
        self.eval_counts.total += 1;
    }

    pub(crate) fn record_blend_evaluation(&mut self) {
        self.eval_counts.blends += 1;
        self.eval_counts.total += 1;
    }
}

impl PartKernelEvaluator<'_> {
    pub(super) fn evaluate_diagnostic_prism(
        &self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let snapshot = crate::kernel::sketch_prism::evaluate_resolved_prism(input)
            .map_err(|cause| cause.for_feature(feature))?;
        let output = PrismOutputName {
            feature,
            sketch,
            slot: 0,
        };
        self.attach_verified_prism(output, snapshot)
            .map_err(|cause| cause.for_feature(feature))
    }

    pub(super) fn evaluate_certified_prism(
        &self,
        feature: FeatureId,
        policy: PrismResolutionPolicy,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let (result, resolution) =
            crate::kernel::sketch_prism::certified::evaluate_feature(input, policy, feature)?;
        let output = PrismOutputName {
            feature,
            sketch,
            slot: 0,
        };
        self.name_certified_prism(output, result, resolution)
    }

    pub(super) fn evaluate_certified_prism_outputs(
        &self,
        feature: FeatureId,
        policy: PrismResolutionPolicy,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedPrismSnapshot>, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let slots: Vec<u32> = std::iter::once(0)
            .chain(input.additional_outputs.iter().map(|o| o.slot))
            .collect();
        let (bodies, res) = crate::kernel::sketch_prism::certified::evaluate_feature_outputs(
            input, policy, feature,
        )?;
        slots
            .into_iter()
            .zip(bodies)
            .map(|(slot, b)| self.name_prism_slot(feature, sketch, slot, b, res))
            .collect()
    }

    fn name_prism_slot(
        &self,
        feature: FeatureId,
        sketch: crate::document_sketch::DocumentSketchId,
        slot: u32,
        body: crate::kernel::CertifiedPrismSnapshot,
        resolution: PrismResolution,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        self.name_certified_prism(
            PrismOutputName {
                feature,
                sketch,
                slot,
            },
            body,
            resolution,
        )
    }

    fn attach_verified_prism(
        &self,
        output: PrismOutputName,
        snapshot: PrismProbeSnapshot,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let named = attach_names(snapshot, self.document, output, self.scope.clone())
            .map_err(|message| naming_decline(output.sketch, message))?;
        named
            .verify_written_names(self.history, self.document, output)
            .map_err(|message| naming_decline(output.sketch, message))?;
        Ok(named)
    }

    fn name_certified_prism(
        &self,
        out: PrismOutputName,
        res: crate::kernel::CertifiedPrismSnapshot,
        resolution: PrismResolution,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let mut named = self
            .attach_verified_prism(out, res.body)
            .map_err(|e| e.for_feature(out.feature))?;
        self.bind_certified_subentities(&mut named, out, &res.subentities, res.subentity_shapes)?;
        named.certification = Some(CertifiedPrismEvidence {
            resolution,
            achieved_tolerance: res.achieved_tolerance,
            subentities: res.subentities,
            vertex_sources: res.vertex_sources,
        });
        Ok(named)
    }

    fn bind_certified_subentities(
        &self,
        named: &mut NamedPrismSnapshot,
        output: PrismOutputName,
        subentities: &crate::kernel::prism::PrismSubentityHistory,
        shapes: Vec<martensite_tkbrep::topods::Shape>,
    ) -> Result<(), EvaluationFailure> {
        named
            .bind_subentities(self.history, self.document, output, subentities, shapes)
            .map_err(|m| naming_decline(output.sketch, m).for_feature(output.feature))
    }
}

/// Replay a stored feature through the concrete certified kernel evaluator.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_certified_named_sketch_prism<H: crate::eval_source::PartHistoryOwner + ?Sized>(
    history: &H,
    document: DocumentGuid,
    feature: FeatureId,
    resolution: PrismResolution,
) -> Result<NamedPrismSnapshot, String> {
    let snapshot = history.current_part_snapshot();
    let scope = history.evaluation_scope();
    let mut evaluator = PartKernelEvaluator::new(&scope, document, resolution);
    let evaluation = snapshot
        .evaluate_part_features(&mut evaluator)
        .map_err(|cause| cause.to_string())?;
    current_prism_result(evaluation, feature)
}

fn naming_decline(
    sketch: crate::document_sketch::DocumentSketchId,
    message: String,
) -> EvaluationFailure {
    Phase::Naming
        .refused(Kind::InvalidReference, Entity::Body, message)
        .with_sketch_identity(sketch)
}

#[cfg(test)]
#[path = "prism_naming_tests.rs"]
mod tests;
