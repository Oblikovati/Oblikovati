// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specifications for `WorkPoint.Coordinates` and `WorkPoint.AtReference`.

pub(super) mod attached;
pub(crate) mod general;
pub(crate) mod linked;
#[cfg(test)]
mod meeting_tests;
mod panel;
pub(crate) mod wire;

use crate::document::PartDocument;
use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        datum_refs::selector_values,
        field::picks,
        panel_values::length_value,
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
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
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_WORK_POINTS_CREATE, "Create a Work Point"),
    WireEndpoint::host_query(METHOD_WORK_POINTS_LIST, "List Work Points"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Work Point feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Work Point feature"),
];

/// The coordinates start at the vertex, or at the origin without one. The point is grounded: it does
/// not follow the vertex later.
const START_FIELD: &str = "start";

const COORD_FIELDS: &[FieldBlueprint] = &[
    picks(
        START_FIELD,
        "Move to Vertex",
        SelectorKind::Vertex,
        0,
        Some(1),
    ),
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
];

const REF_FIELDS: &[FieldBlueprint] = &[
    picks(
        "reference",
        "Point or Vertex",
        SelectorKind::Vertex,
        0,
        Some(1),
    ),
    // Two edges or more give the center of their length.
    picks("edge", "Edges", SelectorKind::Edge, 0, None),
    picks("face", "Face", SelectorKind::Face, 0, Some(1)),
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
        label: "Grounded Work Point",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPT",
        primary_word: "WORKPOINT",
        aliases: &["WPOINT", "WPCOORD"],
        syntax: "WORKPOINT <x,y,z>",
        prompt: "Select a vertex, drag the triad, or enter the coordinates of the work point",
        options: &[],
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
    panel_request: panel::coordinates,
    selects_result: false,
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
        syntax: "POINTATREF (point)",
        prompt: "Select a point or a vertex, one edge or a loop of edges, or a face such as a sphere or torus",
        options: &[],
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
    panel_request: panel::at_reference,
    selects_result: false,
};

fn hydrate_coordinates(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Point(coords) = def else {
        return InitialPanelValues::new();
    };
    let [x, y, z] = coords.each_ref().map(|length| length_value(length, doc));
    panel_map([("x", x), ("y", y), ("z", z)])
}

fn hydrate_at_reference(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::PointAtReference(r) = def else {
        return selector_values(linked::described(def).1);
    };
    panel_map([("reference", sel_val(vec![format_point_ref(*r)]))])
}
