// SPDX-License-Identifier: GPL-2.0-only
//! The attributes in which the first files had values that are fields of the part now (#4405).
//!
//! An attribute with a damaged text stays in the document, thus a save does not lose it. It goes
//! away when the user changes the value.
use super::PartDocument;
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{
    AttributeTarget, Document, DocumentAttributes, ReferenceEnvelope, ReferenceScheme,
};

/// The kind of a reference that means the document itself.
const DOCUMENT_KIND: u32 = 20;

/// An attribute of the document, and the name of its value for the user.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OldAttribute {
    pub(crate) set: &'static str,
    pub(crate) name: &'static str,
    pub(crate) value: &'static str,
}

pub(crate) const OLD_LAYER_FOLDERS: OldAttribute = OldAttribute {
    set: "oblikovati.layers",
    name: "folders",
    value: "layer folders",
};
pub(crate) const OLD_SELECTION_SETS: OldAttribute = OldAttribute {
    set: "oblikovati.selection",
    name: "sets",
    value: "selection sets",
};
pub(crate) const OLD_CONSTRUCTION_PLANE: OldAttribute = OldAttribute {
    set: "oblikovati.view",
    name: "constructionPlane",
    value: "settings of the construction plane",
};

impl OldAttribute {
    pub(crate) fn read(self, attributes: &DocumentAttributes) -> Option<VariantValue> {
        let found = attributes.get(&document_target()?, self.set, self.name);
        found.map(|it| it.value.clone())
    }

    /// Take the attribute away, and also its set when it has no other attribute.
    pub(crate) fn remove(self, attributes: &mut DocumentAttributes) {
        let Some(document) = document_target() else {
            return;
        };
        attributes.remove(&document, self.set, self.name);
        let rest = attributes.set(&document, self.set);
        if rest.is_some_and(|rest| rest.attributes().is_empty()) {
            attributes.remove_set(&document, self.set);
        }
    }
}

/// The reference to the document itself is a constant, and a test reads it.
pub(crate) fn document_target() -> Option<AttributeTarget> {
    let envelope = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 0,
        kind: DOCUMENT_KIND,
        payload: &[],
    };
    AttributeTarget::from_encoded(&envelope.encode_current().ok()?).ok()
}

impl PartDocument {
    /// The user changed the value, thus the damaged text of the old file is not necessary.
    pub(super) fn forget_old_text(&mut self, attribute: OldAttribute) {
        if attribute.read(&self.base().metadata().attributes).is_some() {
            attribute.remove(&mut self.base_mut().metadata_mut().attributes);
        }
    }
}
