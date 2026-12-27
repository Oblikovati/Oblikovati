// SPDX-License-Identifier: GPL-2.0-only
//! Copy Components and Mirror Components: copies that use a new component file, or the same one
//! again (#4433).

use super::wire_copy::{copy_components, place_opposite_hand};
use crate::{
    document::AssemblyDocument,
    document_ops::{doc_err, free_instance_name, instance_stem},
    slices::AssemblyCommandSlice,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

/// The cells of X, Y, and Z in a row-major placement.
const POSITION: [usize; 3] = [3, 7, 11];

impl AssemblyCommandSlice {
    /// Copy components and move all copies by `shift`. Each copy has its source, the reference of
    /// its new component file or `None` for the same component, and its name without a number.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut doc = AssemblyDocument::new(id, "A");
    /// let bolt = doc.place_occurrence("Bolt:1", "bolt.opd", identity_transform()).unwrap();
    /// let copies = [(bolt, Some("nut.opd".to_owned()), "Nut".to_owned())];
    /// AssemblyCommandSlice::place_copies(&mut doc, &copies, [2.0, 0.0, 0.0], false).unwrap();
    /// assert_eq!(doc.occurrences()[1].name, "Nut:1");
    /// ```
    pub fn place_copies(
        doc: &mut AssemblyDocument,
        copies: &[(u64, Option<String>, String)],
        shift: [f64; 3],
        with_relationships: bool,
    ) -> Result<Vec<u64>, DomainError> {
        let placed = copy_components(doc, &sources(copies), with_relationships)?;
        for (id, (_, file, name)) in placed.iter().zip(copies) {
            doc.edit_occurrence_by_id(*id, |row| {
                for (cell, by) in POSITION.into_iter().zip(shift) {
                    row.transform[cell] += by;
                }
                if let Some(file) = file {
                    row.component.clone_from(file);
                }
            })?;
            rename(doc, *id, name)?;
        }
        Ok(placed)
    }

    /// Place the mirror images of components in the plane with this origin and normal. A new
    /// file has the opposite hand; the same component again is only turned.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut doc = AssemblyDocument::new(id, "A");
    /// let mut at = identity_transform();
    /// at[3] = 5.0;
    /// let bolt = doc.place_occurrence("Bolt:1", "bolt.opd", at).unwrap();
    /// let same = [(bolt, None, "Bolt".to_owned())];
    /// let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    /// AssemblyCommandSlice::place_mirror_images(&mut doc, &same, plane, false).unwrap();
    /// assert_eq!(doc.occurrences()[1].name, "Bolt:2");
    /// assert_eq!(doc.occurrences()[1].transform[3], -5.0);
    /// ```
    pub fn place_mirror_images(
        doc: &mut AssemblyDocument,
        copies: &[(u64, Option<String>, String)],
        plane: [[f64; 3]; 2],
        with_relationships: bool,
    ) -> Result<Vec<u64>, DomainError> {
        if with_relationships {
            refuse_related(doc, &sources(copies))?;
        }
        let mut placed = Vec::with_capacity(copies.len());
        for (source, file, name) in copies {
            let same = &doc.find_occurrence(*source)?.component;
            let component = file.as_ref().unwrap_or(same).clone();
            let id = place_opposite_hand(doc, *source, &component, plane)?;
            rename(doc, id, name)?;
            placed.push(id);
        }
        Ok(placed)
    }

    /// The names of the relationships that connect two of these components.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let doc = AssemblyDocument::new(id, "A");
    /// assert!(AssemblyCommandSlice::relationships_inside(&doc, &[1, 2]).is_empty());
    /// ```
    pub fn relationships_inside(doc: &AssemblyDocument, components: &[u64]) -> Vec<String> {
        let state = doc.wire_state();
        let constraints = state.constraints.iter();
        let constraints = constraints.map(|row| (&row.name, &row.a, &row.b));
        let joints = state.joints.iter().map(|row| (&row.name, &row.a, &row.b));
        let own = constraints.chain(joints).filter(|(_, a, b)| {
            components.contains(&a.occurrence) && components.contains(&b.occurrence)
        });
        own.map(|(name, _, _)| name.clone()).collect()
    }

    /// Remove the components that are not in `kept`, and their relationships.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut doc = AssemblyDocument::new(id, "A");
    /// let _ = doc.place_occurrence("Bolt:1", "bolt.opd", identity_transform()).unwrap();
    /// AssemblyCommandSlice::keep_only(&mut doc, &[]).unwrap();
    /// assert!(doc.occurrences().is_empty());
    /// ```
    pub fn keep_only(doc: &mut AssemblyDocument, kept: &[u64]) -> Result<(), DomainError> {
        let rows = doc.occurrences().iter().map(|row| row.session_id);
        let removed: BTreeSet<u64> = rows.filter(|id| !kept.contains(id)).collect();
        for id in &removed {
            let _ = doc.remove_occurrence(*id)?;
        }
        doc.mutate_wire_state(|state| {
            let stays = |a: u64, b: u64| !removed.contains(&a) && !removed.contains(&b);
            let constraints = &mut state.constraints;
            constraints.retain(|row| stays(row.a.occurrence, row.b.occurrence));
            let joints = &mut state.joints;
            joints.retain(|row| stays(row.a.occurrence, row.b.occurrence));
        });
        Ok(())
    }
}

fn sources(copies: &[(u64, Option<String>, String)]) -> Vec<u64> {
    copies.iter().map(|(source, _, _)| *source).collect()
}

fn rename(doc: &mut AssemblyDocument, id: u64, stem: &str) -> Result<(), DomainError> {
    if instance_stem(&doc.find_occurrence(id)?.name) == stem {
        return Ok(());
    }
    let name = free_instance_name(doc.occurrences(), stem, 1);
    doc.edit_occurrence_by_id(id, |row| row.name = name)
}

/// The faces of an opposite-hand part have other names, thus a relationship cannot follow them.
fn refuse_related(doc: &AssemblyDocument, sources: &[u64]) -> Result<(), DomainError> {
    let names = AssemblyCommandSlice::relationships_inside(doc, sources);
    if names.is_empty() {
        return Ok(());
    }
    let expected = "expected no relationship between the mirrored components; clear Mirror \
                    Relationships";
    Err(doc_err(
        "mirror relationships",
        format!("{names:?}: {expected}"),
    ))
}
