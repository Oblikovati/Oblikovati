// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Pattern.Rectangular` (alias `"RPAT"`).

use crate::feature::rectangular_pattern::RectangularPatternDefinition;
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

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Rectangular Pattern feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Rectangular Pattern feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Rectangular Pattern feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "count1",
        label: "Direction 1 Count",
        dimension: Dimension::Unitless,
        default_expr: "2",
    },
    FieldBlueprint::Quantity {
        id: "spacing1",
        label: "Direction 1 Spacing",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "count2",
        label: "Direction 2 Count",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
    FieldBlueprint::Quantity {
        id: "spacing2",
        label: "Direction 2 Spacing",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Choice {
        id: "spacing_mode",
        label: "Spacing",
        options: &["Spacing", "Distance", "MidPlane"],
        default_selected: "Spacing",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "rectangular_pattern",
    title: "Rectangular Pattern",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Rectangular",
        label: "Rectangular Pattern",
        tab: "3D Model",
        category: "Pattern",
        alias: "RPAT",
        primary_word: "RECTPATTERN",
        aliases: &["RECTANGULARPATTERN"],
        syntax: "RECTPATTERN (feature) <count1> <spacing1> [Spacing|Distance|MidPlane]",
        prompt: "Select feature or solid and enter pattern spacing",
        options: &["Spacing", "Distance", "MidPlane"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("spacing1"),
};

/// Hydrate initial Browser Edit panel values from an authored [`RectangularPatternDefinition`].
pub(crate) fn hydrate_edit(def: &RectangularPatternDefinition) -> InitialPanelValues {
    let r = def.recipe();
    let sources = r
        .sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect();
    let step1 = crate::vec3::norm(r.steps[0]);
    let step2 = crate::vec3::norm(r.steps[1]);
    panel_map([
        ("sources", sel_val(sources)),
        ("count1", PanelValue::Expression(r.counts[0].to_string())),
        ("spacing1", expr_val(step1, "cm")),
        ("count2", PanelValue::Expression(r.counts[1].to_string())),
        ("spacing2", expr_val(step2, "cm")),
    ])
}
