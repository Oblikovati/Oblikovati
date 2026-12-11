// SPDX-License-Identifier: GPL-2.0-only
//! Edit-seed hydration and request conversion helpers for Part Modify Copy Object (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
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
                method: def.method().to_gui(),
                output: def.output().to_gui(),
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
        method: request.method.from_gui(),
        output: request.output.from_gui(),
        existing_target: request.existing_target.clone(),
        delete_original: request.delete_original,
    }
}

pub(super) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, String> {
    crate::owner::owner_shared::decode_hex_key(hex)
}
