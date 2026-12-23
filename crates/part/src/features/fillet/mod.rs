// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Fillet` (alias `"F"`, shortcut `"Shift+F"`).

mod panel;
mod wire_add;
use crate::features::{
    field::{choice, size},
    panel_values::{choice_value, edge_values, length_value},
};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{fillet::FilletDefinition, part::PartFeatureDefinition, work_geometry::DatumLength},
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map,
        },
        wire_helpers::{first_scalar_f64, scalar, wire_err},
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

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Fillet feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Fillet feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Fillet feature"),
];

const CONSTANT: &str = "Constant";
/// The radius goes from the first value to the end radius along one edge.
const VARIABLE: &str = "Variable";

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
    choice("type", "Type", &[CONSTANT, VARIABLE], CONSTANT),
    size("end_radius", "End Radius", Dimension::Length, "2 mm"),
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fillet",
    title: "Edge Fillet",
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
        syntax: "FILLETEDGE (edges) <radius>",
        prompt: "Select solid edges and enter fillet radius",
        options: &[],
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
    panel_request,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Fillet(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let (kind, end) = match (&r.options.variable_points[..], &r.options.edge_sets[..]) {
        ([], []) => (CONSTANT, &r.radius),
        ([_, end], []) => (VARIABLE, &end.radius),
        // The panel has no fields for more radii, and an edit must not lose them.
        _ => return InitialPanelValues::new(),
    };
    panel_map([
        ("edges", edge_values(&r.edges)),
        ("radius", length_value(&r.radius, doc)),
        ("type", choice_value(kind)),
        ("end_radius", length_value(end, doc)),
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
