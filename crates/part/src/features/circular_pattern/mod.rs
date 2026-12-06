// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Pattern.Circular` (alias `"CPAT"`).

use crate::feature::circular_pattern::{CircularPatternDefinition, CircularPatternSpacing};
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Circular Pattern feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Circular Pattern feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Circular Pattern feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "axis",
        label: "Rotation Axis",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "count",
        label: "Placement Count",
        dimension: Dimension::Unitless,
        default_expr: "6",
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Placement Angle",
        dimension: Dimension::Angle,
        default_expr: "360 deg",
    },
    FieldBlueprint::Choice {
        id: "spacing",
        label: "Spacing",
        options: &["Sweep", "Between", "Fitted"],
        default_selected: "Sweep",
        radio: false,
    },
    FieldBlueprint::Toggle {
        id: "mid_plane",
        label: "Mid-Plane",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "circular_pattern",
    title: "Circular Pattern",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Circular",
        label: "Circular Pattern",
        tab: "3D Model",
        category: "Pattern",
        alias: "CPAT",
        primary_word: "CIRCLEPATTERN",
        aliases: &["CIRCULARPATTERN"],
        syntax: "CIRCLEPATTERN (feature) (axis) <count> <angle> [Sweep|Between|Fitted]",
        prompt: "Select feature, axis, count, and sweep angle",
        options: &["Sweep", "Between", "Fitted"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
};

/// Hydrate initial Browser Edit panel values from an authored [`CircularPatternDefinition`].
pub(crate) fn hydrate_edit(
    def: &CircularPatternDefinition,
    params: &ParameterSheet,
) -> InitialPanelValues {
    let r = def.recipe();
    let sources = r
        .sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect();
    let angle = r
        .angle
        .resolve(params)
        .unwrap_or(std::f64::consts::TAU)
        .to_degrees();
    let spacing = match r.spacing {
        CircularPatternSpacing::Sweep => "Sweep",
        CircularPatternSpacing::Between => "Between",
        CircularPatternSpacing::Fitted => "Fitted",
    };
    panel_map([
        ("sources", sel_val(sources)),
        ("count", PanelValue::Expression(r.count.to_string())),
        ("angle", expr_val(angle, "deg")),
        ("spacing", PanelValue::Choice(spacing.into())),
        ("mid_plane", PanelValue::Toggle(r.mid_plane)),
    ])
}
