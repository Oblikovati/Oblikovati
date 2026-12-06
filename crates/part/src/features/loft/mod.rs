// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Create.Loft` (alias `"LOFT"`, wire `KIND_LOFT`).

use crate::feature::sketch_loft::{SketchLoftDefinition, SketchLoftOutput};
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint, panel_map,
    sel_val,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Loft feature (KIND_LOFT)"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Loft feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Loft feature"),
];

const SECTION_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sections",
        label: "Sections",
        kind: SelectorKind::Profile,
        min_count: 2,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "centerline",
        label: "Centerline",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: Some(1),
    },
];

const CONDITION_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "placed_position",
        label: "Placed Section Position",
        dimension: Dimension::Unitless,
        default_expr: "0.5",
    },
    FieldBlueprint::Quantity {
        id: "takeoff_weight",
        label: "Takeoff Weight",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
    FieldBlueprint::Choice {
        id: "output",
        label: "Output",
        options: &["Solid", "Surface"],
        default_selected: "Solid",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "curves",
        title: "Curves",
        collapsed: false,
        fields: SECTION_FIELDS,
    },
    SectionBlueprint {
        id: "conditions",
        title: "Conditions",
        collapsed: false,
        fields: CONDITION_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Loft",
        label: "Loft",
        tab: "3D Model",
        category: "Create",
        alias: "LOFT",
        primary_word: "LOFT",
        aliases: &[],
        syntax: "LOFT (section1) (section2) [Solid|Surface]",
        prompt: "Select two or more loft sections",
        options: &["Solid", "Surface"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("takeoff_weight"),
};

/// Hydrate initial Browser Edit panel values from an authored [`SketchLoftDefinition`].
pub(crate) fn hydrate_edit(def: &SketchLoftDefinition) -> InitialPanelValues {
    let r = def.recipe();
    let picks = r
        .sections
        .iter()
        .map(|s| format!("sketch:{}:circle:{}", s.sketch.0, s.circle.0))
        .collect();
    let output = match r.output {
        SketchLoftOutput::Solid => "Solid",
        SketchLoftOutput::Surface => "Surface",
    };
    let pos = r.placed.map_or(0.5, |p| p.position);
    let weight = r.takeoff.map_or(1.0, |t| t.weight);
    panel_map([
        ("sections", sel_val(picks)),
        ("output", PanelValue::Choice(output.into())),
        (
            "placed_position",
            PanelValue::Expression(format!("{pos:.4}")),
        ),
        (
            "takeoff_weight",
            PanelValue::Expression(format!("{weight:.4}")),
        ),
    ])
}
