// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Rib`: a wall from an open sketch line to the body.
mod panel;
mod wire_add;

use crate::{
    feature::sketch_rib::{RibDirection, RibThickenSide, RibThicknessPlane},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::{FEATURE_WIRE, PartSliceMeta, prelude::*},
    },
};
pub(crate) use panel::panel_request;
pub(crate) use wire_add::wire_add;

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "thickness",
        label: "Thickness",
        unit: "cm",
    },
    ScalarArg {
        key: "depth",
        label: "Depth",
        unit: "cm",
    },
];

const META: PartSliceMeta = PartSliceMeta {
    command_id: "Create.Rib",
    label: "Rib",
    tab: "3D Model",
    category: "Create",
    alias: "RB",
    primary_word: "RIB",
    aliases: &[],
    syntax: "RIB (line) [thickness] [ToNext|Distance]",
    prompt: "Select open sketch line for rib",
    options: &["ToNext", "Distance"],
    default_chord: None,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    supports_dim_input: true,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("thickness"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

fn rib_direction_label(dir: RibDirection) -> &'static str {
    match dir {
        RibDirection::ParallelToSketchPlane => "ParallelToSketchPlane",
        RibDirection::NormalToSketchPlane => "NormalToSketchPlane",
    }
}

fn rib_side_label(side: RibThickenSide) -> &'static str {
    match side {
        RibThickenSide::Symmetric => "Symmetric",
        RibThickenSide::Side1 => "Side1",
        RibThickenSide::Side2 => "Side2",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchRib(rib) = def else {
        return InitialPanelValues::new();
    };
    let mut values = rib_panel_values(rib, doc);
    if let Some(d) = rib.depth() {
        values.insert("depth".to_owned(), length_value(&d, doc));
    }
    values
}

fn rib_thickness_plane_label(plane: RibThicknessPlane) -> &'static str {
    match plane {
        RibThicknessPlane::AtTop => "At Top",
        RibThicknessPlane::AtRoot => "At Root",
    }
}

fn rib_panel_values(
    rib: &crate::feature::sketch_rib::SketchRibDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let extent = if rib.to_next() { "ToNext" } else { "Distance" };
    let dir = rib_direction_label(rib.direction());
    let plane = rib_thickness_plane_label(rib.thickness_plane());
    panel_map([
        ("profile", sel_val(rib_curve_tags(rib))),
        ("thickness", length_value(&rib.thickness(), doc)),
        ("side", choice_value(rib_side_label(rib.thicken_side()))),
        ("direction", choice_value(dir)),
        ("flip", PanelValue::Toggle(rib.flip_direction())),
        ("extent", choice_value(extent)),
        ("extend_profile", PanelValue::Toggle(rib.extend_profile())),
        ("thickness_plane", choice_value(plane)),
        ("draft", angle_value(&rib.draft(), doc)),
    ])
}

fn rib_curve_tags(rib: &crate::feature::sketch_rib::SketchRibDefinition) -> Vec<String> {
    let sketch = rib.sketch().0;
    rib.profile_curves()
        .iter()
        .map(|c| format!("sketch:{sketch}/entity/{}", c.0))
        .collect()
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchRib(rib) = def else {
        return Vec::new();
    };
    let depth = rib.depth().and_then(|depth| depth.resolve(params).ok());
    scalar_list(&SCALARS, [rib.thickness().resolve(params).ok(), depth])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}
