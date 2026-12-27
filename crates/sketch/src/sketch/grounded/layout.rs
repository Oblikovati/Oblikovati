// SPDX-License-Identifier: GPL-2.0-only
use super::SketchError;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) enum GroundedSlot {
    Constant(f64),
    Active(usize),
}
pub(super) struct GroundedLayout {
    slots: Vec<GroundedSlot>,
    active_count: usize,
}
impl GroundedLayout {
    /// Partition sketch variable columns into grounded constants and densely packed active slots.
    pub fn new(values: &[f64], columns: &BTreeSet<usize>) -> Self {
        let mut active_count = 0;
        let slots = values
            .iter()
            .enumerate()
            .map(|(column, value)| {
                if columns.contains(&column) {
                    return GroundedSlot::Constant(*value);
                }
                let slot = GroundedSlot::Active(active_count);
                active_count += 1;
                slot
            })
            .collect();
        Self {
            slots,
            active_count,
        }
    }
    /// Return the active solver index for each original variable column, or `None` when grounded.
    pub fn active_slots(&self) -> Vec<Option<usize>> {
        self.slots
            .iter()
            .map(|slot| match slot {
                GroundedSlot::Active(index) => Some(*index),
                GroundedSlot::Constant(_) => None,
            })
            .collect()
    }
    /// Filter `original` variable values down to only active (non-grounded) slots.
    pub fn active_values(&self, original: &[f64]) -> Vec<f64> {
        self.slots
            .iter()
            .zip(original)
            .filter_map(|(slot, value)| matches!(slot, GroundedSlot::Active(_)).then_some(*value))
            .collect()
    }
    /// Remap column-indexed constants into active slot indices, dropping already-grounded columns.
    pub fn active_constants(&self, constants: &[(usize, f64)]) -> Vec<(usize, f64)> {
        constants
            .iter()
            .filter_map(|&(column, value)| match self.slots[column] {
                GroundedSlot::Active(index) => Some((index, value)),
                GroundedSlot::Constant(_) => None,
            })
            .collect()
    }
    /// Look up the grounded slot assignment for each column in `columns`.
    pub fn local_slots(&self, columns: &[usize]) -> Vec<GroundedSlot> {
        columns.iter().map(|column| self.slots[*column]).collect()
    }
    /// Return the grounded slot assignment for a single variable `column`.
    pub fn slot(&self, column: usize) -> GroundedSlot {
        self.slots[column]
    }
    /// Restore a full variable vector by interleaving grounded constants with active `values`.
    pub fn restore(&self, values: &[f64]) -> Result<Vec<f64>, SketchError> {
        self.require_active_count(values.len(), "grounded candidate")?;
        Ok(self
            .slots
            .iter()
            .map(|slot| match slot {
                GroundedSlot::Constant(value) => *value,
                GroundedSlot::Active(index) => values[*index],
            })
            .collect())
    }
    /// Restore full freedom flags by marking grounded constants fixed and expanding active flags.
    pub fn restore_freedoms(&self, values: &[bool]) -> Result<Vec<bool>, SketchError> {
        self.require_active_count(values.len(), "grounded coordinate freedom")?;
        Ok(self
            .slots
            .iter()
            .map(|slot| match slot {
                GroundedSlot::Constant(_) => false,
                GroundedSlot::Active(index) => values[*index],
            })
            .collect())
    }
    fn require_active_count(&self, actual: usize, context: &str) -> Result<(), SketchError> {
        if actual != self.active_count {
            return Err(SketchError::Definition(format!(
                "{context} has {actual} variables: expected {} active values",
                self.active_count
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
