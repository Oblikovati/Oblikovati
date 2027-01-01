// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Emboss`: raise or engrave a sketch profile.
mod panel;
mod wire_add;

use crate::{
    feature::sketch_emboss::EmbossType,
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::{FEATURE_WIRE, PartSliceMeta, prelude::*},
    },
};
pub(crate) use panel::{FROM_PLANE, panel_request};
pub(crate) use wire_add::wire_add;

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "depth",
        label: "Depth",
        unit: "cm",
    },
    ScalarArg {
        key: "taper",
        label: "Taper",
        unit: "deg",
    },
];

pub(crate) const COMMAND: &str = "Create.Emboss";

const META: PartSliceMeta = PartSliceMeta {
    command_id: COMMAND,
    label: "Emboss",
    tab: "3D Model",
    category: "Create",
    alias: "EMB",
    primary_word: "EMBOSS",
    aliases: &[],
    syntax: "EMBOSS (profile) [depth] [EmbossFromFace|EngraveFromFace|FromPlane]",
    prompt: "Select sketch profile to emboss",
    options: &["EmbossFromFace", "EngraveFromFace", "FromPlane"],
    default_chord: None,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    supports_dim_input: true,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("depth"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

fn emboss_mode_label(kind: EmbossType) -> &'static str {
    match kind {
        EmbossType::EmbossFromFace => "EmbossFromFace",
        EmbossType::EngraveFromFace => "EngraveFromFace",
        EmbossType::EmbossEngraveFromPlane => panel::FROM_PLANE,
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchEmboss(emboss) = def else {
        return InitialPanelValues::new();
    };
    let r = emboss.recipe();
    let profile = match r.text {
        Some(text) => Some(format!("sketch:{}/entity/{}", r.sketch.0, text.0)),
        None => profile_tag(doc, r.sketch, &r.selection),
    };
    panel_map([
        ("profile", sel_val(profile.into_iter().collect())),
        ("depth", length_value(&r.depth, doc)),
        ("mode", choice_value(emboss_mode_label(r.emboss_type))),
        ("flip", PanelValue::Toggle(r.direction_reversed)),
        ("taper", angle_value(&r.taper, doc)),
        ("wrap", PanelValue::Toggle(r.wrap_to_face)),
        ("wrap_face", face_values(r.wrap_face.as_slice())),
    ])
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchEmboss(emboss) = def else {
        return Vec::new();
    };
    let recipe = emboss.recipe();
    let taper = recipe.taper.resolve(params).ok().map(f64::to_degrees);
    scalar_list(&SCALARS, [recipe.depth.resolve(params).ok(), taper])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}
