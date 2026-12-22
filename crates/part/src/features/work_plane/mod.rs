// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specifications for `WorkPlane.Offset` and all 6 datum plane constructors.

pub(super) mod origin_frame;
pub(crate) mod wire;
pub(crate) mod wire_edit;

use crate::document::PartDocument;
use crate::{
    feature::part::PartFeatureDefinition,
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::dto::{format_axis_ref, format_plane_ref, format_point_ref},
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_WORK_PLANES_CREATE, "Create a Work Plane"),
    WireEndpoint::host_command(METHOD_WORK_PLANES_REDEFINE, "Redefine a Work Plane"),
    WireEndpoint::host_query(METHOD_WORK_PLANES_LIST, "List Work Planes"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Work Plane feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Work Plane feature"),
];

const OFFSET_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "base_plane",
        label: "Base Plane / Face",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Offset Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Positive", "Flip"],
        default_selected: "Positive",
        radio: true,
    },
];

const PARALLEL_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "base_plane",
        label: "Base Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "point",
        label: "Through Point",
        kind: SelectorKind::Vertex,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "orientation",
        label: "Orientation",
        options: &["Parallel", "Flip"],
        default_selected: "Parallel",
        radio: true,
    },
];

const THREE_POINTS_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "points",
        label: "Three Points",
        kind: SelectorKind::Vertex,
        min_count: 3,
        max_count: Some(3),
    },
    FieldBlueprint::Choice {
        id: "normal",
        label: "Normal",
        options: &["RightHanded", "Flip"],
        default_selected: "RightHanded",
        radio: true,
    },
];

const LINE_POINT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "axis",
        label: "Line / Axis",
        kind: SelectorKind::Axis,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "point",
        label: "Point",
        kind: SelectorKind::Vertex,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "normal",
        label: "Normal",
        options: &["Default", "Flip"],
        default_selected: "Default",
        radio: true,
    },
];

const ANGLE_AXIS_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "axis",
        label: "Axis",
        kind: SelectorKind::Axis,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "base_plane",
        label: "Reference Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "45 deg",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["CounterClockwise", "Clockwise"],
        default_selected: "CounterClockwise",
        radio: true,
    },
];

const TWO_AXES_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "axes",
        label: "Two Axes",
        kind: SelectorKind::Axis,
        min_count: 2,
        max_count: Some(2),
    },
    FieldBlueprint::Choice {
        id: "normal",
        label: "Normal",
        options: &["RightHanded", "Flip"],
        default_selected: "RightHanded",
        radio: true,
    },
];

const OFFSET_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_offset",
    title: "Offset from Plane",
    collapsed: false,
    fields: OFFSET_FIELDS,
}];

const PARALLEL_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_parallel",
    title: "Parallel Through Point",
    collapsed: false,
    fields: PARALLEL_FIELDS,
}];

const THREE_PT_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_three_points",
    title: "Three Points",
    collapsed: false,
    fields: THREE_POINTS_FIELDS,
}];

const LINE_PT_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_line_point",
    title: "Line and Point",
    collapsed: false,
    fields: LINE_POINT_FIELDS,
}];

const NORMAL_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_normal_axis",
    title: "Normal to Axis Through Point",
    collapsed: false,
    fields: LINE_POINT_FIELDS,
}];

const ANGLE_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_angle_axis",
    title: "Angle About Axis",
    collapsed: false,
    fields: ANGLE_AXIS_FIELDS,
}];

const TWO_AXES_SEC: &[SectionBlueprint] = &[SectionBlueprint {
    id: "work_plane_two_axes",
    title: "Through Two Coplanar Axes",
    collapsed: false,
    fields: TWO_AXES_FIELDS,
}];

pub(crate) const OFFSET_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.Offset",
        label: "Offset from Plane",
        tab: "3D Model",
        category: "Work Features",
        alias: "WP",
        primary_word: "WORKPLANE",
        aliases: &["PLANE", "WPOFFSET"],
        syntax: "WORKPLANE (plane) <distance> [Positive|Flip]",
        prompt: "Select base plane and enter offset distance",
        options: &["Positive", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: OFFSET_SEC,
    primary_quantity_id: Some("distance"),
    require_positive_primary: false,
    hydrate_edit: hydrate_offset,
    scalars: wire::offset_scalars,
    apply_edit: wire::edit_offset,
};

pub(crate) const PARALLEL_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.ParallelThroughPoint",
        label: "Parallel to Plane through Point",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPP",
        primary_word: "PLANEPARALLEL",
        aliases: &["WPPARALLEL"],
        syntax: "PLANEPARALLEL (plane) (point) [Parallel|Flip]",
        prompt: "Select base plane and through point",
        options: &["Parallel", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: PARALLEL_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_parallel,
    scalars: wire::ref_plane_scalars,
    apply_edit: wire::edit_parallel,
};

