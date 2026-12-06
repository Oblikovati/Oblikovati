// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Create.Extrude` (alias `"E"`, shortcut `"Shift+E"`).

use crate::feature::sketch_prism::SketchPrismDefinition;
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add an Extrude feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit an Extrude feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect an Extrude feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profiles",
        label: "Profiles",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Toggle {
        id: "multi_profile",
        label: "Multi-Profile Solid",
        default_checked: false,
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "extent",
        label: "Extent",
        options: &["Distance", "ThroughAll", "ToNext", "ToFace", "Symmetric"],
        default_selected: "Distance",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper Angle",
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
    FieldBlueprint::Toggle {
        id: "apply_next",
        label: "Apply & Continue",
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
        command_id: "Create.Extrude",
        label: "Extrude",
        tab: "3D Model",
        category: "Create",
        alias: "E",
        primary_word: "EXTRUDE",
        aliases: &["EXT"],
        syntax: "EXTRUDE (profile) <distance> [Join|Cut|Intersect|NewBody]",
        prompt: "Select profile and enter extrusion distance",
        options: &["Join", "Cut", "Intersect", "NewBody", "Symmetric"],
        default_chord: Some("Shift+E"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
};

/// Hydrate initial Browser Edit panel values from an authored [`SketchPrismDefinition`].
pub(crate) fn hydrate_edit(
    def: &SketchPrismDefinition,
    params: &ParameterSheet,
) -> InitialPanelValues {
    let depth = def.displacement()[2].resolve(params).unwrap_or(1.0);
    let taper = def
        .taper()
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees();
    panel_map([
        (
            "profiles",
            sel_val(vec![format!("sketch:{}", def.sketch().0)]),
        ),
        (
            "multi_profile",
            PanelValue::Toggle(!def.additional_outputs().is_empty()),
        ),
        ("distance", expr_val(depth, "cm")),
        ("taper", expr_val(taper, "deg")),
    ])
}
