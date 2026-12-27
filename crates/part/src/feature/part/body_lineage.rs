// SPDX-License-Identifier: GPL-2.0-only
//! Route producer namespaces to current body slots across replacing operations.
use crate::feature::FeatureId;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::RangeInclusive,
};

/// An authored output identity within its producing feature.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct BodySlot {
    pub(super) feature: FeatureId,
    pub(super) output: u32,
}
impl From<FeatureId> for BodySlot {
    fn from(feature: FeatureId) -> Self {
        Self { feature, output: 0 }
    }
}
impl BodySlot {
    pub(super) fn feature_range(feature: FeatureId) -> RangeInclusive<Self> {
        Self::from(feature)..=Self {
            feature,
            output: u32::MAX,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum OutputSlots {
    Empty,
    Single(BodySlot),
    Multiple(BTreeSet<BodySlot>),
}
impl OutputSlots {
    fn from_set(slots: BTreeSet<BodySlot>) -> Self {
        match slots.len() {
            0 => Self::Empty,
            1 => Self::Single(slots.into_iter().next().expect("single slot")),
            _ => Self::Multiple(slots),
        }
    }
    fn contains(&self, slot: &BodySlot) -> bool {
        match self {
            Self::Empty => false,
            Self::Single(only) => only == slot,
            Self::Multiple(set) => set.contains(slot),
        }
    }
    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Single(_) => 1,
            Self::Multiple(set) => set.len(),
        }
    }
    fn insert(&mut self, slot: BodySlot) {
        match self {
            Self::Empty => *self = Self::Single(slot),
            Self::Single(only) if *only == slot => {}
            Self::Single(only) => {
                let mut set = BTreeSet::new();
                set.insert(*only);
                set.insert(slot);
                *self = Self::Multiple(set);
            }
            Self::Multiple(set) => {
                set.insert(slot);
            }
        }
    }
    fn remove(&mut self, slot: &BodySlot) -> bool {
        match self {
            Self::Empty => false,
            Self::Single(only) if only == slot => {
                *self = Self::Empty;
                true
            }
            Self::Single(_) => false,
            Self::Multiple(set) => {
                let removed = set.remove(slot);
                if set.is_empty() {
                    *self = Self::Empty;
                } else if set.len() == 1 {
                    let only = *set.iter().next().expect("single slot");
                    *self = Self::Single(only);
                }
                removed
            }
        }
    }
    fn extend_from_set(&mut self, slots: &BTreeSet<BodySlot>) {
        for &slot in slots {
            self.insert(slot);
        }
    }
}

#[derive(Clone)]
struct ProducerOutputs {
    slots: OutputSlots,
    grouped: bool,
}

#[derive(Clone, Default)]
pub(super) struct BodyLineageIndex {
    owners: std::sync::Arc<BTreeMap<FeatureId, ProducerOutputs>>,
}
impl BodyLineageIndex {
    #[cfg(test)]
    pub(super) fn insert_test_owners(&mut self, source: FeatureId, owners: &[FeatureId]) {
        std::sync::Arc::make_mut(&mut self.owners).insert(
            source,
            ProducerOutputs {
                slots: OutputSlots::from_set(owners.iter().copied().map(BodySlot::from).collect()),
                grouped: false,
            },
        );
    }
    pub(super) fn register(&mut self, feature: FeatureId) -> Result<(), String> {
        if self.owners.contains_key(&feature) {
            return Err(format!(
                "body feature {feature:?}: expected an unused producer"
            ));
        }
        std::sync::Arc::make_mut(&mut self.owners).insert(
            feature,
            ProducerOutputs {
                slots: OutputSlots::Single(BodySlot::from(feature)),
                grouped: false,
            },
        );
        Ok(())
    }
    pub(super) fn register_outputs(
        &mut self,
        feature: FeatureId,
        slots: BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        self.validate_new_outputs(feature, &slots)?;
        let grouped = slots.len() > 1;
        let outputs = ProducerOutputs {
            grouped,
            slots: OutputSlots::from_set(slots),
        };
        std::sync::Arc::make_mut(&mut self.owners).insert(feature, outputs);
        Ok(())
    }

