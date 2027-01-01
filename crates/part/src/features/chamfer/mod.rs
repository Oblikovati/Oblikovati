// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Chamfer` (alias `"CF"`).

mod panel;
mod wire_add;
use crate::feature::chamfer_options::{ChamferDrivenDimension, ChamferMode, ChamferPartialSpec};
use crate::features::panel_values::{choice_value, edge_values, face_values, length_value};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        chamfer::ChamferDefinition, part::PartFeatureDefinition, work_geometry::DatumLength,
    },
    features::{
        field::{EDGE_SELECT_MODES, choice, quantity, size, toggle},
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map,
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
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::{driven_note, panel_request};

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Chamfer feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Chamfer feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Chamfer feature"),
];

/// The length of the one selected edge, or zero. The panel does not show this field.
pub(crate) const EDGE_LENGTH: &str = "edge_length";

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
    // The face that has the first distance; a chamfer with two sizes must know it.
    FieldBlueprint::Selector {
        id: "reference_face",
        label: "Reference Face",
        kind: SelectorKind::Face,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "distance2",
        label: "Second Distance",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Button {
        id: "swap",
        label: "Swap Distances",
        press: panel::swap_distances,
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "45 deg",
    },
    toggle("partial", "Partial", false),
    quantity(
        "partial_start",
        "Distance to Start",
        Dimension::Length,
        "0 mm",
    ),
    size(
        "partial_length",
        "Partial Length",
        Dimension::Length,
        "10 mm",
    ),
    quantity("partial_end", "Distance to End", Dimension::Length, "0 mm"),
    choice(
        "partial_driven",
        "Set Driven Dimension",
        &["To Start", "Chamfer", "To End"],
        "To End",
    ),
    // The workspace measures the selected edge, because the panel cannot see the model.
    quantity(EDGE_LENGTH, "Edge Length", Dimension::Length, "0 mm"),
    choice("select", "Selection Mode", EDGE_SELECT_MODES, "Edge"),
    toggle("chain", "Automatic Edge Chain", true),
    choice(
        "edge_chain",
        "Edge Chain",
        &["Tangent", "Single"],
        "Tangent",
    ),
    choice("setback", "Setback", &["Setback", "No Setback"], "Setback"),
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
    selects_result: false,
};

fn chamfer_mode_label(mode: ChamferMode) -> &'static str {
    match mode {
        ChamferMode::EqualDistance => "EqualDistance",
        ChamferMode::TwoDistances => "TwoDistances",
        ChamferMode::DistanceAndAngle => "DistanceAndAngle",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Chamfer(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let second = r.options.distance2.as_ref().unwrap_or(&r.distance);
    let mut values = panel_map([
        ("edges", edge_values(&r.edges)),
        ("distance", length_value(&r.distance, doc)),
        ("mode", choice_value(chamfer_mode_label(r.options.mode))),
        ("distance2", length_value(second, doc)),
        ("angle", expr_val(r.options.angle_deg, "deg")),
    ]);
    values.extend(option_values(&r.options));
    values.extend(partial_values(r.options.partial.as_ref()));
    values
}

fn option_values(o: &crate::feature::chamfer_options::ChamferOptions) -> InitialPanelValues {
    let ref_face = face_values(o.reference_face.as_slice());
    let chain = if o.edge_chain_second {
        "Single"
    } else {
        "Tangent"
    };
    let setback = if o.setback_second {
        "No Setback"
    } else {
        "Setback"
    };
    panel_map([
        ("chain", PanelValue::Toggle(o.automatic_edge_chain)),
        ("edge_chain", choice_value(chain)),
        ("setback", choice_value(setback)),
        ("reference_face", ref_face),
    ])
}

fn partial_values(partial: Option<&ChamferPartialSpec>) -> InitialPanelValues {
    let [start, length, end, edge] = partial.map_or([0.0, 1.0, 0.0, 0.0], partial_lengths);
    panel_map([
        ("partial", PanelValue::Toggle(partial.is_some())),
        ("partial_start", expr_val(start, "cm")),
        ("partial_length", expr_val(length, "cm")),
        ("partial_end", expr_val(end, "cm")),
        ("partial_driven", choice_value(driven_label(partial))),
        (EDGE_LENGTH, expr_val(edge, "cm")),
    ])
}

fn partial_lengths(s: &ChamferPartialSpec) -> [f64; 4] {
    [
        s.to_start_cm,
        s.chamfer_length_cm,
        s.to_end_cm,
        s.edge_length_cm,
    ]
}

fn driven_label(partial: Option<&ChamferPartialSpec>) -> &'static str {
    match partial.map(|span| span.driven) {
        Some(ChamferDrivenDimension::ToStart) => "To Start",
        Some(ChamferDrivenDimension::Chamfer) => "Chamfer",
        _ => "To End",
    }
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
