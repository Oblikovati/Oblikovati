// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.MoveBodies` (alias `"MB"`).

mod panel;
mod wire_add;
use crate::features::panel_values::body_values;
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        field::toggle,
        list_field::Steps,
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map,
        },
        wire_helpers::{scalar, scalar_f64_at, wire_err},
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use panel::MOVES;
pub(crate) use panel::panel_request;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Move Bodies feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Move Bodies feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Move Bodies feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "bodies",
        label: "Bodies",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Steps {
        id: "moves",
        spec: &MOVES,
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Move Type",
        options: &["FreeDrag", "MoveAlongRay", "RotateAboutLine"],
        default_selected: "FreeDrag",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "dx",
        label: "X Offset",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "dy",
        label: "Y Offset",
        dimension: Dimension::Length,
        default_expr: "0 mm",
    },
    FieldBlueprint::Quantity {
        id: "dz",
        label: "Z Offset",
        dimension: Dimension::Length,
        default_expr: "0 mm",
    },
    FieldBlueprint::Selector {
        id: "axis",
        label: "Direction or Rotation Axis",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
    toggle("reverse", "Reverse Direction", false),
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance Along Axis",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Rotation Angle",
        dimension: Dimension::Angle,
        default_expr: "90 deg",
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "move_body",
    title: "Move Bodies",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.MoveBodies",
        label: "Move Bodies",
        tab: "3D Model",
        category: "Modify",
        alias: "MB",
        primary_word: "MOVEBODY",
        aliases: &["3DMOVE"],
        syntax: "MOVEBODY (body) <dx> [FreeDrag|MoveAlongRay|RotateAboutLine]",
        prompt: "Select solid body and enter move offset",
        options: &["FreeDrag", "MoveAlongRay", "RotateAboutLine"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("dx"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::MoveBody(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mut values = panel_map([("bodies", body_values([&r.body]))]);
    let steps = r.operations.iter();
    let steps: Vec<_> = steps.map(|step| panel::shown_step(step, doc)).collect();
    if !steps.is_empty() {
        MOVES.show("moves", &mut values, &Steps { active: 0, steps });
    }
    values
}

fn resolve_first_motion(
    def: &MoveBodyDefinition,
    params: &ParameterSheet,
) -> (&'static str, [f64; 3]) {
    match def.operations().first() {
        Some(MoveBodyOperation::Translation(v)) => {
            ("FreeDrag", v.map(|d| d.resolve(params).unwrap_or(0.0)))
        }
        Some(MoveBodyOperation::AlongRay { distance, .. }) => (
            "MoveAlongRay",
            [distance.resolve(params).unwrap_or(0.0), 0.0, 0.0],
        ),
        Some(MoveBodyOperation::Rotation { .. }) => ("RotateAboutLine", [0.0, 0.0, 0.0]),
        None => ("FreeDrag", [0.0, 0.0, 0.0]),
    }
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::MoveBody(d) = def else {
        return Vec::new();
    };
    let (_, [dx, dy, dz]) = resolve_first_motion(d, params);
    vec![
        scalar(0, "X Offset", "cm", dx),
        scalar(1, "Y Offset", "cm", dy),
        scalar(2, "Z Offset", "cm", dz),
    ]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::MoveBody(d) = def else {
        return Err(wire_err("edit moveBody", "MoveBody definition"));
    };
    let mut recipe = d.recipe();
    let Some(first) = recipe.operations.first_mut() else {
        return Err(wire_err("edit moveBody", "at least one motion operation"));
    };
    update_first_operation(first, req)?;
    let updated =
        MoveBodyDefinition::from_recipe(recipe).map_err(|e| wire_err("edit moveBody", e))?;
    Ok(PartFeatureDefinition::MoveBody(Box::new(updated)))
}

fn update_first_operation(
    op: &mut MoveBodyOperation,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let vals = [
        scalar_f64_at(req, 0),
        scalar_f64_at(req, 1),
        scalar_f64_at(req, 2),
    ];
    if vals.iter().all(Option::is_none) {
        return Err(wire_err("edit moveBody", "scalar at index 0, 1, or 2"));
    }
    match op {
        MoveBodyOperation::Translation(vec) => update_translation(vec, vals),
        MoveBodyOperation::AlongRay { distance, .. } => update_ray_distance(distance, vals[0]),
        MoveBodyOperation::Rotation { .. } => {}
    }
    Ok(())
}

fn update_ray_distance(distance: &mut DatumLength, delta: Option<f64>) {
    if let Some(d) = delta {
        *distance = DatumLength::Constant(d);
    }
}

fn update_translation(vec: &mut [DatumLength; 3], vals: [Option<f64>; 3]) {
    for (slot, val) in vec.iter_mut().zip(vals) {
        if let Some(v) = val {
            *slot = DatumLength::Constant(v);
        }
    }
}
