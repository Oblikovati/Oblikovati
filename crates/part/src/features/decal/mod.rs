// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Decal`: apply a sketch image to a face of a body (#4424).
mod panel;
mod wire_add;

use crate::features::{
    arg_edit::edit_with_args,
    spec::{FEATURE_WIRE, PartSliceMeta, prelude::*},
};
pub(crate) use wire_add::{ARGS, wire_add};

/// Canonical `features.add` / `features.list` kind name for a Decal feature.
pub(crate) const KIND_DECAL: &str = "decal";
/// Canonical command ID for the Decal slice.
pub(crate) const COMMAND: &str = "Create.Decal";

const META: PartSliceMeta = PartSliceMeta {
    command_id: COMMAND,
    label: "Decal",
    tab: "3D Model",
    category: "Create",
    alias: "DEC",
    primary_word: "DECAL",
    aliases: &["Part.Decal"],
    syntax: "DECAL (face) (image)",
    prompt: "Select sketch image and target face",
    options: &[],
    default_chord: None,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    supports_dim_input: false,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: panel::panel_request,
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchDecal(decal) = def else {
        return InitialPanelValues::new();
    };
    let recipe = decal.recipe();
    let image_tag = format!("sketch:{}/image/{}", recipe.sketch.0, recipe.image.0);
    panel_map([
        ("image", sel_val(vec![image_tag])),
        (
            "face",
            face_values(std::slice::from_ref(&recipe.target_face)),
        ),
        ("chain_faces", PanelValue::Toggle(recipe.chain_faces)),
        ("wrap_to_face", PanelValue::Toggle(recipe.wrap_to_face)),
    ])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &[])
}
