// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.MoveBodies` (alias `"MB"`).

use crate::feature::move_body::{MoveBodyDefinition, MoveBodyOperation};
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint, expr_val,
    panel_map, sel_val,
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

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
};

/// Hydrate initial Browser Edit panel values from an authored [`MoveBodyDefinition`].
pub(crate) fn hydrate_edit(
    def: &MoveBodyDefinition,
    params: &ParameterSheet,
) -> InitialPanelValues {
    let (mode, [dx, dy, dz]) = resolve_first_motion(def, params);
    panel_map([
        (
            "bodies",
            sel_val(vec![format!("body:{}", def.body_source().0)]),
        ),
        ("mode", PanelValue::Choice(mode.into())),
        ("dx", expr_val(dx, "cm")),
        ("dy", expr_val(dy, "cm")),
        ("dz", expr_val(dz, "cm")),
    ])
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
