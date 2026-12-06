// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specifications for `WorkAxis.Line` and `WorkAxis.ThroughPoints`.

use crate::feature::{work_axis::WorkAxisLine, work_geometry::WorkAxisPoints};
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_WORK_AXES_CREATE, "Create a Work Axis"),
    WireEndpoint::host_query(METHOD_WORK_AXES_LIST, "List Work Axes"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Work Axis feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Work Axis feature"),
];

const LINE_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "origin_x",
        label: "Origin X",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Quantity {
        id: "origin_y",
        label: "Origin Y",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Quantity {
        id: "origin_z",
        label: "Origin Z",
        dimension: Dimension::Length,
        default_expr: "0 cm",
    },
    FieldBlueprint::Choice {
        id: "axis_direction",
        label: "Direction",
        options: &["X", "Y", "Z", "Custom"],
        default_selected: "Z",
        radio: false,
    },
];

const THROUGH_POINTS_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "points",
        label: "Two Points",
        kind: SelectorKind::Vertex,
        min_count: 1,
        max_count: Some(2),
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Forward", "Flip"],
        default_selected: "Forward",
        radio: true,
    },
];

const LINE_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_axis_line",
    title: "Work Axis by Line",
    collapsed: false,
    fields: LINE_FIELDS,
}];

const POINTS_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_axis_points",
    title: "Work Axis through Two Points",
    collapsed: false,
    fields: THROUGH_POINTS_FIELDS,
}];

pub(crate) const LINE_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkAxis.Line",
        label: "Work Axis Line",
        tab: "3D Model",
        category: "Work Features",
        alias: "WA",
        primary_word: "WORKAXIS",
        aliases: &["AXIS", "WALINE"],
        syntax: "WORKAXIS <origin> [X|Y|Z|Custom]",
        prompt: "Enter work axis origin or direction",
        options: &["X", "Y", "Z", "Custom"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: LINE_SEC,
    primary_quantity_id: Some("origin_x"),
};

pub(crate) const THROUGH_POINTS_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkAxis.ThroughPoints",
        label: "Work Axis through Two Points",
        tab: "3D Model",
        category: "Work Features",
        alias: "WA2",
        primary_word: "AXIS2P",
        aliases: &["WA2P"],
        syntax: "AXIS2P (p1) (p2) [Forward|Flip]",
        prompt: "Select two distinct work points",
        options: &["Forward", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: POINTS_SEC,
    primary_quantity_id: None,
};

pub(crate) fn hydrate_line(def: &WorkAxisLine) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    let o = def.origin();
    values.insert(
        "origin_x".into(),
        PanelValue::Expression(format!("{:.4} cm", o[0])),
    );
    values.insert(
        "origin_y".into(),
        PanelValue::Expression(format!("{:.4} cm", o[1])),
    );
    values.insert(
        "origin_z".into(),
        PanelValue::Expression(format!("{:.4} cm", o[2])),
    );
    values
}

pub(crate) fn hydrate_through_points(def: &WorkAxisPoints) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    values.insert(
        "points".into(),
        PanelValue::Selection(vec![
            format!("{:?}", def.first),
            format!("{:?}", def.second),
        ]),
    );
    values
}
