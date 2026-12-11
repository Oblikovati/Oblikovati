// SPDX-License-Identifier: GPL-2.0-only
//! Edit seed extraction and request conversion helpers for Part Simplify (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::SimplifyInputs;
use oblikovati_gui::{GuiSimplifyEditSeed, GuiSimplifyRequest};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(snapshot: &DocumentSnapshot) -> BTreeMap<FeatureId, GuiSimplifyEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::Simplify(definition) = feature.definition() else {
            continue;
        };
        let recipe = definition.recipe();
        seeds.insert(
            feature.id(),
            GuiSimplifyEditSeed {
                preset: recipe.preset.to_gui(),
                body_mode: recipe.body_mode.to_gui(),
                selected_bodies: recipe.selected_bodies,
                exclude_by_size: recipe.exclude_by_size,
                max_diagonal_cm: recipe.max_diagonal_cm,
                envelope_mode: recipe.envelope_mode.to_gui(),
                envelope_type: recipe.envelope_type.to_gui(),
                envelope_bodies: recipe.envelope_bodies,
                remove_holes: recipe.remove_holes.to_gui(),
                remove_fillets: recipe.remove_fillets.to_gui(),
                remove_chamfers: recipe.remove_chamfers.to_gui(),
                remove_pockets: recipe.remove_pockets.to_gui(),
                remove_embosses: recipe.remove_embosses.to_gui(),
                remove_tunnels: recipe.remove_tunnels.to_gui(),
                fill_internal_voids: recipe.fill_internal_voids,
                remove_internal_bodies: recipe.remove_internal_bodies,
            },
        );
    }
    seeds
}

pub(super) fn request_to_inputs(request: &GuiSimplifyRequest) -> SimplifyInputs {
    SimplifyInputs {
        preset: request.preset.from_gui(),
        body_mode: request.body_mode.from_gui(),
        selected_bodies: request.selected_bodies.clone(),
        exclude_by_size: request.exclude_by_size,
        max_diagonal_cm: request.max_diagonal_cm,
        envelope_mode: request.envelope_mode.from_gui(),
        envelope_type: request.envelope_type.from_gui(),
        envelope_bodies: request.envelope_bodies.clone(),
        remove_holes: request.remove_holes.from_gui(),
        remove_fillets: request.remove_fillets.from_gui(),
        remove_chamfers: request.remove_chamfers.from_gui(),
        remove_pockets: request.remove_pockets.from_gui(),
        remove_embosses: request.remove_embosses.from_gui(),
        remove_tunnels: request.remove_tunnels.from_gui(),
        fill_internal_voids: request.fill_internal_voids,
        remove_internal_bodies: request.remove_internal_bodies,
    }
}

pub(super) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!(
            "simplify body key {hex:?}: expected even hex length"
        ));
    }
    (0..hex.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&hex[index..index + 2], 16)
                .map_err(|cause| format!("simplify body key {hex:?}: {cause}"))
        })
        .collect()
}
