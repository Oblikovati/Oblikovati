// SPDX-License-Identifier: GPL-2.0-only
//! The place of a face or an edge in its body, for the name of a pick (#4405).
use super::evaluated::EvaluatedPart;
use crate::kernel::{
    NamedSolid,
    body_queries::{decode_hex_key, hex_key},
};
use oblikovati_command_core::GeometryKind;
use std::{cell::RefCell, collections::BTreeMap};

/// A body by its index in `body.list`, the index of the entity in the key list of this body, and the
/// length of that list.
pub type EntityPlace = (usize, usize, usize);

type Keys = Vec<Vec<u8>>;
/// The keys of the faces, or of the edges for `true`, of the body with an index.
type Lists = BTreeMap<(usize, bool), Keys>;

impl EvaluatedPart {
    /// A search for faces and edges by their key. It gives the same place as the key lists of
    /// `body.list`, and `None` for a key that no list has. Those lists have some million texts for a
    /// dense mesh, thus the search lists only the entities of one kind, and only of a body that has
    /// the key. A second pick in this body uses the list again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::GeometryKind;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let place_of = evaluated.entity_places();
    /// assert_eq!(place_of(GeometryKind::Face, "00"), None);
    /// ```
    pub fn entity_places(&self) -> impl Fn(GeometryKind, &str) -> Option<EntityPlace> + '_ {
        let listed = RefCell::new(BTreeMap::new());
        move |kind, text| {
            let key = decode_hex_key(text).ok();
            let key = key.filter(|key| hex_key(key) == text)?;
            let is_edge = match kind {
                GeometryKind::Edge => true,
                GeometryKind::Face => false,
                GeometryKind::Vertex | GeometryKind::Body => return None,
            };
            self.place_in_lists(&mut listed.borrow_mut(), &key, is_edge)
        }
    }

    fn place_in_lists(&self, listed: &mut Lists, key: &[u8], is_edge: bool) -> Option<EntityPlace> {
        let bodies = self.evaluation().ordered_bodies().enumerate();
        let mut owners = bodies.filter(|(_, body)| self.owns(body, key, is_edge));
        owners.find_map(|(index, body)| {
            let keys = listed.entry((index, is_edge));
            let keys = keys.or_insert_with(|| self.keys_of(body, is_edge));
            let at = keys.iter().position(|it| it == key)?;
            Some((index, at, keys.len()))
        })
    }

    fn owns(&self, body: &NamedSolid, key: &[u8], is_edge: bool) -> bool {
        let (scope, guid) = (self.scope(), self.document_guid());
        match is_edge {
            true => body.native_edge(scope, guid, key).is_ok(),
            false => body.native_face(scope, guid, key).is_ok(),
        }
    }

    fn keys_of(&self, body: &NamedSolid, is_edge: bool) -> Keys {
        let (scope, guid) = (self.scope(), self.document_guid());
        let keys = match is_edge {
            true => body.edge_keys_in_body_order(scope, guid),
            false => body.face_keys_in_body_order(scope, guid),
        };
        // A body without a list has no numbers, and the field then shows the kind of the pick.
        keys.unwrap_or_default()
    }
}
