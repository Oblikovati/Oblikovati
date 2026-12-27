// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Mirror for surfacing features (`FeatureKind::Surfacing`), committing
//! each mirrored surface as a new surface body while preserving the original (CAR-01, #4253).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{
    FeatureId,
    mirror::{
        MirrorDefinition, ResolvedMirrorFeature, ResolvedMirrorFeatureKind, ResolvedMirrorPlane,
    },
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_mirror_surfacing(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let mut results = Vec::with_capacity(recipe.sources.len());
        for &source_id in &recipe.sources {
            let source_body = self.require_mirror_surface_body(source_id)?;
            let input = ResolvedMirrorFeature {
                plane,
                compute_method: recipe.compute_method,
                target: ResolvedMirrorFeatureKind::Surfacing { source: source_id },
            };
            results.push(backend.evaluate_mirror_feature(feature, source_body, input)?);
        }
        self.register_bodies(feature, results)
    }

    fn require_mirror_surface_body(
        &self,
        source_id: FeatureId,
    ) -> Result<&crate::kernel::NamedSolid, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let slot = self
            .body_lineage
            .candidates(source_id)
            .find(|slot| self.bodies.contains_key(slot))
            .ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "mirror surfacing source {source_id:?}: expected an active surface body"
                ))
            })?;
        self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "mirror surfacing source slot {slot:?}: expected an active surface body"
            ))
        })
    }
}
