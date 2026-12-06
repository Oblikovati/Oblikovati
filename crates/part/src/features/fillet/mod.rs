// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.Fillet` (alias `"F"`, shortcut `"Shift+F"`).

use crate::feature::fillet::FilletDefinition;
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Fillet feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Fillet feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Fillet feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "edges",
        label: "Edges",
        kind: SelectorKind::Edge,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "radius",
        label: "Radius",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "continuity",
        label: "Continuity",
        options: &["Tangent", "SmoothG2", "Inverted"],
        default_selected: "Tangent",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fillet",
    title: "Constant Fillet",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Fillet",
        label: "Fillet",
        tab: "3D Model",
        category: "Modify",
        alias: "F",
        primary_word: "FILLETEDGE",
        aliases: &["FILLET"],
        syntax: "FILLETEDGE (edges) <radius> [Tangent|SmoothG2|Inverted]",
        prompt: "Select solid edges and enter fillet radius",
        options: &["Tangent", "SmoothG2", "Inverted"],
        default_chord: Some("Shift+F"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("radius"),
};

/// Hydrate initial Browser Edit panel values from an authored [`FilletDefinition`].
pub(crate) fn hydrate_edit(def: &FilletDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    let radius = def.radius().resolve(params).unwrap_or(0.2);
    let edges = (0..def.edges().len())
        .map(|i| format!("edge:{i}"))
        .collect();
    values.insert("edges".into(), PanelValue::Selection(edges));
    values.insert(
        "radius".into(),
        PanelValue::Expression(format!("{radius:.4} cm")),
    );
    values
}
