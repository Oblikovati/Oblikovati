// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Fillet` (alias `"F"`, shortcut `"Shift+F"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{fillet::FilletDefinition, part::PartFeatureDefinition, work_geometry::DatumLength},
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_datum_length, json_name, resolve_body_and_edges, scalar,
            wire_err,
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
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Fillet feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Fillet feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Fillet feature"),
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
        id: "radius",
        label: "Radius",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "continuity",
        label: "Continuity",
        options: &["Tangent", "SmoothG2", "Inverted"],
        default_selected: "Tangent",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fillet",
    title: "Constant Fillet",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Fillet",
        label: "Fillet",
        tab: "3D Model",
        category: "Modify",
        alias: "F",
        primary_word: "FILLETEDGE",
        aliases: &["FILLET"],
        syntax: "FILLETEDGE (edges) <radius> [Tangent|SmoothG2|Inverted]",
        prompt: "Select solid edges and enter fillet radius",
        options: &["Tangent", "SmoothG2", "Inverted"],
        default_chord: Some("Shift+F"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("radius"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, edges) = resolve_body_and_edges(doc, eval, v)?;
    let radius = json_datum_length(doc, v, "radius", 0.2)?;
    let resolved = radius
        .resolve(doc.parameters())
        .map_err(|e| wire_err("fillet radius", e))?;
    let mut def = PartFeatureDefinition::fillet_constant(body, edges, resolved)?;
    if let PartFeatureDefinition::Fillet(f) = &mut def {
        let mut recipe = f.recipe();
        recipe.radius = radius;
        let updated =
            FilletDefinition::from_recipe(&recipe).map_err(|e| wire_err("fillet radius", e))?;
        **f = updated;
    }
    Ok((json_name(v, "Fillet"), def))
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Fillet(d) = def else {
        return InitialPanelValues::new();
    };
    let radius = d.radius().resolve(params).unwrap_or(0.2);
    let edges = (0..d.edges().len()).map(|i| format!("edge:{i}")).collect();
    panel_map([
        ("edges", sel_val(edges)),
        ("radius", expr_val(radius, "cm")),
    ])
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Fillet(d) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Radius",
        "cm",
        d.radius().resolve(params).unwrap_or(0.0),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Fillet(d) = def else {
        return Err(wire_err("edit fillet", "Fillet definition"));
    };
    let mut recipe = d.recipe();
    recipe.radius = DatumLength::Constant(first_scalar_f64(req)?);
    let updated = FilletDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit fillet", e))?;
    Ok(PartFeatureDefinition::Fillet(Box::new(updated)))
}
