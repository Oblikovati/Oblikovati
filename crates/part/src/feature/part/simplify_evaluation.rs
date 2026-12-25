// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Simplify body exclusion and envelope replacement during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{
    FeatureId,
    simplify::{SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode},
};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_simplify(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SimplifyDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = definition.resolve();
        let live_slots = self.ordered_live_slots();
        let mut excluded = Vec::new();
        let mut kept = Vec::new();
        for slot in live_slots {
            let Some(body) = self.bodies.get(&slot) else {
                continue;
            };
            let size_excluded = if resolved.exclude_by_size {
                let diagonal = backend
                    .body_bounding_diagonal(body)
                    .map_err(PartFeatureFailure::SimplifyInput)?;
                diagonal <= resolved.max_diagonal_cm + crate::tolerances::DIRECTION_TOL
            } else {
                false
            };
            let manually_selected = resolved
                .selected_bodies
                .iter()
                .any(|key| backend.verify_body_reference(body, key).is_ok());
            let is_excluded = match resolved.body_mode {
                SimplifyBodyMode::Exclude => size_excluded || manually_selected,
                SimplifyBodyMode::Include => {
                    size_excluded || (!resolved.selected_bodies.is_empty() && !manually_selected)
                }
            };
            if is_excluded {
                excluded.push(slot);
            } else {
                let envelope_selected = resolved
                    .envelope_bodies
                    .iter()
                    .any(|key| backend.verify_body_reference(body, key).is_ok());
                kept.push((slot, envelope_selected));
            }
        }
        for slot in excluded {
            self.bodies.remove(&slot);
            self.body_lineage.retire(slot);
        }
        if resolved.remove_internal_bodies {
            let hidden = self.remove_hidden_bodies(backend)?;
            kept.retain(|(slot, _)| !hidden.contains(slot));
        }
        match resolved.envelope_mode {
            SimplifyEnvelopeMode::None => Ok(()),
            SimplifyEnvelopeMode::AllInOne => {
                // Without a selection, the envelope goes around all bodies.
                let has_all = resolved.envelope_bodies.is_empty();
                kept.retain(|(_, selected)| has_all || *selected);
                if kept.is_empty() {
                    return Ok(());
                }
                let kept_slots: Vec<BodySlot> = kept.iter().map(|(slot, _)| *slot).collect();
                let refs: Vec<&crate::kernel::NamedSolid> = kept_slots
                    .iter()
                    .filter_map(|slot| self.bodies.get(slot))
                    .collect();
                let envelope = backend.evaluate_simplify_envelope(
                    feature,
                    &refs,
                    0,
                    resolved.envelope_type,
                )?;
                let target_slot = BodySlot::from(feature);
                for slot in &kept_slots {
                    self.bodies.remove(slot);
                    self.body_lineage.retire(*slot);
                }
                self.body_lineage
                    .register(feature)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.bodies.insert(target_slot, envelope);
                Ok(())
            }
            SimplifyEnvelopeMode::EachTopLevel | SimplifyEnvelopeMode::SelectedBodies => {
                let targets: Vec<BodySlot> = kept
                    .into_iter()
                    .filter(|(_, selected)| {
                        resolved.envelope_mode == SimplifyEnvelopeMode::EachTopLevel || *selected
                    })
                    .map(|(slot, _)| slot)
                    .collect();
                if targets.is_empty() {
                    return Ok(());
                }
                let mut replacements = Vec::with_capacity(targets.len());
                let mut new_slots = BTreeSet::new();
                for (index, slot) in targets.into_iter().enumerate() {
                    let Some(body) = self.bodies.get(&slot) else {
                        continue;
                    };
                    let output = u32::try_from(index).map_err(|_| {
                        PartFeatureFailure::SimplifyInput(format!(
                            "simplify envelope output {index}: expected u32 index"
                        ))
                    })?;
                    let envelope = backend.evaluate_simplify_envelope(
                        feature,
                        &[body],
                        output,
                        resolved.envelope_type,
                    )?;
                    let next_slot = BodySlot { feature, output };
                    new_slots.insert(next_slot);
                    replacements.push((slot, next_slot, envelope));
                }
                let lineage_pairs: Vec<(BodySlot, BodySlot)> = replacements
                    .iter()
                    .map(|(old_slot, new_slot, _)| (*old_slot, *new_slot))
                    .collect();
                self.body_lineage
                    .replace_many(&lineage_pairs, feature, new_slots)
                    .map_err(PartFeatureFailure::BodyReference)?;
                for (old_slot, new_slot, envelope) in replacements {
                    self.bodies.remove(&old_slot);
                    self.bodies.insert(new_slot, envelope);
                }
                Ok(())
            }
        }
    }

    /// A body inside another one is not visible in the result. Two equal bodies hide neither of
    /// them, because their vertices are on the boundary.
    fn remove_hidden_bodies(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
    ) -> Result<BTreeSet<BodySlot>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let mut hidden = BTreeSet::new();
        for (slot, inner) in &self.bodies {
            let others = self.bodies.iter().filter(|(other, _)| *other != slot);
            for (_, outer) in others {
                let is_hidden = backend.is_body_hidden_in(inner, outer);
                if is_hidden.map_err(PartFeatureFailure::SimplifyInput)? {
                    let _ = hidden.insert(*slot);
                    break;
                }
            }
        }
        for slot in &hidden {
            self.bodies.remove(slot);
            self.body_lineage.retire(*slot);
        }
        Ok(hidden)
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
