// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Simplify body exclusion and envelope replacement during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{
    FeatureId,
    simplify::{SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode},
};
use std::collections::BTreeSet;

type SimplifyFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;
type SimplifyPartition = (Vec<BodySlot>, Vec<(BodySlot, bool)>);

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_simplify(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SimplifyDefinition,
    ) -> Result<(), SimplifyFailure> {
        let resolved = definition.resolve();
        let (excluded, mut kept) = self.partition_simplify_bodies(backend, &resolved)?;
        self.retire_slots(excluded);
        if resolved.remove_internal_bodies {
            let hidden = self.remove_hidden_bodies(backend)?;
            kept.retain(|(slot, _)| !hidden.contains(slot));
        }
        self.apply_simplify_envelopes(backend, feature, &resolved, kept)
    }

    fn apply_simplify_envelopes(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        kept: Vec<(BodySlot, bool)>,
    ) -> Result<(), SimplifyFailure> {
        match resolved.envelope_mode {
            SimplifyEnvelopeMode::None => Ok(()),
            SimplifyEnvelopeMode::AllInOne => {
                self.apply_all_in_one_envelope(backend, feature, resolved, kept)
            }
            SimplifyEnvelopeMode::EachTopLevel | SimplifyEnvelopeMode::SelectedBodies => {
                self.apply_per_body_envelopes(backend, feature, resolved, kept)
            }
        }
    }

    fn partition_simplify_bodies(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        resolved: &crate::feature::simplify::ResolvedSimplify,
    ) -> Result<SimplifyPartition, SimplifyFailure> {
        let (mut excluded, mut kept) = (Vec::new(), Vec::new());
        for slot in self.ordered_live_slots() {
            if let Some(body) = self.bodies.get(&slot) {
                if is_body_excluded(backend, body, resolved)? {
                    excluded.push(slot);
                } else {
                    kept.push((
                        slot,
                        matches_any_body_ref(backend, body, &resolved.envelope_bodies),
                    ));
                }
            }
        }
        Ok((excluded, kept))
    }

    fn apply_all_in_one_envelope(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        mut kept: Vec<(BodySlot, bool)>,
    ) -> Result<(), SimplifyFailure> {
        let has_all = resolved.envelope_bodies.is_empty();
        kept.retain(|(_, selected)| has_all || *selected);
        let slots: Vec<BodySlot> = kept.iter().map(|(slot, _)| *slot).collect();
        if slots.is_empty() {
            return Ok(());
        }
        let refs: Vec<_> = slots.iter().filter_map(|s| self.bodies.get(s)).collect();
        let env = backend.evaluate_simplify_envelope(feature, &refs, 0, resolved.envelope_type)?;
        self.retire_slots(slots);
        self.register_single_body(feature, env)
    }

    fn apply_per_body_envelopes(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        kept: Vec<(BodySlot, bool)>,
    ) -> Result<(), SimplifyFailure> {
        let targets: Vec<BodySlot> = kept
            .into_iter()
            .filter(|(_, s)| resolved.envelope_mode == SimplifyEnvelopeMode::EachTopLevel || *s)
            .map(|(slot, _)| slot)
            .collect();
        if targets.is_empty() {
            return Ok(());
        }
        let (replacements, new_slots) =
            self.build_per_body_envelopes(backend, feature, resolved.envelope_type, targets)?;
        self.commit_per_body_envelopes(feature, replacements, new_slots)
    }

    fn build_per_body_envelopes(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        envelope_type: crate::feature::simplify::SimplifyEnvelopeType,
        targets: Vec<BodySlot>,
    ) -> Result<EnvelopeReplacements, SimplifyFailure> {
        let (mut replacements, mut new_slots) =
            (Vec::with_capacity(targets.len()), BTreeSet::new());
        for (index, slot) in targets.into_iter().enumerate() {
            if let Some(body) = self.bodies.get(&slot) {
                let output = envelope_output_index(index)?;
                let env =
                    backend.evaluate_simplify_envelope(feature, &[body], output, envelope_type)?;
                let next_slot = BodySlot { feature, output };
                new_slots.insert(next_slot);
                replacements.push((slot, next_slot, env));
            }
        }
        Ok((replacements, new_slots))
    }

    fn commit_per_body_envelopes(
        &mut self,
        feature: FeatureId,
        replacements: Vec<(BodySlot, BodySlot, crate::kernel::NamedSolid)>,
        new_slots: BTreeSet<BodySlot>,
    ) -> Result<(), SimplifyFailure> {
        let pairs: Vec<_> = replacements.iter().map(|(o, n, _)| (*o, *n)).collect();
        self.body_lineage
            .replace_many(&pairs, feature, new_slots)
            .map_err(PartFeatureFailure::BodyReference)?;
        for (old_slot, new_slot, envelope) in replacements {
            self.bodies.remove(&old_slot);
            self.bodies.insert(new_slot, envelope);
        }
        Ok(())
    }

    /// A body inside another one is not visible in the result. Two equal bodies hide neither of
    /// them, because their vertices are on the boundary.
    fn remove_hidden_bodies(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
    ) -> Result<BTreeSet<BodySlot>, SimplifyFailure> {
        let mut hidden = BTreeSet::new();
        for (slot, inner) in &self.bodies {
            let is_hidden = self.is_slot_hidden(backend, *slot, inner)?;
            if is_hidden {
                let _ = hidden.insert(*slot);
            }
        }
        self.retire_slots(hidden.iter().copied());
        Ok(hidden)
    }

    fn is_slot_hidden(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        slot: BodySlot,
        inner: &crate::kernel::NamedSolid,
    ) -> Result<bool, SimplifyFailure> {
        for (&other, outer) in &self.bodies {
            if other != slot
                && backend
                    .is_body_hidden_in(inner, outer)
                    .map_err(PartFeatureFailure::SimplifyInput)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn ordered_live_slots(&self) -> Vec<BodySlot> {
        let mut slots = Vec::new();
        let mut seen = BTreeSet::new();
        for record in &self.health {
            for (&slot, _) in self.bodies.range(BodySlot::feature_range(record.feature)) {
                if seen.insert(slot) {
                    slots.push(slot);
                }
            }
        }
        for &slot in self.bodies.keys() {
            if seen.insert(slot) {
                slots.push(slot);
            }
        }
        slots
    }
}

type EnvelopeReplacements = (
    Vec<(BodySlot, BodySlot, crate::kernel::NamedSolid)>,
    BTreeSet<BodySlot>,
);

fn envelope_output_index(index: usize) -> Result<u32, SimplifyFailure> {
    u32::try_from(index).map_err(|_| {
        PartFeatureFailure::SimplifyInput(format!(
            "simplify envelope output {index}: expected u32 index"
        ))
    })
}

fn matches_any_body_ref(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    body: &crate::kernel::NamedSolid,
    keys: &[Vec<u8>],
) -> bool {
    keys.iter()
        .any(|k| backend.verify_body_reference(body, k).is_ok())
}

fn is_body_excluded(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    body: &crate::kernel::NamedSolid,
    resolved: &crate::feature::simplify::ResolvedSimplify,
) -> Result<bool, SimplifyFailure> {
    let size_excluded = is_size_excluded(backend, body, resolved)?;
    let manual = matches_any_body_ref(backend, body, &resolved.selected_bodies);
    Ok(match resolved.body_mode {
        SimplifyBodyMode::Exclude => size_excluded || manual,
        SimplifyBodyMode::Include => {
            size_excluded || (!resolved.selected_bodies.is_empty() && !manual)
        }
    })
}

fn is_size_excluded(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    body: &crate::kernel::NamedSolid,
    resolved: &crate::feature::simplify::ResolvedSimplify,
) -> Result<bool, SimplifyFailure> {
    if !resolved.exclude_by_size {
        return Ok(false);
    }
    let diag = backend
        .body_bounding_diagonal(body)
        .map_err(PartFeatureFailure::SimplifyInput)?;
    Ok(diag <= resolved.max_diagonal_cm + crate::tolerances::DIRECTION_TOL)
}
