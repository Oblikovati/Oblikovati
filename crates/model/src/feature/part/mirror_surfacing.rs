// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Mirror for surfacing features (`FeatureKind::Surfacing`), committing
//! each mirrored surface as a new surface body while preserving the original (CAR-01, #4253).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure, body_lineage::BodySlot,
};
use crate::feature::{
    FeatureId,
    mirror::{
        MirrorDefinition, ResolvedMirrorFeature, ResolvedMirrorFeatureKind, ResolvedMirrorPlane,
    },
};
use std::collections::BTreeSet;

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_mirror_surfacing<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let recipe = definition.recipe();
        let mut results = Vec::with_capacity(recipe.sources.len());
        for &source_id in &recipe.sources {
            let source_slot = self
                .body_lineage
                .candidates(source_id)
                .find(|slot| self.bodies.contains_key(slot))
                .ok_or_else(|| {
                    PartFeatureFailure::BodyReference(format!(
                        "mirror surfacing source {source_id:?}: expected an active surface body"
                    ))
                })?;
            let source_body = self.bodies.get(&source_slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "mirror surfacing source slot {source_slot:?}: expected an active surface body"
                ))
            })?;
            let input = ResolvedMirrorFeature {
                plane,
                compute_method: recipe.compute_method,
                target: ResolvedMirrorFeatureKind::Surfacing { source: source_id },
            };
            let mirrored = backend.evaluate_mirror_feature(feature, source_body, input)?;
            results.push(mirrored);
        }
        if results.len() == 1 {
            self.body_lineage
                .register(feature)
                .map_err(PartFeatureFailure::BodyReference)?;
            self.bodies.insert(feature.into(), results.remove(0));
            return Ok(());
        }
        let slots: Vec<_> = (0..results.len())
            .map(|index| BodySlot {
                feature,
                output: index as u32,
            })
            .collect();
        let slot_set: BTreeSet<_> = slots.iter().copied().collect();
        self.body_lineage
            .register_outputs(feature, slot_set)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }
}
