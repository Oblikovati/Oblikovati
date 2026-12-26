// SPDX-License-Identifier: GPL-2.0-only
//! The edges and the faces that a feature found in its components. A reference that no component
//! has, and a component without one, are faults: the feature would do less than the user asked.

use crate::eval::EvaluatedOccurrence;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct FoundReferences {
    /// The positions of the found references, by the component of the assembly.
    by_component: BTreeMap<u64, (String, BTreeSet<usize>)>,
}

impl FoundReferences {
    pub(super) fn add(&mut self, occurrence: &EvaluatedOccurrence, found: BTreeSet<usize>) {
        let Some(component) = occurrence.occurrence_path.first() else {
            return;
        };
        let name = occurrence.name_path.first().cloned().unwrap_or_default();
        let entry = self.by_component.entry(*component);
        entry.or_insert((name, BTreeSet::new())).1.extend(found);
    }

    pub(super) fn require_all(&self, references: &[String]) -> Result<(), String> {
        if references.is_empty() {
            return Ok(());
        }
        let is_found = |index: &usize| self.by_component.values().any(|it| it.1.contains(index));
        if let Some(lost) = (0..references.len()).find(|index| !is_found(index)) {
            let lost = &references[lost];
            return Err(format!(
                "reference {lost:?}: expected an edge or a face that a component of the feature has"
            ));
        }
        let mut components = self.by_component.values();
        match components.find(|(_, found)| found.is_empty()) {
            Some((name, _)) => Err(format!(
                "component {name:?}: expected one of the edges or faces of the feature, got none"
            )),
            None => Ok(()),
        }
    }
}
