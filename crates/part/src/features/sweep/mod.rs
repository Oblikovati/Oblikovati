// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Create.Sweep` (alias `"SW"`).

use crate::feature::sketch_sweep::{SketchSweepDefinition, SketchSweepOrientation};
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint, expr_val,
    panel_map, sel_val,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Sweep feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Sweep feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Sweep feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profile",
        label: "Profile",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "path",
        label: "Path",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: None,
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "orientation",
        label: "Orientation",
        options: &["FollowPath", "Fixed"],
        default_selected: "FollowPath",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Quantity {
        id: "twist",
        label: "Twist",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_selected: "NewBody",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: INPUT_FIELDS,
    },
    SectionBlueprint {
        id: "behavior",
        title: "Behavior",
        collapsed: false,
        fields: BEHAVIOR_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Sweep",
        label: "Sweep",
        tab: "3D Model",
        category: "Create",
        alias: "SW",
        primary_word: "SWEEP",
        aliases: &[],
        syntax: "SWEEP (profile) (path) [FollowPath|Fixed] [Taper] [Twist]",
        prompt: "Select profile and sweep path",
        options: &["FollowPath", "Fixed", "NewBody", "Join", "Cut"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("twist"),
};

/// Hydrate initial Browser Edit panel values from an authored [`SketchSweepDefinition`].
pub(crate) fn hydrate_edit(
    def: &SketchSweepDefinition,
    params: &ParameterSheet,
) -> InitialPanelValues {
    let r = def.recipe();
    let taper = r
        .taper
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees();
    let twist = r
        .twist
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees();
    let orient = match r.orientation {
        SketchSweepOrientation::FollowPath => "FollowPath",
        SketchSweepOrientation::Fixed => "Fixed",
    };
    panel_map([
        (
            "profile",
            sel_val(vec![format!("sketch:{}", r.profile_sketch.0)]),
        ),
        ("orientation", PanelValue::Choice(orient.into())),
        ("taper", expr_val(taper, "deg")),
        ("twist", expr_val(twist, "deg")),
    ])
}
