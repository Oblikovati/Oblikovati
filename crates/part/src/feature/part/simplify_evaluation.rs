// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Simplify body exclusion and envelope replacement during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{
    FeatureId,
    simplify::{SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode},
};
use std::collections::{BTreeMap, BTreeSet};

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
        let mut kept = self.remove_excluded_bodies(backend, &resolved)?;
        let mut results = self.simplify_envelopes(backend, feature, &resolved, &kept)?;
        if resolved.fill_internal_voids {
            // An envelope has no void, thus only the other bodies need this.
            kept.retain(|(slot, _)| !results.iter().any(|result| result.takes(*slot)));
            results.extend(self.filled_bodies(backend, feature, &kept)?);
        }
        self.commit_simplified(feature, results)
    }

    fn remove_excluded_bodies(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        resolved: &crate::feature::simplify::ResolvedSimplify,
    ) -> Result<Vec<(BodySlot, bool)>, SimplifyFailure> {
        let (excluded, mut kept) = self.partition_simplify_bodies(backend, resolved)?;
        self.retire_slots(excluded);
        if resolved.remove_internal_bodies {
            let hidden = self.remove_hidden_bodies(backend)?;
            kept.retain(|(slot, _)| !hidden.contains(slot));
        }
        Ok(kept)
    }

    fn filled_bodies(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        kept: &[(BodySlot, bool)],
    ) -> Result<Vec<Simplified>, SimplifyFailure> {
        let mut filled = Vec::new();
        for &(slot, _) in kept {
            if let Some(body) = self.bodies.get(&slot)
                && let Some(full) = backend.fill_body_voids(feature, body)?
            {
                filled.push(Simplified::Changed(slot, full));
            }
        }
        Ok(filled)
    }

    fn simplify_envelopes(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        kept: &[(BodySlot, bool)],
    ) -> Result<Vec<Simplified>, SimplifyFailure> {
        match resolved.envelope_mode {
            SimplifyEnvelopeMode::None => Ok(Vec::new()),
            SimplifyEnvelopeMode::AllInOne => {
                self.all_in_one_envelope(backend, feature, resolved, kept)
            }
            SimplifyEnvelopeMode::EachTopLevel | SimplifyEnvelopeMode::SelectedBodies => {
                self.per_body_envelopes(backend, feature, resolved, kept)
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

    fn all_in_one_envelope(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        kept: &[(BodySlot, bool)],
    ) -> Result<Vec<Simplified>, SimplifyFailure> {
        let has_all = resolved.envelope_bodies.is_empty();
        let covered = kept.iter().filter(|(_, selected)| has_all || *selected);
        let slots: Vec<BodySlot> = covered.map(|(slot, _)| *slot).collect();
        if slots.is_empty() {
            return Ok(Vec::new());
        }
        let refs: Vec<_> = slots.iter().filter_map(|s| self.bodies.get(s)).collect();
        let env = backend.evaluate_simplify_envelope(feature, &refs, 0, resolved.envelope_type)?;
        Ok(vec![Simplified::Joined(slots, env)])
    }

    fn per_body_envelopes(
        &self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        resolved: &crate::feature::simplify::ResolvedSimplify,
        kept: &[(BodySlot, bool)],
    ) -> Result<Vec<Simplified>, SimplifyFailure> {
        let has_all = resolved.envelope_mode == SimplifyEnvelopeMode::EachTopLevel;
        let mut envelopes = Vec::new();
        for &(slot, _) in kept.iter().filter(|(_, selected)| has_all || *selected) {
            if let Some(body) = self.bodies.get(&slot) {
                let output = output_index(envelopes.len())?;
                let kind = resolved.envelope_type;
                let env = backend.evaluate_simplify_envelope(feature, &[body], output, kind)?;
                envelopes.push(Simplified::Changed(slot, env));
            }
        }
        Ok(envelopes)
    }

    /// Put each result in its own output of the feature, in the order of `results`.
    fn commit_simplified(
        &mut self,
        feature: FeatureId,
        results: Vec<Simplified>,
    ) -> Result<(), SimplifyFailure> {
        let (mut pairs, mut bodies) = (Vec::new(), BTreeMap::new());
        for (index, result) in results.into_iter().enumerate() {
            let output = output_index(index)?;
            let next = BodySlot { feature, output };
            match result {
                Simplified::Changed(slot, _) => pairs.push((slot, next)),
                Simplified::Joined(ref slots, _) => self.retire_slots(slots.iter().copied()),
            }
            bodies.insert(next, result.into_body());
        }
        self.replace_simplified(feature, &pairs, bodies)
    }

    fn replace_simplified(
        &mut self,
        feature: FeatureId,
        pairs: &[(BodySlot, BodySlot)],
        bodies: BTreeMap<BodySlot, crate::kernel::NamedSolid>,
    ) -> Result<(), SimplifyFailure> {
        if bodies.is_empty() {
            return Ok(());
        }
        let outputs = bodies.keys().copied().collect();
        self.body_lineage
            .replace_many(pairs, feature, outputs)
            .map_err(PartFeatureFailure::BodyReference)?;
        for (old, _) in pairs {
            self.bodies.remove(old);
        }
        self.bodies.extend(bodies);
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

/// A body that the feature makes, with the bodies that it takes away.
enum Simplified {
    /// The new shape of one body, which keeps the references to it.
    Changed(BodySlot, crate::kernel::NamedSolid),
    /// One body around some others.
    Joined(Vec<BodySlot>, crate::kernel::NamedSolid),
}

impl Simplified {
    fn into_body(self) -> crate::kernel::NamedSolid {
        match self {
            Self::Changed(_, body) | Self::Joined(_, body) => body,
        }
    }

    fn takes(&self, slot: BodySlot) -> bool {
        match self {
            Self::Changed(source, _) => *source == slot,
            Self::Joined(sources, _) => sources.contains(&slot),
        }
    }
}

fn output_index(index: usize) -> Result<u32, SimplifyFailure> {
    u32::try_from(index).map_err(|_| {
        PartFeatureFailure::SimplifyInput(format!("simplify output {index}: expected u32 index"))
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
