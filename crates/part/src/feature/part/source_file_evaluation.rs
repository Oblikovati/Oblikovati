// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate the features that take their bodies from another file.
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{
        FeatureId,
        derived_part::{DeriveMirrorPlane, DerivedPartDefinition},
        imported_model::ImportedModelDefinition,
    },
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_derived_part(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &DerivedPartDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if !definition.include_bodies() {
            return Ok(());
        }
        let plane = definition.mirror_plane().map(DeriveMirrorPlane::reference);
        let plane = plane.map(|plane| self.resolve_plane_ref(plane)).transpose();
        let plane = plane.map_err(|cause| {
            PartFeatureFailure::DerivedPartInput(format!("derive mirror plane: {cause}"))
        })?;
        let input = definition.resolve(plane);
        let body = backend.evaluate_derived_part(feature, input)?;
        self.register_single_body(feature, body)
    }

    pub(super) fn evaluate_imported_model(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ImportedModelDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let body = backend.evaluate_imported_model(feature, definition.resolve())?;
        self.register_single_body(feature, body)
    }
}
