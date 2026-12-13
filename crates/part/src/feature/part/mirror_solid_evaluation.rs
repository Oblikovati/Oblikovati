// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate single- and multi-body Part Pattern Mirror in Solid mode (#3918, #4351).
use super::{
    PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    body_resolution::resolve_body_slot,
};
use crate::{
    feature::{
        FeatureId,
        mirror::{MirrorDefinition, ResolvedMirrorPlane, ResolvedMirrorSolid},
    },
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_mirror_solid(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let targets = self.resolve_mirror_target_slots(backend, definition)?;
        let surface_slots =
            self.resolve_mirror_surface_slots(&definition.recipe().included_surfaces)?;
        let target_slots: Vec<BodySlot> = targets.iter().map(|(slot, _)| *slot).collect();
        let target_bodies = self.borrow_mirror_bodies(&target_slots, "solid mirror target")?;
        let surface_bodies = self.borrow_mirror_bodies(&surface_slots, "solid mirror surface")?;
        let input = resolved_mirror_solid(definition, plane);
        let results =
            backend.evaluate_mirror_solid(feature, &target_bodies, &surface_bodies, input)?;
        self.commit_mirror_solid_outputs(backend, feature, definition, &targets, results)
    }

    fn resolve_mirror_target_slots(
        &self,
        backend: &PartKernelEvaluator<'_>,
        definition: &MirrorDefinition,
    ) -> Result<Vec<(BodySlot, Vec<u8>)>, PartFeatureFailure<EvaluationFailure>> {
        let pairs = mirror_target_pairs(definition)?;
        let mut seen = BTreeSet::new();
        let mut resolved = Vec::with_capacity(pairs.len());
        for (source, key) in pairs {
            let slot = self.resolve_unique_mirror_slot(backend, source, key, &mut seen)?;
            resolved.push((slot, key.to_vec()));
        }
        Ok(resolved)
    }

    fn resolve_unique_mirror_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        source: FeatureId,
        key: &[u8],
        seen: &mut BTreeSet<BodySlot>,
    ) -> Result<BodySlot, PartFeatureFailure<EvaluationFailure>> {
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        if !seen.insert(slot) {
            return Err(PartFeatureFailure::BodyReference(format!(
                "solid mirror target slot {slot:?}: expected distinct target bodies"
            )));
        }
        Ok(slot)
    }

    fn resolve_mirror_surface_slots(
        &self,
        included_surfaces: &[FeatureId],
    ) -> Result<Vec<BodySlot>, PartFeatureFailure<EvaluationFailure>> {
        let mut slots = Vec::with_capacity(included_surfaces.len());
        for &surface_id in included_surfaces {
            let Some(slot) = self.body_lineage.candidates(surface_id).next() else {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "solid mirror surface {surface_id:?}: expected an active surface body"
                )));
            };
            slots.push(slot);
        }
        Ok(slots)
    }

    fn borrow_mirror_bodies(
        &self,
        slots: &[BodySlot],
        label: &str,
    ) -> Result<Vec<&NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        slots
            .iter()
            .map(|slot| {
                self.bodies.get(slot).ok_or_else(|| {
                    PartFeatureFailure::BodyReference(format!(
                        "{label} slot {slot:?}: expected an active body"
                    ))
                })
            })
            .collect()
    }

    fn commit_mirror_solid_outputs(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        targets: &[(BodySlot, Vec<u8>)],
        results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        ensure_mirror_output_count(results.len(), targets.len())?;
        if definition.replaces_target_body() {
            return self.commit_replaced_mirror_solids(backend, feature, targets, results);
        }
        self.register_new_mirror_solids(feature, results)
    }

    fn register_new_mirror_solids(
        &mut self,
        feature: FeatureId,
        results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let slots = mirror_output_slots(feature, results.len())?;
        self.body_lineage
            .register_outputs(feature, slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }

    fn commit_replaced_mirror_solids(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        targets: &[(BodySlot, Vec<u8>)],
        mut results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        verify_replaced_mirror_refs(backend, &results, targets)?;
        if targets.len() == 1 && results.len() == 1 {
            return self.commit_replaced_body(targets[0].0, feature, results.remove(0));
        }
        self.commit_multi_replaced_solids(feature, targets, results)
    }

    fn commit_multi_replaced_solids(
        &mut self,
        feature: FeatureId,
        targets: &[(BodySlot, Vec<u8>)],
        results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let slots = mirror_output_slots(feature, results.len())?;
        let replacements = mirror_slot_replacements(targets, &slots);
        self.body_lineage
            .replace_many(&replacements, feature, slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        for &(old_slot, _) in &replacements {
            self.bodies.remove(&old_slot);
        }
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }
}

fn resolved_mirror_solid(
    definition: &MirrorDefinition,
    plane: ResolvedMirrorPlane,
) -> ResolvedMirrorSolid {
    let recipe = definition.recipe();
    ResolvedMirrorSolid {
        plane,
        remove_original: recipe.remove_original,
        operation: recipe.solid_operation,
    }
}

fn mirror_target_pairs(
    definition: &MirrorDefinition,
) -> Result<Vec<(FeatureId, &[u8])>, PartFeatureFailure<EvaluationFailure>> {
    let keys = definition.target_bodies();
    let sources = definition.solid_body_sources();
    if keys.is_empty() || keys.len() != sources.len() {
        return Err(PartFeatureFailure::BodyReference(format!(
            "solid mirror target_bodies={} solid_body_sources={}: expected matching non-empty target body keys and sources",
            keys.len(),
            sources.len()
        )));
    }
    Ok(sources.iter().copied().zip(keys).collect())
}

fn ensure_mirror_output_count(
    actual: usize,
    expected: usize,
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    if actual < expected {
        return Err(PartFeatureFailure::BodyReference(format!(
            "solid mirror outputs {actual}: expected at least {expected} mirrored bodies"
        )));
    }
    Ok(())
}

fn verify_replaced_mirror_refs(
    backend: &PartKernelEvaluator<'_>,
    results: &[NamedSolid],
    targets: &[(BodySlot, Vec<u8>)],
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    for (result, (_, key)) in results.iter().zip(targets) {
        backend
            .verify_body_reference(result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
    }
    Ok(())
}

fn mirror_slot_replacements(
    targets: &[(BodySlot, Vec<u8>)],
    slots: &[BodySlot],
) -> Vec<(BodySlot, BodySlot)> {
    targets
        .iter()
        .zip(slots)
        .map(|((old_slot, _), &new_slot)| (*old_slot, new_slot))
        .collect()
}

fn mirror_output_slots(
    feature: FeatureId,
    count: usize,
) -> Result<Vec<BodySlot>, PartFeatureFailure<EvaluationFailure>> {
    (0..count)
        .map(|index| {
            let output = u32::try_from(index).map_err(|_| {
                PartFeatureFailure::BodyReference(format!(
                    "solid mirror output index {index}: expected u32 slot index"
                ))
            })?;
            Ok(BodySlot { feature, output })
        })
        .collect()
}
