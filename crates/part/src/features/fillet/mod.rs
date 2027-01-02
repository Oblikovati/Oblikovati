// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Fillet` (alias `"F"`, shortcut `"Shift+F"`).

mod edge_sets;
mod face_fillet;
mod panel;
#[cfg(test)]
mod setback_tests;
mod wire_add;
use crate::features::{
    field::{EDGE_SELECT_MODES, choice, picks, toggle},
    panel_values::{choice_value, edge_values, length_value, value_text},
};
use crate::kernel::body_queries::hex_key;
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        fillet::FilletDefinition,
        fillet_options::{FilletContinuity, FilletVariablePoint},
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map,
        },
        wire_helpers::wire_err,
    },
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::{POSITIONS, middle_of_largest_gap, panel_request};

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Fillet feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Fillet feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Fillet feature"),
];

const CONSTANT: &str = "Constant";
/// The radius changes along one edge, from position 0 to position 1.
const VARIABLE: &str = "Variable";
/// Corner setback at a shared vertex of 3+ filleted edges.
pub(super) const SETBACK: &str = "Corner Setback";
pub(super) const ARC: &str = "Arc";
pub(super) const CONIC: &str = "Conic";
pub(super) const G2: &str = "G2";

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
        default_expr: edge_sets::FIRST_RADIUS,
    },
    FieldBlueprint::Steps {
        id: edge_sets::FIELD,
        spec: &edge_sets::EDGE_SETS,
    },
    choice("type", "Type", &[CONSTANT, VARIABLE, SETBACK], CONSTANT),
    choice("section", "Cross Section", &[ARC, CONIC, G2], ARC),
    FieldBlueprint::PositiveQuantity {
        id: "rho",
        label: "Conic Rho",
        dimension: Dimension::Unitless,
        default_expr: "0.5",
    },
    FieldBlueprint::Rows {
        id: "positions",
        spec: &POSITIONS,
    },
    toggle("smooth_transition", "Smooth Radius Transition", true),
    picks(
        "setback_vertex",
        "Setback Vertex",
        SelectorKind::Vertex,
        0,
        Some(1),
    ),
    toggle("setback_minimal", "Minimal", false),
    FieldBlueprint::PositiveQuantity {
        id: "setback_edge_1",
        label: "Edge 1",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "setback_edge_2",
        label: "Edge 2",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "setback_edge_3",
        label: "Edge 3",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    choice("select", "Selection Mode", EDGE_SELECT_MODES, "Edge"),
    toggle("chain", "Automatic Edge Chain", true),
];

const ADVANCED_FIELDS: &[FieldBlueprint] = &[
    toggle("roll_along_sharp", "Roll Along Sharp Edges", false),
    toggle("rolling_ball", "Rolling Ball Where Possible", true),
    toggle("preserve_all", "Preserve All Features", true),
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "selection_sets",
        title: "Selection Sets",
        collapsed: false,
        fields: FIELDS,
    },
    SectionBlueprint {
        id: "advanced",
        title: "Advanced Properties",
        collapsed: true,
        fields: ADVANCED_FIELDS,
    },
];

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
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Fillet(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let kind = match (
        r.options.variable_points.is_empty(),
        r.options.edge_sets.is_empty(),
        r.options.corner_setback.is_some(),
    ) {
        (true, true, true) => SETBACK,
        (true, true, false) => CONSTANT,
        (false, true, false) => VARIABLE,
        (true, false, false) => CONSTANT,
        _ => return InitialPanelValues::new(),
    };
    hydrate_fillet_values(&r, kind, doc)
}

fn fillet_section_label(r: &crate::feature::fillet::FilletRecipe) -> &'static str {
    match (r.options.continuity, r.options.conic_rho) {
        (FilletContinuity::SmoothG2, _) => G2,
        (_, Some(_)) => CONIC,
        _ => ARC,
    }
}

fn hydrate_fillet_values(
    r: &crate::feature::fillet::FilletRecipe,
    kind: &str,
    doc: &PartDocument,
) -> InitialPanelValues {
    let mut values = panel_map([
        ("edges", edge_values(&r.edges)),
        ("radius", length_value(&r.radius, doc)),
        ("type", choice_value(kind)),
        ("section", choice_value(fillet_section_label(r))),
    ]);
    hydrate_fillet_advanced(&mut values, r);
    add_fillet_extras(&mut values, r, doc);
    edge_sets::show(&mut values, &r.options, doc);
    values
}

fn hydrate_fillet_advanced(
    values: &mut InitialPanelValues,
    r: &crate::feature::fillet::FilletRecipe,
) {
    let adv = &r.options.advanced;
    let toggles = [
        ("chain", adv.automatic_edge_chain),
        ("smooth_transition", r.options.smooth_radius_transition),
        ("roll_along_sharp", adv.roll_along_sharp_edges),
        ("rolling_ball", adv.rolling_ball_where_possible),
        ("preserve_all", adv.preserve_all_features),
    ];
    for (key, checked) in toggles {
        values.insert(key.into(), PanelValue::Toggle(checked));
    }
}

fn add_fillet_extras(
    values: &mut InitialPanelValues,
    r: &crate::feature::fillet::FilletRecipe,
    doc: &PartDocument,
) {
    if let Some(rho) = r.options.conic_rho {
        values.insert("rho".into(), expr_val(rho, ""));
    }
    if !r.options.variable_points.is_empty() {
        values.insert(
            "positions".into(),
            shown_positions(&r.options.variable_points, doc),
        );
    }
    if let Some(sb) = &r.options.corner_setback {
        hydrate_setback(values, sb, &r.radius, doc);
    }
}

fn hydrate_setback(
    values: &mut InitialPanelValues,
    sb: &crate::feature::fillet_options::FilletCornerSetback,
    fallback: &DatumLength,
    doc: &PartDocument,
) {
    let vertex = format!("vertex:{}", hex_key(&sb.vertex));
    values.insert("setback_vertex".into(), PanelValue::Selection(vec![vertex]));
    values.insert("setback_minimal".into(), PanelValue::Toggle(sb.minimal));
    let shown = if sb.minimal { own_length } else { length_value };
    for (index, id) in ["setback_edge_1", "setback_edge_2", "setback_edge_3"]
        .into_iter()
        .enumerate()
    {
        let dist = sb.distances.get(index).unwrap_or(fallback);
        values.insert(id.into(), shown(dist, doc));
    }
}

/// The size of a length without its parameter. Minimal keeps only the radius, and three fields
/// that name the parameter of the radius change together (#4405).
fn own_length(length: &DatumLength, doc: &PartDocument) -> PanelValue {
    let value = length.resolve(doc.parameters());
    value.map_or_else(|_| length_value(length, doc), |value| expr_val(value, "cm"))
}

/// The rows of the table with the radius positions.
fn shown_positions(points: &[FilletVariablePoint], doc: &PartDocument) -> PanelValue {
    let rows = points.iter().map(|point| {
        let radius = value_text(&length_value(&point.radius, doc));
        [point.position.to_string(), radius]
    });
    let rows: Vec<_> = rows.collect();
    PanelValue::Text(serde_json::json!(rows).to_string())
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Fillet(d) = def else {
        return Vec::new();
    };
    edge_sets::scalars(&d.recipe(), params)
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
    edge_sets::edit_radii(&mut recipe, req)?;
    let updated = FilletDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit fillet", e))?;
    Ok(PartFeatureDefinition::Fillet(Box::new(updated)))
}
