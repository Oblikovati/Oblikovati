// SPDX-License-Identifier: GPL-2.0-only
//! Multi-body and auto-scoped SketchPrism Boolean evaluation (#4356).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodySlot,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        sketch_prism::{
            PrismBoolean, ResolvedSketchPrism, SketchPrismDefinition, SketchPrismTarget,
            ThroughAllDirection,
        },
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replace_with_multibody_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        op: PrismBoolean,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let targets = self.resolve_multibody_prism_targets(backend, definition)?;
        let slots: Vec<BodySlot> = targets.iter().map(|(slot, _)| *slot).collect();
        let bodies = self.borrow_prism_target_bodies(&slots, op)?;
        let input = self.resolve_multibody_prism_input(snapshot, backend, definition, &bodies)?;
        let results = backend.evaluate_multibody_prism_boolean(feature, &bodies, input, op)?;
        verify_multibody_refs(backend, op, &targets, &results)?;
        self.commit_multibody_prism_results(feature, op, &slots, results)
    }

    pub(super) fn replace_with_auto_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        op: PrismBoolean,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let candidate_slots = self.active_solid_body_slots();
        let candidates = self.borrow_prism_target_bodies(&candidate_slots, op)?;
        let input =
            self.resolve_multibody_prism_input(snapshot, backend, definition, &candidates)?;
        let (matched, results) =
            backend.evaluate_auto_prism_boolean(feature, &candidates, input, op)?;
        let slots: Vec<BodySlot> = matched.into_iter().map(|i| candidate_slots[i]).collect();
        self.commit_multibody_prism_results(feature, op, &slots, results)
    }

    fn resolve_multibody_prism_targets(
        &self,
        backend: &PartKernelEvaluator<'_>,
        definition: &SketchPrismDefinition,
    ) -> Result<Vec<(BodySlot, Vec<u8>)>, PartFeatureFailure<EvaluationFailure>> {
        let mut seen = BTreeSet::new();
        let mut resolved = Vec::new();
        for target in definition.all_boolean_targets() {
            let slot = self.resolve_prism_target_slot(backend, target)?;
            if !seen.insert(slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "extrude target slot {slot:?}: expected distinct target bodies"
                )));
            }
            resolved.push((slot, target.key().to_vec()));
        }
        Ok(resolved)
    }

    fn resolve_prism_target_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        target: &SketchPrismTarget,
    ) -> Result<BodySlot, PartFeatureFailure<EvaluationFailure>> {
        resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            target.source(),
            target.key(),
        )
        .map_err(PartFeatureFailure::BodyReference)
    }

    fn active_solid_body_slots(&self) -> Vec<BodySlot> {
        self.bodies
            .iter()
            .filter(|(_, body)| !body.is_surface())
            .map(|(&slot, _)| slot)
            .collect()
    }

    fn borrow_prism_target_bodies(
        &self,
        slots: &[BodySlot],
        op: PrismBoolean,
    ) -> Result<Vec<&NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        slots
            .iter()
            .map(|slot| {
                self.bodies.get(slot).ok_or_else(|| {
                    PartFeatureFailure::BodyReference(format!(
                        "extrude {op} target slot {slot:?}: expected an active solid body"
                    ))
                })
            })
            .collect()
    }

    fn resolve_multibody_prism_input<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        definition: &'a SketchPrismDefinition,
        bodies: &[&NamedSolid],
    ) -> Result<ResolvedSketchPrism<'a>, PartFeatureFailure<EvaluationFailure>> {
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        definition
            .resolve_with_datums(snapshot, &self.datums, &resolver, |plane, direction| {
                combined_through_all_span(backend, bodies, plane, direction)
            })
            .map_err(PartFeatureFailure::Inputs)
    }

    fn commit_multibody_prism_results(
        &mut self,
        feature: FeatureId,
        op: PrismBoolean,
        slots: &[BodySlot],
        mut results: Vec<Vec<NamedSolid>>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if op == PrismBoolean::Join {
            let flat = results.into_iter().flatten().collect();
            return self.commit_joined_multibody_prism(feature, slots, flat);
        }
        if slots.len() == 1 && results.len() == 1 && results[0].len() == 1 {
            return self.commit_replaced_body(slots[0], feature, results.remove(0).remove(0));
        }
        self.commit_replaced_grouped_bodies(feature, slots, results)
    }

    fn commit_joined_multibody_prism(
        &mut self,
        feature: FeatureId,
        slots: &[BodySlot],
        mut results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if slots.is_empty() || results.len() != 1 {
            return Err(PartFeatureFailure::BodyReference(format!(
                "extrude Join outputs {} for {} targets: expected 1 unified solid",
                results.len(),
                slots.len()
            )));
        }
        self.commit_replaced_body(slots[0], feature, results.remove(0))?;
        for &absorbed in &slots[1..] {
            self.bodies.remove(&absorbed);
            self.body_lineage.retire(absorbed);
        }
        Ok(())
    }

    fn commit_replaced_grouped_bodies(
        &mut self,
        feature: FeatureId,
        old_slots: &[BodySlot],
        groups: Vec<Vec<NamedSolid>>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let (new_slots, replacements, flat) =
            allocate_grouped_replacement_slots(feature, old_slots, groups)?;
        self.body_lineage
            .replace_many_with_outputs(&replacements, feature, new_slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        for &old_slot in old_slots {
            self.bodies.remove(&old_slot);
        }
        self.bodies.extend(new_slots.into_iter().zip(flat));
        Ok(())
    }

    pub(super) fn commit_replaced_many_bodies(
        &mut self,
        feature: FeatureId,
        old_slots: &[BodySlot],
        results: Vec<NamedSolid>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let (new_slots, replacements) =
            allocate_replacement_slots(feature, old_slots, results.len())?;
        self.body_lineage
            .replace_many(&replacements, feature, new_slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        for &old_slot in old_slots {
            self.bodies.remove(&old_slot);
        }
        self.bodies.extend(new_slots.into_iter().zip(results));
        Ok(())
    }
}

fn verify_multibody_refs(
    backend: &PartKernelEvaluator<'_>,
    op: PrismBoolean,
    targets: &[(BodySlot, Vec<u8>)],
    results: &[Vec<NamedSolid>],
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    if op == PrismBoolean::Join {
        return verify_joined_ref(backend, &targets[0].1, results);
    }
    for (group, (_, key)) in results.iter().zip(targets) {
        if let [single] = group.as_slice() {
            backend
                .verify_body_reference(single, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
    }
    Ok(())
}

fn verify_joined_ref(
    backend: &PartKernelEvaluator<'_>,
    key: &[u8],
    results: &[Vec<NamedSolid>],
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    let Some(joined) = results.first().and_then(|g| g.first()) else {
        return Ok(());
    };
    backend
        .verify_body_reference(joined, key)
        .map_err(PartFeatureFailure::BodyReference)
}

fn combined_through_all_span(
    backend: &PartKernelEvaluator<'_>,
    bodies: &[&NamedSolid],
    plane: crate::sketch::SketchPlane,
    direction: ThroughAllDirection,
) -> Result<(f64, f64), String> {
    let mut iter = bodies.iter();
    let first = iter
        .next()
        .ok_or_else(|| "through-all extent: expected at least one target solid body".to_owned())?;
    let (mut lo, mut hi) = backend.prism_through_all_span(first, plane, direction)?;
    for body in iter {
        let (b_lo, b_hi) = backend.prism_through_all_span(body, plane, direction)?;
        lo = lo.min(b_lo);
        hi = hi.max(b_hi);
    }
    Ok((lo, hi))
}

type SlotReplacements = (Vec<BodySlot>, Vec<(BodySlot, BodySlot)>);

type GroupedSlotReplacements = (
    Vec<BodySlot>,
    Vec<(BodySlot, BTreeSet<BodySlot>)>,
    Vec<NamedSolid>,
);

fn allocate_grouped_replacement_slots(
    feature: FeatureId,
    old_slots: &[BodySlot],
    groups: Vec<Vec<NamedSolid>>,
) -> Result<GroupedSlotReplacements, PartFeatureFailure<EvaluationFailure>> {
    if old_slots.len() != groups.len() {
        return Err(PartFeatureFailure::BodyReference(format!(
            "extrude output groups {} for {} targets: expected 1 group per target",
            groups.len(),
            old_slots.len()
        )));
    }
    let total: usize = groups.iter().map(Vec::len).sum();
    let new_slots = allocate_output_slots(feature, total)?;
    let (replacements, flat) = partition_grouped_slots(old_slots, &new_slots, groups);
    Ok((new_slots, replacements, flat))
}

fn partition_grouped_slots(
    old_slots: &[BodySlot],
    new_slots: &[BodySlot],
    groups: Vec<Vec<NamedSolid>>,
) -> (Vec<(BodySlot, BTreeSet<BodySlot>)>, Vec<NamedSolid>) {
    let mut cursor = 0usize;
    let mut replacements = Vec::with_capacity(old_slots.len());
    let mut flat = Vec::with_capacity(new_slots.len());
    for (&old_slot, group) in old_slots.iter().zip(groups) {
        let end = cursor + group.len();
        replacements.push((old_slot, new_slots[cursor..end].iter().copied().collect()));
        flat.extend(group);
        cursor = end;
    }
    (replacements, flat)
}

fn allocate_replacement_slots(
    feature: FeatureId,
    old_slots: &[BodySlot],
    result_count: usize,
) -> Result<SlotReplacements, PartFeatureFailure<EvaluationFailure>> {
    if old_slots.len() != result_count {
        return Err(PartFeatureFailure::BodyReference(format!(
            "extrude outputs {result_count} for {} targets: expected 1-to-1 replacement",
            old_slots.len()
        )));
    }
    let new_slots = allocate_output_slots(feature, result_count)?;
    let replacements = old_slots
        .iter()
        .copied()
        .zip(new_slots.iter().copied())
        .collect();
    Ok((new_slots, replacements))
}

fn allocate_output_slots(
    feature: FeatureId,
    count: usize,
) -> Result<Vec<BodySlot>, PartFeatureFailure<EvaluationFailure>> {
    (0..count)
        .map(|index| {
            let output = u32::try_from(index).map_err(|_| {
                PartFeatureFailure::BodyReference(format!(
                    "extrude output index {index}: expected u32 slot index"
                ))
            })?;
            Ok(BodySlot { feature, output })
        })
        .collect()
}
