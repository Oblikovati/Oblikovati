// SPDX-License-Identifier: GPL-2.0-only
//! The place that one relationship asks for, without the other relationships (#4378).

use crate::{
    document::AssemblyDocument,
    slices::{AssemblyCommandSlice, AssemblySources, RelationshipChange, RelationshipRequest},
};
use oblikovati_foundation::DomainError;

impl AssemblyCommandSlice {
    /// Make the relationship of `change` the only active one, also when its inputs suppress it. A
    /// window shows this place when the assembly itself cannot take the relationship. The answer is
    /// false for a change without inputs, and then `doc` stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let change = RelationshipChange::Delete(RelationshipKey::Joint(4));
    /// let sources = AssemblySources::default();
    /// assert!(!AssemblyCommandSlice::connect_alone(&mut doc, &sources, &change).unwrap());
    /// ```
    pub fn connect_alone(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        change: &RelationshipChange,
    ) -> Result<bool, DomainError> {
        let active = |request: &RelationshipRequest| RelationshipRequest {
            suppressed: false,
            ..request.clone()
        };
        let alone = match change {
            RelationshipChange::Add(request) => RelationshipChange::Add(active(request)),
            RelationshipChange::Replace(key, request) => {
                RelationshipChange::Replace(*key, active(request))
            }
            _ => return Ok(false),
        };
        doc.mutate_wire_state(|state| {
            state
                .constraints
                .iter_mut()
                .for_each(|row| row.suppressed = true);
            state
                .joints
                .iter_mut()
                .for_each(|row| row.suppressed = true);
        });
        Self::change_relationship(doc, sources, &alone).map(|_| true)
    }
}
