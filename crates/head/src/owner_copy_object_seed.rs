// SPDX-License-Identifier: GPL-2.0-only
//! Edit-seed hydration and request conversion helpers for Part Modify Copy Object (#3918).
use oblikovati_automation::CopyObjectInputs;
use oblikovati_gui::{GuiCopyObjectEditSeed, GuiCopyObjectRequest};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiCopyObjectEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::CopyObject(def) = feature.definition() else {
            continue;
        };
        seeds.insert(
            feature.id(),
            GuiCopyObjectEditSeed {
                feature_name: feature.name().to_owned(),
                source_bodies: def.source_bodies().to_vec(),
                method: def.method(),
                output: def.output(),
                existing_target: def.existing_target().map(<[u8]>::to_vec),
                delete_original: def.delete_original(),
            },
        );
    }
    seeds
}

pub(super) fn request_to_inputs(request: &GuiCopyObjectRequest) -> CopyObjectInputs {
    CopyObjectInputs {
        source_bodies: request.source_bodies.clone(),
        method: request.method,
        output: request.output,
        existing_target: request.existing_target.clone(),
        delete_original: request.delete_original,
    }
}

pub(super) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("body key {hex:?}: expected even-length hex bytes"));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair).map_err(|cause| cause.to_string())?;
        let byte = u8::from_str_radix(text, 16)
            .map_err(|cause| format!("body key byte {text:?}: {cause}"))?;
        bytes.push(byte);
    }
    Ok(bytes)
}
