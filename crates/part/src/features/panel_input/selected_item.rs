// SPDX-License-Identifier: GPL-2.0-only
//! What one selection item means, when the field that holds it is not known.
use super::{PanelInput, pick::SketchPick};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::wire_helpers::dto::{decode_wire_ref, resolve_body_selector},
    sketch::SketchEntityId,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use std::collections::BTreeMap;

const FIELD: &str = "selection";

/// One selected item; the keys are the bytes of a reference key.
pub(crate) enum SelectedItem {
    Point([f64; 3]),
    Edge(Vec<u8>),
    Face(Vec<u8>),
    Body(Vec<u8>),
    Sketch(DocumentSketchId),
    Curve(DocumentSketchId, SketchEntityId),
    Profile(DocumentSketchId, usize),
}

fn try_topology_item(
    input: &PanelInput<'_>,
    item: &str,
) -> Result<Option<SelectedItem>, DomainError> {
    for (kind, make) in [
        ("face", SelectedItem::Face as fn(Vec<u8>) -> SelectedItem),
        ("edge", SelectedItem::Edge),
    ] {
        if item.starts_with(&format!("{kind}:")) || item.contains(&format!("/{kind}/")) {
            let key = input.entity_key(FIELD, item, kind)?;
            return decode_wire_ref(&key, FIELD).map(make).map(Some);
        }
    }
    Ok(None)
}

/// Read a selection item. Work planes, axes, and points are not here, because their reference
/// is already their name.
pub(crate) fn selected_item(
    doc: &PartDocument,
    part: &EvaluatedPart,
    item: &str,
) -> Result<SelectedItem, DomainError> {
    let values = BTreeMap::new();
    let input = PanelInput::for_items(doc, part, &values);
    if item.starts_with("sketch:") {
        return sketch_item(&input, item);
    }
    if item.contains(',') {
        return input.point(FIELD, item).map(SelectedItem::Point);
    }
    if let Some(topo) = try_topology_item(&input, item)? {
        return Ok(topo);
    }
    resolve_body_selector(part, item, FIELD).map(SelectedItem::Body)
}

fn sketch_item(input: &PanelInput<'_>, item: &str) -> Result<SelectedItem, DomainError> {
    let SketchPick { sketch, item } = input.sketch_pick(FIELD, item)?;
    let sketch = sketch.id;
    match item {
        Some((kind, number)) if kind == "entity" => {
            Ok(SelectedItem::Curve(sketch, SketchEntityId(number)))
        }
        None => Ok(SelectedItem::Sketch(sketch)),
        Some((_, number)) => {
            let number = usize::try_from(number).map_err(|_| input.refuse(FIELD, "a profile"))?;
            Ok(SelectedItem::Profile(sketch, number))
        }
    }
}
