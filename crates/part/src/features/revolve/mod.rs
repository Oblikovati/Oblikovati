// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Create.Revolve` (alias `"R"`, shortcut `"Shift+R"`).

use crate::feature::sketch_revolve::SketchRevolveDefinition;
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Revolve feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Revolve feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Revolve feature"),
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
        id: "axis",
        label: "Axis",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "360 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_selected: "NewBody",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "surface",
        label: "Surface Output",
        default_checked: false,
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
        command_id: "Create.Revolve",
        label: "Revolve",
        tab: "3D Model",
        category: "Create",
        alias: "R",
        primary_word: "REVOLVE",
        aliases: &["REV"],
        syntax: "REVOLVE (profile) (axis) <angle> [Full|Join|Cut|Surface]",
        prompt: "Select profile, axis, and revolution angle",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_chord: Some("Shift+R"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
};

/// Hydrate initial Browser Edit panel values from an authored [`SketchRevolveDefinition`].
pub(crate) fn hydrate_edit(
    def: &SketchRevolveDefinition,
    params: &ParameterSheet,
) -> InitialPanelValues {
    let deg = if def.is_full() {
        360.0
    } else {
        def.angle().resolve(params).unwrap_or(0.0).to_degrees()
    };
    panel_map([
        (
            "profile",
            sel_val(vec![format!("sketch:{}", def.sketch().0)]),
        ),
        ("angle", expr_val(deg, "deg")),
        ("surface", PanelValue::Toggle(def.is_surface())),
    ])
}
