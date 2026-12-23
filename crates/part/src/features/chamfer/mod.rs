// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Chamfer` (alias `"CF"`).

mod panel;
mod wire_add;
use crate::feature::chamfer_options::ChamferMode;
use crate::features::panel_values::{choice_value, edge_values, length_value};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        chamfer::ChamferDefinition, part::PartFeatureDefinition, work_geometry::DatumLength,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_length_cm, json_name, resolve_body_and_edges, scalar, wire_err,
        },
    },
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::panel_request;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Chamfer feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Chamfer feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Chamfer feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "edges",
        label: "Edges",
        kind: SelectorKind::Edge,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mode",
        options: &["EqualDistance", "TwoDistances", "DistanceAndAngle"],
        default_selected: "EqualDistance",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "distance2",
        label: "Second Distance",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "45 deg",
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "chamfer",
    title: "Chamfer",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Chamfer",
        label: "Chamfer",
        tab: "3D Model",
        category: "Modify",
        alias: "CF",
        primary_word: "CHAMFEREDGE",
        aliases: &["CHAMFER"],
        syntax: "CHAMFEREDGE (edges) <distance> [EqualDistance|TwoDistances|DistanceAndAngle]",
        prompt: "Select solid edges and enter chamfer distance",
        options: &["EqualDistance", "TwoDistances", "DistanceAndAngle"],
        default_chord: None,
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
    let PartFeatureDefinition::Chamfer(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.options.mode {
        ChamferMode::EqualDistance => "EqualDistance",
        ChamferMode::TwoDistances => "TwoDistances",
        ChamferMode::DistanceAndAngle => "DistanceAndAngle",
    };
    let second = r.options.distance2.as_ref().unwrap_or(&r.distance);
    panel_map([
        ("edges", edge_values(&r.edges)),
        ("distance", length_value(&r.distance, doc)),
        ("mode", choice_value(mode)),
        ("distance2", length_value(second, doc)),
        ("angle", expr_val(r.options.angle_deg, "deg")),
    ])
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Chamfer(d) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Distance",
        "cm",
        d.distance().resolve(params).unwrap_or(0.0),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Chamfer(d) = def else {
        return Err(wire_err("edit chamfer", "Chamfer definition"));
    };
    let mut recipe = d.recipe();
    recipe.distance = DatumLength::Constant(first_scalar_f64(req)?);
    let updated =
        ChamferDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit chamfer", e))?;
    Ok(PartFeatureDefinition::Chamfer(Box::new(updated)))
}
