// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Unwrap`: the flat pattern of one face.
mod wire_add;

use crate::{
    feature::unwrap::UnwrapAlignment,
    features::{
        arg_edit::edit_with_args,
        field::{choice, one_pick},
        panel_input::{PanelInput, PanelRequest},
        spec::{FEATURE_WIRE, PartSliceMeta, open_section, prelude::*},
    },
};
use serde_json::json;
pub(crate) use wire_add::wire_add;

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "input",
    "Input Geometry",
    &[
        one_pick("face", "Face", SelectorKind::Face),
        choice("alignment", "Alignment", &["XY", "XZ", "YZ", "Flip"], "XY"),
    ],
)];

const META: PartSliceMeta = PartSliceMeta {
    command_id: "Create.Unwrap",
    label: "Unwrap",
    tab: "3D Model",
    category: "Create",
    alias: "UNW",
    primary_word: "UNWRAP",
    aliases: &[],
    syntax: "UNWRAP (face) [XY|XZ|YZ|Flip]",
    prompt: "Select planar or cylindrical face to unwrap",
    options: &["XY", "XZ", "YZ", "Flip"],
    default_chord: None,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    supports_dim_input: false,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request,
};

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let faces = input.faces("face")?;
    let [face] = faces.as_slice() else {
        return Err(input.refuse("face", "one face"));
    };
    let args = json!({
        "faceRef": face,
        "alignment": input.choice("alignment")?.to_lowercase(),
    });
    Ok(PanelRequest::feature(featureargs::KIND_UNWRAP, args))
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Unwrap(unwrap) = def else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("face", face_values(unwrap.faces())),
        (
            "alignment",
            choice_value(UnwrapAlignment::label(unwrap.alignment())),
        ),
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
