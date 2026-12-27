// SPDX-License-Identifier: GPL-2.0-only
//! A sketch text as the profile of a feature: its letters are closed areas (#4426).
use crate::{document::PartDocument, sketch::SketchEntityId};
use oblikovati_sketch::DocumentSketchId;

/// Tell if `item`, for example `sketch:2/entity/14`, is a text.
pub(super) fn is_text_item(part: &PartDocument, item: &str) -> bool {
    let ids = item
        .strip_prefix("sketch:")
        .and_then(|item| item.split_once("/entity/"));
    let ids = ids.and_then(|(sketch, text)| Some((sketch.parse().ok()?, text.parse().ok()?)));
    let Some((sketch, text)) = ids else {
        return false;
    };
    let sketch = part.sketches().get(DocumentSketchId(sketch));
    sketch.is_ok_and(|sketch| sketch.geometry().text(SketchEntityId(text)).is_ok())
}

/// The text of a sketch that has only one.
pub(super) fn only_text(part: &PartDocument, sketch: DocumentSketchId) -> Option<String> {
    match part.sketches().get(sketch).ok()?.geometry().texts() {
        [text] => Some(text_item(sketch, text.id)),
        _ => None,
    }
}

pub(super) fn text_item(sketch: DocumentSketchId, text: SketchEntityId) -> String {
    format!("sketch:{}/entity/{}", sketch.0, text.0)
}
