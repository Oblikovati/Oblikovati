// SPDX-License-Identifier: GPL-2.0-only
//! The bodies on a reference layer stay in the picture, but a click does not select them (#4430).

use oblikovati_part::PartDocument;
use std::borrow::Cow;

/// The part as a click sees it: a body on a reference layer is not there, thus the click gets the
/// item behind it. A part without such a body is not copied, because each pointer move can pick.
pub(crate) fn pickable_part(part: &PartDocument) -> Cow<'_, PartDocument> {
    let keys = reference_body_keys(part);
    if keys.is_empty() {
        return Cow::Borrowed(part);
    }
    let mut pickable = part.clone();
    for key in keys {
        pickable.set_body_visible(key, false);
    }
    Cow::Owned(pickable)
}

/// The keys of the bodies on the reference layers, in lower case.
pub(crate) fn reference_body_keys(part: &PartDocument) -> Vec<String> {
    let layers = part.collections().iter();
    let locked = layers.filter(|layer| layer.reference_lock);
    let keys = locked.flat_map(|layer| layer.body_keys.iter().flatten());
    keys.map(|key| key.to_ascii_lowercase()).collect()
}
