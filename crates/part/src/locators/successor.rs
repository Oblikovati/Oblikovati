// SPDX-License-Identifier: GPL-2.0-only
//! The surface that a locator follows after a later feature gave it a new body (#4405).
use super::anchor::LocatorAnchor;
use crate::{
    eval::EvaluatedPart,
    feature::surfacing_feature::producer_of_key,
    kernel::body_queries::{decode_hex_key, hex_key},
};

impl EvaluatedPart {
    /// The anchor with the key that its surface has now.
    pub(super) fn current_anchor(&self, anchor: &LocatorAnchor) -> LocatorAnchor {
        match anchor {
            LocatorAnchor::Face(key) => LocatorAnchor::Face(self.current_face_key(key)),
            other => other.clone(),
        }
    }

    /// An align or an extension replaces the body of its surface, and the face gets a new key. The
    /// history of the bodies names the replacement. A body with more than one face is no answer,
    /// because the history does not name the face; the old key then stays and tells its absence.
    pub(super) fn current_face_key(&self, key: &str) -> String {
        self.successor_face(key).unwrap_or_else(|| key.to_owned())
    }

    fn successor_face(&self, key: &str) -> Option<String> {
        if self.face_of(&decode_hex_key(key).ok()?).is_ok() {
            return None;
        }
        let mut bodies = self.evaluation().successors(producer_of_key(key)?);
        let (body, None) = (bodies.next()?, bodies.next()) else {
            return None;
        };
        let keys = body.face_reference_keys(self.scope(), self.document_guid());
        match keys.ok()?.as_slice() {
            [only] => Some(hex_key(only)),
            _ => None,
        }
    }
}
