// SPDX-License-Identifier: GPL-2.0-only
//! Faces and edges as the body uses them: their order and their orientation.
//!
//! A facet set lists its faces in the topology order of the body, so a key list for the same
//! body has the same order (#4418). A named face can have a different orientation than its use
//! in the shell, and only the use gives the outward side (#4419).
use super::hex_key;
use crate::kernel::NamedSolid;
use crate::{history::DocumentEditHistory, identity::DocumentGuid};
use martensite_tkbrep::{topexp, topexp::Explorer, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;

impl NamedSolid {
    /// List the face keys in the topology order of the body, one for each face.
    /// Example: `body.face_keys_in_body_order(&history, document)?[0]` names facet group 0.
    pub fn face_keys_in_body_order(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let slots = self.key_slots(history, document, ShapeEnum::Face, keys)?;
        let mut ordered = Vec::with_capacity(slots.len());
        for (index, slot) in slots.into_iter().enumerate() {
            ordered.push(slot.ok_or_else(|| {
                format!("body face {index}: expected a reference key, found none")
            })?);
        }
        Ok(ordered)
    }

    /// List the edge keys in the topology order of the body. A degenerated edge has no key.
    /// Example: `body.edge_keys_in_body_order(&history, document)?.len()`.
    pub fn edge_keys_in_body_order(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let keys = self.edge_reference_keys(history, document)?;
        let slots = self.key_slots(history, document, ShapeEnum::Edge, keys)?;
        Ok(slots.into_iter().flatten().collect())
    }

    /// Put each key at the position of its entity in the body.
    fn key_slots(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        kind: ShapeEnum,
        keys: Vec<Vec<u8>>,
    ) -> Result<Vec<Option<Vec<u8>>>, String> {
        let mut entities = IndexedMapOfShape::default();
        let body = self.native_shape(history, document)?;
        topexp::map_shapes_of_type(body, kind, &mut entities).map_err(|c| c.to_string())?;
        let mut slots = vec![None; entities.extent()];
        for key in keys {
            let pos = self.entity_slot_index(history, document, kind, &key, &entities)?;
            slots[pos].get_or_insert(key);
        }
        Ok(slots)
    }

    fn entity_slot_index(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        kind: ShapeEnum,
        key: &[u8],
        entities: &IndexedMapOfShape,
    ) -> Result<usize, String> {
        let entity = match kind {
            ShapeEnum::Face => self.native_face(history, document, key)?,
            _ => self.native_edge(history, document, key)?,
        };
        entities.find_index(entity).checked_sub(1).ok_or_else(|| {
            format!(
                "{kind:?} key {}: expected an entity of the body",
                hex_key(key)
            )
        })
    }

    /// Give the named face with the orientation of its use in the body.
    pub(super) fn face_as_used(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Shape, String> {
        let named = self.native_face(history, document, key)?;
        let body = self.native_shape(history, document)?;
        Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape)
            .map_err(|cause| cause.to_string())?
            .into_iter()
            .find(|face| face.is_same(named))
            .ok_or_else(|| format!("face key {}: expected a face of the body", hex_key(key)))
    }
}
