// SPDX-License-Identifier: GPL-2.0-only
//! The components of each element of a pattern. A pattern can repeat more than one component, and
//! each one keeps its place beside the others in all elements (#4378).

use super::{wire::wire_err, wire_occurrences::mul_mat4, wire_patterns::element_list};
use crate::{
    document::AssemblyDocument, document_ops::StoredWirePattern, inverse_placement,
    positioning::Pose,
};
use oblikovati_foundation::DomainError;
use std::{collections::BTreeSet, iter::once};

impl StoredWirePattern {
    /// One list for each repeated component: the component itself, and then its copies.
    fn rows(&self) -> impl Iterator<Item = &Vec<u64>> {
        once(&self.element_occurrences).chain(&self.others)
    }

    /// The components of one element, in the order in which the user selected them.
    pub(super) fn components(&self, element: usize) -> Vec<u64> {
        let own = self.rows().filter_map(|row| row.get(element));
        own.copied().collect()
    }

    /// The copies that the pattern made. The repeated components were there before it.
    pub(super) fn copies(&self) -> Vec<u64> {
        self.rows().flat_map(|row| &row[1..]).copied().collect()
    }

    /// Forget the components that the user deleted. A list without its first component has nothing
    /// to repeat, thus its copies become usual components.
    pub(super) fn drop_deleted(&mut self, doc: &AssemblyDocument) {
        let is_present = |own: &u64| doc.find_occurrence(*own).is_ok();
        self.others
            .retain(|row| row.first().is_some_and(is_present));
        for row in once(&mut self.element_occurrences).chain(&mut self.others) {
            row.retain(is_present);
        }
    }
}

/// The components that a new pattern repeats: at least one, and each one time.
pub(super) fn require_seeds(seeds: &[u64]) -> Result<u64, DomainError> {
    let different: BTreeSet<_> = seeds.iter().collect();
    match seeds.first() {
        Some(first) if different.len() == seeds.len() => Ok(*first),
        _ => {
            let expected = format!("one or more different components, got {seeds:?}");
            Err(wire_err("pattern components", expected))
        }
    }
}

/// Give each element after the first one its components. `places` are those of the first component.
pub(super) fn fit_elements(
    doc: &mut AssemblyDocument,
    stored: &mut StoredWirePattern,
    places: &[Pose],
) -> Result<(), DomainError> {
    let first = stored.element_occurrences[0];
    let mut all = vec![places.to_vec()];
    for row in &stored.others {
        all.push(places_beside(doc, first, row[0], places)?);
    }
    let rows = once(&mut stored.element_occurrences).chain(&mut stored.others);
    for (row, places) in rows.zip(all) {
        fit_row(doc, row, &mut stored.independent, &places)?;
    }
    let own = stored.element_occurrences.iter();
    let suppressed = own.map(|own| Ok(doc.find_occurrence(*own)?.suppressed));
    let suppressed = suppressed.collect::<Result<Vec<bool>, DomainError>>()?;
    stored.info.elements = Some(element_list(&suppressed));
    Ok(())
}

/// The places of the copies of `other`, which keeps its place beside the component `first`.
pub(super) fn places_beside(
    doc: &AssemblyDocument,
    first: u64,
    other: u64,
    places: &[Pose],
) -> Result<Vec<Pose>, DomainError> {
    if first == other {
        return Ok(places.to_vec());
    }
    let back = inverse_placement(&pose_of(doc, first)?);
    let beside = mul_mat4(&back, &pose_of(doc, other)?);
    let places = places.iter().map(|place| mul_mat4(place, &beside));
    Ok(places.collect())
}

fn fit_row(
    doc: &mut AssemblyDocument,
    row: &mut Vec<u64>,
    independent: &mut BTreeSet<u64>,
    places: &[Pose],
) -> Result<(), DomainError> {
    let keeps = row.len().min(places.len() + 1);
    for extra in row.split_off(keeps) {
        if !independent.remove(&extra) {
            doc.remove_occurrence(extra)?;
        }
    }
    for (index, place) in places.iter().enumerate() {
        match row.get(index + 1) {
            Some(own) if independent.contains(own) => {}
            Some(own) => doc.set_occurrence_transform(*own, place.to_vec())?,
            None => row.push(doc.clone_occurrence_with_transform(row[0], place.to_vec())?),
        }
    }
    Ok(())
}

pub(super) fn pose_of(doc: &AssemblyDocument, occurrence: u64) -> Result<Pose, DomainError> {
    let placement = doc.find_occurrence(occurrence)?.placement();
    let placement = placement.map_err(|cause| wire_err("pattern", cause))?;
    Ok(placement.cells)
}
