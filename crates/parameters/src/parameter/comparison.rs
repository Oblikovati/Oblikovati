// SPDX-License-Identifier: GPL-2.0-only

use super::*;

impl<Id: Copy + Ord + Debug> ParameterCollection<Id> {
    /// Identify parameters added after an otherwise unchanged collection.
    /// Example: `before.appended_unchanged_parameters(&after)` for a feature-tail edit.
    pub fn appended_unchanged_parameters(&self, other: &Self) -> Option<BTreeSet<Id>> {
        if !other.order.starts_with(&self.order)
            || self.units != other.units
            || self.settings != other.settings
            || self.groups != other.groups
            || self.derived_tables != other.derived_tables
            || !self.records.iter().all(|(id, record)| {
                other
                    .records
                    .get(id)
                    .is_some_and(|other| same_evaluated_record(record, other))
            })
        {
            return None;
        }
        Some(other.order[self.order.len()..].iter().copied().collect())
    }
    /// Identify changed parameter records when the collection structure is unchanged.
    /// Example: `before.changed_evaluated_parameters(&after)` for replay planning.
    pub fn changed_evaluated_parameters(&self, other: &Self) -> Option<BTreeSet<Id>> {
        if self.order != other.order
            || self.units != other.units
            || self.settings != other.settings
            || self.groups != other.groups
            || self.derived_tables != other.derived_tables
        {
            return None;
        }
        let mut changed = BTreeSet::new();
        for (id, record) in &self.records {
            let right = other.records.get(id)?;
            if !same_evaluated_record(record, right) {
                changed.insert(*id);
            }
        }
        (self.records.len() == other.records.len()).then_some(changed)
    }
    /// Compare owned recipe values, excluding evaluation health and change queues.
    /// Example: `before.same_recipe(&after)` before recording an undo step.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.order == other.order
            && self.units == other.units
            && self.settings == other.settings
            && self.groups == other.groups
            && same_tables(&self.derived_tables, &other.derived_tables)
            && self.records.iter().all(|(id, record)| {
                other.records.get(id).is_some_and(|right| {
                    record.formula.is_some() == right.formula.is_some()
                        && comparison_state(&record.state) == comparison_state(&right.state)
                })
            })
    }

    /// Compare recipe values and evaluation health, excluding transient change queues.
    /// Example: `before.same_evaluated_state(&after)` before publishing refreshed values.
    pub fn same_evaluated_state(&self, other: &Self) -> bool {
        self.same_recipe(other)
            && self.records.iter().all(|(id, record)| {
                other
                    .records
                    .get(id)
                    .is_some_and(|right| record.state.health == right.state.health)
            })
            && self
                .derived_tables
                .iter()
                .zip(&other.derived_tables)
                .all(|(left, right)| left.health == right.health)
    }
}

fn same_evaluated_record<Id: Copy + Ord + Debug>(
    left: &ParameterRecord<Id>,
    right: &ParameterRecord<Id>,
) -> bool {
    if comparison_state(&left.state) != comparison_state(&right.state)
        || left.state.health != right.state.health
    {
        return false;
    }
    match (&left.formula, &right.formula) {
        (None, None) => true,
        (Some(left), Some(right)) => left.binding.same_id_bindings(&right.binding),
        _ => false,
    }
}

fn comparison_state<Id: Clone>(source: &ParameterState<Id>) -> (ParameterState<Id>, [u64; 3]) {
    let mut state = source.clone();
    let mut bits = [
        state.tolerance.upper.to_bits(),
        state.tolerance.lower.to_bits(),
        0,
    ];
    state.tolerance.upper = 0.0;
    state.tolerance.lower = 0.0;
    if let Some(ParameterValue::Numeric(quantity)) = &mut state.last_good_value {
        bits[2] = quantity.value.to_bits();
        quantity.value = 0.0;
    }
    // Health is rebuilt by evaluation; signed zero is stored recipe information (#3614).
    state.health = ParameterHealth::Healthy;
    (state, bits)
}

fn same_tables<Id: Clone + PartialEq>(
    left: &[DerivedTable<Id>],
    right: &[DerivedTable<Id>],
) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            let mut left = left.clone();
            let mut right = right.clone();
            left.health = DerivedTableHealth::Unresolved;
            right.health = DerivedTableHealth::Unresolved;
            left == right
        })
}

#[cfg(test)]
#[path = "comparison_tests.rs"]
mod tests;
