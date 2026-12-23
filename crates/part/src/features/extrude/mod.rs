// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Extrude` (alias `"E"`, shortcut `"Shift+E"`).

mod boolean_target;
mod extent;
mod panel;
mod wire_add;

use crate::features::panel_values::{
    boolean_value, choice_value, optional_angle_value, profile_tag,
};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{SketchPrismDefinition, SketchPrismDirection, SketchPrismSelection},
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            dto::{
                deserialize_dto, eval_angle_expr_rad, eval_length_expr_cm,
                parse_thin_feature_value, resolve_open_or_closed_profile,
            },
            first_scalar_f64, json_name, scalar, scalar_f64_at, sketch_at_index, wire_err,
        },
    },
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET, featureargs,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketchId;
pub(crate) use panel::panel_request;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add an Extrude feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit an Extrude feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect an Extrude feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[FieldBlueprint::Selector {
    id: "profiles",
    label: "Profiles",
    kind: SelectorKind::Profile,
    min_count: 1,
    max_count: None,
}];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "extent",
        label: "Extent",
        options: &["Distance", "ThroughAll", "ToNext", "ToFace", "Symmetric"],
        default_selected: "Distance",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Selector {
        id: "to_face",
        label: "End Face",
        kind: SelectorKind::Face,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper Angle",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["Join", "Cut", "Intersect", "NewBody"],
        default_selected: "Join",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: INPUT_FIELDS,
    },
    SectionBlueprint {
        id: "behavior",
        title: "Behavior",
        collapsed: false,
        fields: BEHAVIOR_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Extrude",
        label: "Extrude",
        tab: "3D Model",
        category: "Create",
        alias: "E",
        primary_word: "EXTRUDE",
        aliases: &["EXT"],
        syntax: "EXTRUDE (profile) <distance> [Join|Cut|Intersect|NewBody]",
        prompt: "Select profile and enter extrusion distance",
        options: &["Join", "Cut", "Intersect", "NewBody", "Symmetric"],
        default_chord: Some("Shift+E"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let (extent, face) = panel::shown_extent(&r);
    let outputs = r.additional_outputs.iter().map(|output| &output.selection);
    let profiles = std::iter::once(&r.selection).chain(outputs);
    let profiles = profiles.filter_map(|profile| profile_tag(doc, r.sketch, profile));
    let operation = d.boolean_target().map(|target| target.operation());
    panel_map([
        ("profiles", sel_val(profiles.collect())),
        ("extent", choice_value(extent)),
        ("distance", panel::shown_distance(&r, doc)),
        ("to_face", sel_val(face.into_iter().collect())),
        ("taper", optional_angle_value(r.taper.as_ref(), doc)),
        ("boolean", boolean_value(operation)),
    ])
}

fn resolved_taper_deg(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    d.taper()
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees()
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Vec::new();
    };
    let mut out = vec![scalar(0, "Distance", "cm", resolved_depth(d, params))];
    if let Some(taper) = d.taper().and_then(|a| a.resolve(params).ok()) {
        out.push(scalar(1, "Taper", "deg", taper.to_degrees()));
    }
    out
}

fn apply_edit(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Err(wire_err("edit extrude", "SketchPrism definition"));
    };
    let mut recipe = d.recipe();
    let val = first_scalar_f64(req)?;
    let unit = unit_displacement(d, doc.parameters());
    recipe.displacement = unit.map(|c| DatumLength::Constant(c * val));
    let base =
        SketchPrismDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit extrude", e))?;
    let updated = apply_optional_taper(base, scalar_f64_at(req, 1))?;
    Ok(PartFeatureDefinition::SketchPrism(Box::new(updated)))
}

fn apply_optional_taper(
    base: SketchPrismDefinition,
    taper_deg: Option<f64>,
) -> Result<SketchPrismDefinition, DomainError> {
    let Some(deg) = taper_deg else {
        return Ok(base);
    };
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit taper", e))?;
    base.with_taper(Some(angle))
        .map_err(|e| wire_err("edit taper", e))
}

fn resolved_depth(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    crate::vec3::norm(vec)
}

fn unit_displacement(d: &SketchPrismDefinition, params: &ParameterSheet) -> [f64; 3] {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    let len = crate::vec3::norm(vec);
    if len > crate::tolerances::DIRECTION_TOL {
        return [vec[0] / len, vec[1] / len, vec[2] / len];
    }
    [0.0, 0.0, 1.0]
}

#[cfg(test)]
mod extent_tests;
#[cfg(test)]
mod tests;
