// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specifications for `WorkPoint.Coordinates` and `WorkPoint.AtReference`.

pub(crate) mod wire;

use crate::document::PartDocument;
use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::dto::format_point_ref,
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_POINTS_CREATE,
        METHOD_WORK_POINTS_LIST,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_WORK_POINTS_CREATE, "Create a Work Point"),
    WireEndpoint::host_query(METHOD_WORK_POINTS_LIST, "List Work Points"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Work Point feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Work Point feature"),
];

const COORD_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "x",
        label: "X",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Quantity {
        id: "y",
        label: "Y",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Quantity {
        id: "z",
        label: "Z",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Choice {
        id: "frame",
        label: "Coordinate Frame",
        options: &["ModelOrigin", "ActiveUcs"],
        default_selected: "ModelOrigin",
        radio: false,
    },
];

const REF_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "reference",
        label: "Reference Point / Vertex",
        kind: SelectorKind::Vertex,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Associativity",
        options: &["Associative", "Grounded"],
        default_selected: "Associative",
        radio: true,
    },
];

const COORD_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_point_coordinates",
    title: "Work Point by Coordinates",
    collapsed: false,
    fields: COORD_FIELDS,
}];

const REF_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_point_reference",
    title: "Work Point at Reference",
    collapsed: false,
    fields: REF_FIELDS,
}];

pub(crate) const COORDINATES_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPoint.Coordinates",
        label: "Work Point",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPT",
        primary_word: "WORKPOINT",
        aliases: &["WPOINT", "WPCOORD"],
        syntax: "WORKPOINT <x,y,z> [ModelOrigin|ActiveUcs]",
        prompt: "Enter work point coordinates",
        options: &["ModelOrigin", "ActiveUcs"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: COORD_SEC,
    primary_quantity_id: Some("x"),
    require_positive_primary: false,
    hydrate_edit: hydrate_coordinates,
    scalars: wire::coord_scalars,
    apply_edit: wire::edit_coordinates,
};

pub(crate) const AT_REFERENCE_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPoint.AtReference",
        label: "Work Point at Reference",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPR",
        primary_word: "POINTATREF",
        aliases: &["WPREF"],
        syntax: "POINTATREF (point) [Associative|Grounded]",
        prompt: "Select reference point or vertex",
        options: &["Associative", "Grounded"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: REF_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_at_reference,
    scalars: wire::ref_scalars,
    apply_edit: wire::edit_at_reference,
};

fn hydrate_coordinates(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let params = doc.parameters();
    let PartFeatureDefinition::Point(coords) = def else {
        return InitialPanelValues::new();
    };
    let [x, y, z] = coords.map(|c| c.resolve(params).unwrap_or(0.0));
    panel_map([
        ("x", expr_val(x, "cm")),
        ("y", expr_val(y, "cm")),
        ("z", expr_val(z, "cm")),
        ("frame", PanelValue::Choice("ModelOrigin".into())),
    ])
}

fn hydrate_at_reference(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::PointAtReference(r) = def else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("reference", sel_val(vec![format_point_ref(*r)])),
        ("mode", PanelValue::Choice("Associative".into())),
    ])
}
