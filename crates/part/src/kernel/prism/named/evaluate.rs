// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::sketch_prism::ResolvedSketchPrism;
/// Name native results inside the common replay before the session publishes them.
pub(super) struct NamedPrismEvaluator<'a> {
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    scope: EvaluationScope,
}
impl<'a> NamedPrismEvaluator<'a> {
    /// Bind one document namespace and live owner; example: `NamedPrismEvaluator::new(session.history(), guid)`.
    pub(super) fn new(history: &'a DocumentEditHistory, document: DocumentGuid) -> Self {
        Self {
            history,
            document,
            scope: history.evaluation_scope(),
        }
    }
}
impl NamedPrismEvaluator<'_> {
    pub(super) fn verify_body_reference(
        &self,
        body: &NamedPrismSnapshot,
        key: &[u8],
    ) -> Result<(), String> {
        body.body_report(self.history, self.document, key)
            .map(|_| ())
    }
    pub(super) fn resolve_planar_face(
        &self,
        body: &NamedPrismSnapshot,
        key: &[u8],
    ) -> Result<crate::sketch::SketchPlane, String> {
        body.face_plane(self.history, self.document, key)
    }
    pub(super) fn evaluate_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        self.evaluate_named(feature, input)
            .map_err(|cause| cause.for_feature(feature))
    }
}
impl NamedPrismEvaluator<'_> {
    fn evaluate_named(
        &self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let snapshot = crate::kernel::sketch_prism::evaluate_resolved_prism(input)?;
        self.attach_verified(
            PrismOutputName {
                feature,
                sketch,
                slot: 0,
            },
            snapshot,
        )
    }
    fn attach_verified(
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
}

/// Inject an explicit model resolution into certified, named feature replay.
pub(super) struct CertifiedNamedPrismEvaluator<'a> {
    names: NamedPrismEvaluator<'a>,
    resolution: PrismResolutionPolicy,
}
impl<'a> CertifiedNamedPrismEvaluator<'a> {
    /// Bind the document and its explicit resolution; example: `CertifiedNamedPrismEvaluator::new(&history, guid, resolution)`.
    pub(super) fn new(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        resolution: PrismResolution,
    ) -> Self {
        Self {
            names: NamedPrismEvaluator::new(history, document),
            resolution: PrismResolutionPolicy::Fixed(resolution),
        }
    }
    /// Bind the same per-sketch policy used by profile discovery.
    /// Example: `CertifiedNamedPrismEvaluator::with_policy(history, guid, policy)`.
    pub(super) fn with_policy(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        resolution: PrismResolutionPolicy,
    ) -> Self {
        Self {
            names: NamedPrismEvaluator::new(history, document),
            resolution,
        }
    }
}
impl CertifiedNamedPrismEvaluator<'_> {
    pub(crate) fn resolution_policy(&self) -> PrismResolutionPolicy {
        self.resolution
    }
    pub(super) fn evaluate_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let (result, resolution) =
            crate::kernel::sketch_prism::certified::evaluate_feature(input, self.resolution, feature)?;
        self.name_certified(
            PrismOutputName {
                feature,
                sketch,
                slot: 0,
            },
            result,
            resolution,
        )
    }

    pub(super) fn evaluate_prism_outputs(
        &self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedPrismSnapshot>, EvaluationFailure> {
        let sketch = input.sketch.sketch.id();
        let slots =
            std::iter::once(0).chain(input.additional_outputs.iter().map(|output| output.slot));
        let (bodies, resolution) = crate::kernel::sketch_prism::certified::evaluate_feature_outputs(
            input,
            self.resolution,
            feature,
        )?;
        slots
            .zip(bodies)
            .map(|(slot, body)| {
                self.name_certified(
                    PrismOutputName {
                        feature,
                        sketch,
                        slot,
                    },
                    body,
                    resolution,
                )
            })
            .collect()
    }

    fn name_certified(
        &self,
        output: PrismOutputName,
        result: crate::kernel::CertifiedPrismSnapshot,
        resolution: PrismResolution,
    ) -> Result<NamedPrismSnapshot, EvaluationFailure> {
        let mut named = self
            .names
            .attach_verified(output, result.body)
            .map_err(|error| error.for_feature(output.feature))?;
        named
            .bind_subentities(
                self.names.history,
                self.names.document,
                output,
                &result.subentities,
                result.subentity_shapes,
            )
            .map_err(|message| {
                naming_decline(output.sketch, message).for_feature(output.feature)
            })?;
        named.certification = Some(CertifiedPrismEvidence {
            resolution,
            achieved_tolerance: result.achieved_tolerance,
            subentities: result.subentities,
            vertex_sources: result.vertex_sources,
        });
        Ok(named)
    }
}

/// Replay a stored feature through the certified evaluator; example: `retain_certified_named_sketch_prism(&history, guid, feature, resolution)?`.
pub fn retain_certified_named_sketch_prism<H: crate::eval_source::PartHistoryOwner + ?Sized>(
    history: &H,
    document: DocumentGuid,
    feature: FeatureId,
    resolution: PrismResolution,
) -> Result<NamedPrismSnapshot, String> {
    let snapshot = history.current_part_snapshot();
    let scope = history.evaluation_scope();
    let evaluation = snapshot
        .evaluate_part_features(&mut CertifiedNamedSolidEvaluator::new(
            &scope, document, resolution,
        ))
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
#[path = "evaluate_tests.rs"]
mod tests;
