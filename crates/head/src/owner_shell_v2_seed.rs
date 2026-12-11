// SPDX-License-Identifier: GPL-2.0-only
//! Edit-seed hydration and automation-input conversion for Part Modify Shell v2 (#4106).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::{ShellV2Inputs, ShellV2OverrideInput};
use oblikovati_gui::{GuiShellOverrideSet, GuiShellV2EditSeed, GuiShellV2Request};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition, work_geometry::DatumLength},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    generation: u64,
) -> BTreeMap<FeatureId, GuiShellV2EditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::Shell(definition) = feature.definition() else {
                return None;
            };
            let recipe = definition.recipe();
            let thickness = length_text(snapshot, recipe.thickness);
            let overrides = recipe
                .face_thicknesses
                .iter()
                .map(|entry| GuiShellOverrideSet {
                    face: Some(entry.face.clone()),
                    thickness: length_text(snapshot, entry.thickness),
                })
                .collect();
            Some((
                feature.id(),
                GuiShellV2EditSeed {
                    generation,
                    body: recipe.body,
                    openings: recipe.openings,
                    thickness,
                    direction: recipe.direction.to_gui(),
                    overrides,
                    options: recipe.options.to_gui(),
                },
            ))
        })
        .collect()
}

pub(super) fn request_to_inputs(request: &GuiShellV2Request, body: Vec<u8>) -> ShellV2Inputs {
    let overrides = request
        .overrides
        .iter()
        .map(|(face, thickness)| ShellV2OverrideInput {
            face: face.clone(),
            thickness: thickness.clone(),
        })
        .collect();
    ShellV2Inputs {
        body,
        openings: request.openings.clone(),
        thickness: request.thickness.clone(),
        direction: request.direction.from_gui(),
        overrides,
        options: request.options.from_gui(),
    }
}

fn length_text(snapshot: &DocumentSnapshot, length: DatumLength) -> String {
    crate::owner::owner_shared::part_shared::length_text(snapshot, length)
}
