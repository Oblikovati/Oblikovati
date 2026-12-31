// SPDX-License-Identifier: GPL-2.0-only
//! The sorted, checked names of one evaluation. A mesh has millions of them, thus each name has one
//! buffer, and no step makes a copy of it (#4405).
use crate::{
    DocumentGuid, ReferenceEnvelope, ReferenceScheme, SemanticReferenceName,
    identity::{SemanticFamilies, check_topology_name},
};
use std::sync::Arc;

/// Different canonical names in byte order.
#[derive(Debug)]
pub(crate) struct ExactNameTable {
    names: Arc<Vec<Vec<u8>>>,
    /// The depth of the parent chain of each name. It is absent when the name can not be a parent:
    /// another scheme, or not a topology kind.
    depths: Vec<Option<usize>>,
}

impl ExactNameTable {
    /// Check and sort `names`; the second value has the place in the table of each given name.
    pub(crate) fn build(
        document: DocumentGuid,
        mut names: Vec<Vec<u8>>,
    ) -> Result<(Self, Vec<usize>), String> {
        names.iter_mut().try_for_each(make_canonical)?;
        let mut order: Vec<usize> = (0..names.len()).collect();
        // The sort uses the parts that are in order already, and a mesh gives them so.
        order.sort_by(|a, b| names[*a].cmp(&names[*b]));
        let places = places_in(&order);
        let take = |given: &usize| std::mem::take(&mut names[*given]);
        let sorted: Vec<_> = order.iter().map(take).collect();
        require_different(&sorted)?;
        let mut table = Self {
            depths: vec![None; sorted.len()],
            names: Arc::new(sorted),
        };
        table.check_names(document, &places)?;
        Ok((table, places))
    }

    /// Check each name in the given sequence, in which a parent is usually before its children. A
    /// name that passed this check is not checked again as a parent (#4410).
    fn check_names(&mut self, document: DocumentGuid, places: &[usize]) -> Result<(), String> {
        let names = Arc::clone(&self.names);
        let mut families = SemanticFamilies::default();
        for place in places {
            let name = names[*place].as_slice();
            // Each family here is in `document`, because its first name passed the check.
            if let Some(family) = families.find(name) {
                self.depths[*place] = matches!(family.kind, 1..=4).then_some(0);
                continue;
            }
            self.depths[*place] = self.depth_with(document, name, &families)?;
            if decode_envelope(name)?.scheme == ReferenceScheme::Semantic {
                families.admit(name)?;
            }
        }
        Ok(())
    }

    /// Check one name that is not in the table; its parents can be there.
    pub(crate) fn checked_depth(
        &self,
        document: DocumentGuid,
        name: &[u8],
    ) -> Result<Option<usize>, String> {
        self.depth_with(document, name, &SemanticFamilies::default())
    }

    fn depth_with(
        &self,
        document: DocumentGuid,
        name: &[u8],
        families: &SemanticFamilies<'_>,
    ) -> Result<Option<usize>, String> {
        let envelope = decode_envelope(name)?;
        validate_reference_kind(envelope.kind)?;
        let (actual, depth) = match envelope.scheme {
            ReferenceScheme::Semantic => (SemanticReferenceName::decode_document(name)?, 0),
            ReferenceScheme::Derived => self.derived_document(document, name, families)?,
            ReferenceScheme::Legacy | ReferenceScheme::Current => return Ok(None),
        };
        if actual != document {
            return Err(format!("reference document {actual}: expected {document}"));
        }
        Ok(matches!(envelope.kind, 1..=4).then_some(depth))
    }

    fn derived_document(
        &self,
        document: DocumentGuid,
        name: &[u8],
        families: &SemanticFamilies<'_>,
    ) -> Result<(DocumentGuid, usize), String> {
        let known = |name: &[u8]| {
            if let Some(owner) = families.topology_document(name) {
                return Some((owner, 0));
            }
            let depth = self.depths[self.place(name)?];
            depth.map(|depth| (document, depth))
        };
        check_topology_name(name, &known)
    }

    /// The place of an exact name.
    pub(crate) fn place(&self, name: &[u8]) -> Option<usize> {
        let found = self
            .names
            .binary_search_by(|stored| stored.as_slice().cmp(name));
        found.ok()
    }

    /// If a search for the name at `place` ends at this place and at no other one. The neighbors
    /// decide it, because the search compares names in this same order.
    pub(crate) fn resolves_to_itself(&self, place: usize) -> bool {
        let names = &self.names;
        let is_after = place == 0 || names[place - 1] < names[place];
        let next = names.get(place + 1);
        is_after && next.is_none_or(|next| names[place] < *next)
    }

    pub(crate) fn names(&self) -> &Arc<Vec<Vec<u8>>> {
        &self.names
    }
}

/// The place of each number in `order`, which has each number below its length one time.
fn places_in(order: &[usize]) -> Vec<usize> {
    let mut places = vec![0; order.len()];
    for (place, given) in order.iter().enumerate() {
        places[*given] = place;
    }
    places
}

/// Only a legacy name has another canonical form.
fn make_canonical(name: &mut Vec<u8>) -> Result<(), String> {
    let envelope = decode_envelope(name)?;
    if envelope.scheme == ReferenceScheme::Legacy {
        *name = envelope
            .encode_current()
            .map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn require_different(sorted: &[Vec<u8>]) -> Result<(), String> {
    match sorted.windows(2).find(|pair| pair[0] == pair[1]) {
        Some(pair) => Err(duplicate_reference(&decode_envelope(&pair[0])?)),
        None => Ok(()),
    }
}

pub(crate) fn decode_envelope(encoded: &[u8]) -> Result<ReferenceEnvelope<'_>, String> {
    ReferenceEnvelope::decode(encoded).map_err(|cause| cause.to_string())
}

fn validate_reference_kind(kind: u32) -> Result<(), String> {
    if !matches!(kind, 1..=4 | 10 | 11 | 20 | 21) {
        return Err(format!(
            "reference kind {kind}: expected face/edge/vertex/body (1..4), feature (10), parameter (11), document (20), or external (21)"
        ));
    }
    Ok(())
}

fn duplicate_reference(envelope: &ReferenceEnvelope<'_>) -> String {
    format!(
        "reference context {}, kind {}, payload {:?}: expected one entity per exact name",
        envelope.context, envelope.kind, envelope.payload
    )
}

#[cfg(test)]
#[path = "exact_names_tests.rs"]
mod tests;