    fn validate_new_outputs(
        &self,
        feature: FeatureId,
        slots: &BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        if self.owners.contains_key(&feature)
            || slots.is_empty()
            || slots.iter().any(|slot| slot.feature != feature)
        {
            return Err(format!(
                "body feature {feature:?}, slots {slots:?}: expected an unused producer and its own output slots"
            ));
        }
        Ok(())
    }
    pub(super) fn has_grouped_outputs(&self, source: FeatureId) -> bool {
        self.owners
            .get(&source)
            .is_some_and(|outputs| outputs.grouped)
    }
    pub(super) fn carry_forward_delta(&mut self, before: &Self, after: &Self) {
        for (producer, outputs) in after.owners.iter() {
            let changed = before
                .owners
                .get(producer)
                .is_none_or(|prev| prev.grouped != outputs.grouped || prev.slots != outputs.slots);
            if changed {
                std::sync::Arc::make_mut(&mut self.owners).insert(*producer, outputs.clone());
            }
        }
    }
    pub(super) fn candidates(&self, source: FeatureId) -> impl Iterator<Item = BodySlot> + '_ {
        let (single, multi) = match self.owners.get(&source).map(|o| &o.slots) {
            Some(OutputSlots::Single(slot)) => (Some(*slot), None),
            Some(OutputSlots::Multiple(set)) => (None, Some(set.iter().copied())),
            _ => (None, None),
        };
        single.into_iter().chain(multi.into_iter().flatten())
    }
    pub(super) fn replace(&mut self, current: BodySlot, next: FeatureId) -> Result<(), String> {
        if self.owners.contains_key(&next)
            || !self
                .owners
                .values()
                .any(|owners| owners.slots.contains(&current))
        {
            return Err(format!(
                "body replacement {current:?} -> {next:?}: expected a live source and unused target"
            ));
        }
        self.register(next)?;
        for owners in std::sync::Arc::make_mut(&mut self.owners).values_mut() {
            if owners.slots.remove(&current) {
                owners.slots.insert(BodySlot::from(next));
            }
        }
        Ok(())
    }
    pub(super) fn replace_with_outputs(
        &mut self,
        current: BodySlot,
        next: FeatureId,
        slots: BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        self.validate_replace_outputs(current, next, &slots)?;
        self.register_outputs(next, slots.clone())?;
        let grouped = slots.len() > 1;
        for (owner, outputs) in std::sync::Arc::make_mut(&mut self.owners) {
            if *owner != next && outputs.slots.remove(&current) {
                outputs.slots.extend_from_set(&slots);
                outputs.grouped |= grouped || outputs.slots.len() > 1;
            }
        }
        Ok(())
    }

    fn validate_replace_outputs(
        &self,
        current: BodySlot,
        next: FeatureId,
        slots: &BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        if self.validate_new_outputs(next, slots).is_err()
            || !self.owners.values().any(|o| o.slots.contains(&current))
        {
            return Err(format!(
                "body replacement {current:?} -> {next:?} ({slots:?}): expected a live source and unused multi-output target"
            ));
        }
        Ok(())
    }
    pub(super) fn retire(&mut self, current: BodySlot) {
        std::sync::Arc::make_mut(&mut self.owners).retain(|_, owners| {
            owners.slots.remove(&current);
            !owners.slots.is_empty()
        });
    }
    pub(super) fn replace_many(
        &mut self,
        replacements: &[(BodySlot, BodySlot)],
        next: FeatureId,
        new_slots: BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        self.validate_replacements(replacements, &new_slots)?;
        self.register_outputs(next, new_slots)?;
        let owners = std::sync::Arc::make_mut(&mut self.owners);
        for &(current, replacement) in replacements {
            for (owner, outputs) in owners.iter_mut() {
                if *owner != next && outputs.slots.remove(&current) {
                    outputs.slots.insert(replacement);
                }
            }
        }
        Ok(())
    }

    pub(super) fn replace_many_with_outputs(
        &mut self,
        replacements: &[(BodySlot, BTreeSet<BodySlot>)],
        next: FeatureId,
        new_slots: BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        self.validate_grouped_replacements(replacements, &new_slots)?;
        self.register_outputs(next, new_slots)?;
        let owners = std::sync::Arc::make_mut(&mut self.owners);
        for (current, target_slots) in replacements {
            for (owner, outputs) in owners.iter_mut() {
                if *owner != next && outputs.slots.remove(current) {
                    outputs.slots.extend_from_set(target_slots);
                    outputs.grouped |= target_slots.len() > 1 || outputs.slots.len() > 1;
                }
            }
        }
        Ok(())
    }

    fn validate_grouped_replacements(
        &self,
        replacements: &[(BodySlot, BTreeSet<BodySlot>)],
        new_slots: &BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for (current, target_slots) in replacements {
            let live = self.owners.values().any(|o| o.slots.contains(current));
            let valid_targets =
                !target_slots.is_empty() && target_slots.iter().all(|s| new_slots.contains(s));
            if !live || !seen.insert(*current) || !valid_targets {
                return Err(format!(
                    "body replacement {current:?} -> {target_slots:?}: expected distinct live source and registered output slots"
                ));
            }
        }
        Ok(())
    }

    fn validate_replacements(
        &self,
        replacements: &[(BodySlot, BodySlot)],
        new_slots: &BTreeSet<BodySlot>,
    ) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for &(current, replacement) in replacements {
            let live = self.owners.values().any(|o| o.slots.contains(&current));
            if !live || !seen.insert(current) || !new_slots.contains(&replacement) {
                return Err(format!(
                    "body replacement {current:?} -> {replacement:?}: expected distinct live source and registered output slot"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "body_lineage_tests.rs"]
mod tests;
