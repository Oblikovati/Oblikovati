// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.SketchDriven`: copies of a feature at sketch points (#4424).
mod panel;
mod points;
mod wire_add;

use crate::feature::sketch_driven_pattern::SketchDrivenPatternBasePoint;
use crate::features::{
    arg_edit::edit_with_args,
    panel_input::point_text,
    panel_values::{face_values, feature_values},
    spec::{FEATURE_WIRE, PartSliceMeta, prelude::*},
};
use crate::kernel::body_queries::hex_key;
pub(crate) use wire_add::{ARGS, wire_add};

const META: PartSliceMeta = PartSliceMeta {
    command_id: "Pattern.SketchDriven",
    label: "Sketch Driven Pattern",
    tab: "3D Model",
    category: "Pattern",
    alias: "SPAT",
    primary_word: "SKETCHPATTERN",
    aliases: &[],
    syntax: "SKETCHPATTERN (feature)... (sketch points)...",
    prompt: "Select features and sketch point set",
    options: &[],
    default_chord: None,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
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
    let PartFeatureDefinition::SketchDrivenPattern(pattern) = def else {
        return InitialPanelValues::new();
    };
    let r = pattern.recipe();
    let sk = r.point_sketch.0;
    let pts = r
        .points
        .iter()
        .map(|p| format!("sketch:{sk}/entity/{}", p.0));
    panel_map([
        ("sources", feature_values(&r.sources)),
        ("points", sel_val(pts.collect())),
        ("orientation", choice_value(r.orientation.label())),
        ("reference_face", face_values(r.reference_face.as_slice())),
        ("base_point", shown_base_point(r.base_point.as_ref())),
        ("compute_method", choice_value(r.compute_method.label())),
    ])
}

fn shown_base_point(base: Option<&SketchDrivenPatternBasePoint>) -> PanelValue {
    let item = base.map(|base| match base {
        SketchDrivenPatternBasePoint::Vertex(key) => format!("vertex:{}", hex_key(key)),
        SketchDrivenPatternBasePoint::Coordinates(at) => point_text(*at),
    });
    sel_val(item.into_iter().collect())
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &[])
}
