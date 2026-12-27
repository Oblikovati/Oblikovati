// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate the features that take their bodies from another file.
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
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

    /// Each solid and each free surface of the file is one body.
    pub(super) fn evaluate_imported_model(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ImportedModelDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let found = backend.evaluate_imported_model(feature, &definition.resolve())?;
        let (names, bodies): (Vec<_>, Vec<_>) =
            found.into_iter().map(|one| (one.name, one.body)).unzip();
        self.register_bodies(feature, bodies)?;
        let names = names.into_iter().flatten().collect();
        self.file_names.insert(feature, names);
        Ok(())
    }

    /// Register the new bodies of a feature, one output for each body.
    pub(super) fn register_bodies(
        &mut self,
        feature: FeatureId,
        mut bodies: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if bodies.len() == 1 {
            return self.register_single_body(feature, bodies.remove(0));
        }
        let slots = output_slots(feature, bodies.len())?;
        self.body_lineage
            .register_outputs(feature, slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(slots.into_iter().zip(bodies));
        Ok(())
    }
}

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    /// The name of an imported body in its file; `key` is its reference key in hexadecimal digits.
    /// Example: `evaluation.file_body_name(&hex_key(key))`.
    pub(crate) fn file_body_name(&self, key: &str) -> Option<&str> {
        let mut files = self.file_names.values();
        files.find_map(|names| names.get(key)).map(String::as_str)
    }
}

/// The places of the bodies of one feature, in the order of its results.
pub(super) fn output_slots(
    feature: FeatureId,
    count: usize,
) -> Result<Vec<BodySlot>, PartFeatureFailure<EvaluationFailure>> {
    let slots = (0..count).map(|index| {
        let output = u32::try_from(index).map_err(|_| {
            let cause = format!("feature {feature:?} output {index}: expected a u32 slot index");
            PartFeatureFailure::BodyReference(cause)
        })?;
        Ok(BodySlot { feature, output })
    });
    slots.collect()
}
