// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds and input conversions for Part Modify Bend Part (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::BendPartInputs;
use oblikovati_gui::{GuiBendPartEditSeed, GuiBendPartRequest};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(snapshot: &DocumentSnapshot) -> BTreeMap<FeatureId, GuiBendPartEditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::BendPart(definition) = feature.definition() else {
                return None;
            };
            Some((
                feature.id(),
                GuiBendPartEditSeed {
                    body: definition.body().to_vec(),
                    sketch: definition.sketch(),
                    line_entity: definition.line_entity(),
                    method: definition.method().to_gui(),
                    radius_cm: definition.radius_cm(),
                    angle_rad: definition.angle_rad(),
                    arc_length_cm: definition.arc_length_cm(),
                    side: definition.side().to_gui(),
                    direction: definition.direction().to_gui(),
                    bend_minimum: definition.bend_minimum(),
                },
            ))
        })
        .collect()
}

pub(super) fn request_to_inputs(request: &GuiBendPartRequest) -> Option<BendPartInputs> {
    Some(BendPartInputs {
        body: request.body.clone()?,
        sketch: request.sketch?,
        line_entity: request.line_entity?,
        method: request.method.from_gui(),
        radius_cm: request.radius_cm,
        angle_rad: request.angle_rad,
        arc_length_cm: request.arc_length_cm,
        side: request.side.from_gui(),
        direction: request.direction.from_gui(),
        bend_minimum: request.bend_minimum,
    })
}

pub(super) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!(
            "bend part body key {hex:?}: expected even hex length"
        ));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for chunk in hex.as_bytes().as_chunks::<2>().0 {
        let pair =
            std::str::from_utf8(chunk).map_err(|cause| format!("bend part body key: {cause}"))?;
        let byte = u8::from_str_radix(pair, 16)
            .map_err(|cause| format!("bend part body key {pair:?}: {cause}"))?;
        out.push(byte);
    }
    Ok(out)
}
