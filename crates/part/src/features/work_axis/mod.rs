// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specifications for `WorkAxis.Line` and `WorkAxis.ThroughPoints`.

mod panel;
pub(crate) mod wire;

use crate::document::PartDocument;
use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        PartFeatureKind,
        panel_input::PanelRequestFn,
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
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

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
    FieldBlueprint::Quantity {
        id: "direction_x",
        label: "Custom Direction X",
        dimension: Dimension::Unitless,
        default_expr: "0",
    },
    FieldBlueprint::Quantity {
        id: "direction_y",
        label: "Custom Direction Y",
        dimension: Dimension::Unitless,
        default_expr: "0",
    },
    FieldBlueprint::Quantity {
        id: "direction_z",
        label: "Custom Direction Z",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
];

const THROUGH_POINTS_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "points",
        label: "Two Points",
        kind: SelectorKind::Vertex,
        min_count: 2,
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
    require_positive_primary: false,
    hydrate_edit: hydrate_line,
    scalars: wire::line_scalars,
    apply_edit: wire::edit_line,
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
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: POINTS_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_through_points,
    scalars: wire::points_scalars,
    apply_edit: wire::edit_through_points,
};

fn axis_direction_label(dir: [f64; 3]) -> &'static str {
    let tol = oblikovati_foundation::ANGULAR_TOLERANCE_RAD;
    if (dir[0] - 1.0).abs() < tol && dir[1].abs() < tol && dir[2].abs() < tol {
        return "X";
    }
    if dir[0].abs() < tol && (dir[1] - 1.0).abs() < tol && dir[2].abs() < tol {
        return "Y";
    }
    if dir[0].abs() < tol && dir[1].abs() < tol && (dir[2] - 1.0).abs() < tol {
        return "Z";
    }
    "Custom"
}

fn hydrate_line(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Axis(d) = def else {
        return InitialPanelValues::new();
    };
    let o = d.origin();
    let dir = axis_direction_label(d.direction());
    panel_map([
        ("origin_x", expr_val(o[0], "cm")),
        ("origin_y", expr_val(o[1], "cm")),
        ("origin_z", expr_val(o[2], "cm")),
        ("axis_direction", PanelValue::Choice(dir.into())),
        ("direction_x", expr_val(d.direction()[0], "")),
        ("direction_y", expr_val(d.direction()[1], "")),
        ("direction_z", expr_val(d.direction()[2], "")),
    ])
}

fn hydrate_through_points(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::AxisThroughPoints(d) = def else {
        return InitialPanelValues::new();
    };
    let pts = vec![format_point_ref(d.first), format_point_ref(d.second)];
    panel_map([
        ("points", sel_val(pts)),
        ("direction", PanelValue::Choice("Forward".into())),
    ])
}

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::WorkAxisLine => panel::line,
        PartFeatureKind::WorkAxisThroughPoints => panel::through_points,
        _ => return None,
    })
}
