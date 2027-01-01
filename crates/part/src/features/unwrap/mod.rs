// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Unwrap`: the flat pattern of one face.
mod wire_add;

use crate::{
    feature::unwrap::UnwrapAlignment,
    features::{
        arg_edit::edit_with_args,
        field::{choice, picks, toggle},
        panel_input::{PanelInput, PanelRequest},
        panel_values::edge_values,
        spec::{FEATURE_WIRE, PartSliceMeta, open_section, prelude::*},
    },
};
use oblikovati_command_core::PanelValue;
use serde_json::json;
pub(crate) use wire_add::wire_add;

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "input",
    "Input Geometry",
    &[
        picks("face", "Face", SelectorKind::Face, 1, None),
        toggle("auto_face_chain", "Auto Face Chain", true),
        toggle("merge_result_body", "Merge Result Body", true),
        choice("alignment", "Alignment", &["XY", "XZ", "YZ", "Flip"], "XY"),
        picks("linear_edges", "Linear Result", SelectorKind::Edge, 0, None),
        picks("rigid_edges", "Rigid Result", SelectorKind::Edge, 0, None),
        picks("seam_edges", "Seam Edges", SelectorKind::Edge, 0, None),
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
    selects_result: false,
};

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let faces = input.faces("face")?;
    let Some(first) = faces.first() else {
        return Err(input.refuse("face", "at least one face"));
    };
    let args = json!({
        "faceRef": first,
        "faceRefs": faces,
        "alignment": input.choice("alignment")?.to_lowercase(),
        "autoFaceChain": input.toggle("auto_face_chain")?,
        "mergeResultBody": input.toggle("merge_result_body")?,
    });
    input.not_applicable(&["linear_edges", "rigid_edges", "seam_edges"]);
    Ok(PanelRequest::feature(featureargs::KIND_UNWRAP, args))
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Unwrap(unwrap) = def else {
        return InitialPanelValues::new();
    };
    let align = UnwrapAlignment::label(unwrap.alignment());
    let chain = PanelValue::Toggle(unwrap.auto_face_chain());
    let merge = PanelValue::Toggle(unwrap.merge_result_body());
    panel_map([
        ("face", face_values(unwrap.faces())),
        ("alignment", choice_value(align)),
        ("auto_face_chain", chain),
        ("merge_result_body", merge),
        ("linear_edges", edge_values(unwrap.linear_result_edges())),
        ("rigid_edges", edge_values(unwrap.rigid_result_edges())),
        ("seam_edges", edge_values(unwrap.seam_edges())),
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