pub(crate) const THREE_POINTS_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.ThroughThreePoints",
        label: "Plane through Three Points",
        tab: "3D Model",
        category: "Work Features",
        alias: "WP3",
        primary_word: "PLANE3P",
        aliases: &["WP3P"],
        syntax: "PLANE3P (p1) (p2) (p3) [RightHanded|Flip]",
        prompt: "Select three non-collinear points",
        options: &["RightHanded", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 3,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: THREE_PT_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_three_points,
    scalars: wire::ref_plane_scalars,
    apply_edit: wire::edit_three_points,
};

pub(crate) const LINE_POINT_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.LineThroughPoint",
        label: "Plane through Line and Point",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPL",
        primary_word: "PLANELINEPT",
        aliases: &["WPLINEPT"],
        syntax: "PLANELINEPT (axis) (point) [Default|Flip]",
        prompt: "Select axis and off-axis point",
        options: &["Default", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: LINE_PT_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_line_point,
    scalars: wire::ref_plane_scalars,
    apply_edit: wire::edit_line_point,
};

pub(crate) const NORMAL_AXIS_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.NormalToAxis",
        label: "Normal to Axis through Point",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPN",
        primary_word: "NORMALPLANE",
        aliases: &["WPNORMAL"],
        syntax: "NORMALPLANE (axis) (point) [Default|Flip]",
        prompt: "Select normal axis and through point",
        options: &["Default", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: NORMAL_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_line_point,
    scalars: wire::ref_plane_scalars,
    apply_edit: wire::edit_normal_axis,
};

pub(crate) const ANGLE_AXIS_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.AtAngleAboutAxis",
        label: "Angle to Plane around Edge",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPA",
        primary_word: "PLANEANGLE",
        aliases: &["WPANGLE"],
        syntax: "PLANEANGLE (axis) (plane) <angle> [CounterClockwise|Clockwise]",
        prompt: "Select axis, reference plane, and angle",
        options: &["CounterClockwise", "Clockwise"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: ANGLE_SEC,
    primary_quantity_id: Some("angle"),
    require_positive_primary: false,
    hydrate_edit: hydrate_angle_axis,
    scalars: wire::angle_scalars,
    apply_edit: wire::edit_angle_axis,
};

pub(crate) const TWO_AXES_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.ThroughTwoAxes",
        label: "Plane through Two Coplanar Edges",
        tab: "3D Model",
        category: "Work Features",
        alias: "WP2",
        primary_word: "PLANE2AXES",
        aliases: &["WP2AXES"],
        syntax: "PLANE2AXES (axis1) (axis2) [RightHanded|Flip]",
        prompt: "Select two coplanar axes",
        options: &["RightHanded", "Flip"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: TWO_AXES_SEC,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_two_axes,
    scalars: wire::ref_plane_scalars,
    apply_edit: wire::edit_two_axes,
};

fn hydrate_offset(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let params = doc.parameters();
    let PartFeatureDefinition::Offset { base, distance } = def else {
        return InitialPanelValues::new();
    };
    let d = distance.resolve(params).unwrap_or(1.0);
    panel_map([
        ("base_plane", sel_val(vec![format_plane_ref(base)])),
        ("distance", expr_val(d, "cm")),
        ("direction", PanelValue::Choice("Positive".into())),
    ])
}

fn hydrate_parallel(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::ParallelThroughPoint(d) = def else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("base_plane", sel_val(vec![format_plane_ref(&d.base)])),
        ("point", sel_val(vec![format_point_ref(d.point)])),
        ("orientation", PanelValue::Choice("Parallel".into())),
    ])
}

fn hydrate_three_points(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::ThroughThreePoints(pts) = def else {
        return InitialPanelValues::new();
    };
    let tokens = pts.iter().copied().map(format_point_ref).collect();
    panel_map([
        ("points", sel_val(tokens)),
        ("normal", PanelValue::Choice("RightHanded".into())),
    ])
}

fn hydrate_line_point(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::LineThroughPoint(d) | PartFeatureDefinition::NormalToAxis(d)) = def
    else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("axis", sel_val(vec![format_axis_ref(d.line)])),
        ("point", sel_val(vec![format_point_ref(d.point)])),
        ("normal", PanelValue::Choice("Default".into())),
    ])
}

fn hydrate_angle_axis(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let params = doc.parameters();
    let PartFeatureDefinition::AtAngleAboutAxis(d) = def else {
        return InitialPanelValues::new();
    };
    let deg = d.angle.resolve(params).unwrap_or(0.0).to_degrees();
    panel_map([
        ("axis", sel_val(vec![format_axis_ref(d.line)])),
        ("base_plane", sel_val(vec![format_plane_ref(&d.base)])),
        ("angle", expr_val(deg, "deg")),
        ("direction", PanelValue::Choice("CounterClockwise".into())),
    ])
}

fn hydrate_two_axes(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::ThroughTwoAxes(axes) = def else {
        return InitialPanelValues::new();
    };
    let tokens = axes.iter().copied().map(format_axis_ref).collect();
    panel_map([
        ("axes", sel_val(tokens)),
        ("normal", PanelValue::Choice("RightHanded".into())),
    ])
}
