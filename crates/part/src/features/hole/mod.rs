// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.Hole` (alias `"H"`, shortcut `"Shift+H"`).

use crate::feature::hole::{HoleDefinition, HoleExtent};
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Hole feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Hole feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Hole feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "placement",
        label: "Placement Face",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "diameter",
        label: "Diameter",
        dimension: Dimension::Length,
        default_expr: "6 mm",
    },
    FieldBlueprint::Choice {
        id: "termination",
        label: "Termination",
        options: &["ThroughAll", "Distance", "ToSurface"],
        default_selected: "ThroughAll",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "depth",
        label: "Depth",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Choice {
        id: "seat",
        label: "Seat",
        options: &["None", "Counterbore", "Countersink", "Spotface"],
        default_selected: "None",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "hole",
    title: "Hole Geometry",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Hole",
        label: "Hole",
        tab: "3D Model",
        category: "Modify",
        alias: "H",
        primary_word: "HOLE",
        aliases: &[],
        syntax: "HOLE (face) <diameter> [ThroughAll|Distance|ToSurface]",
        prompt: "Select placement face and enter hole diameter",
        options: &["ThroughAll", "Distance", "ToSurface"],
        default_chord: Some("Shift+H"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("diameter"),
};

/// Hydrate initial Browser Edit panel values from an authored [`HoleDefinition`].
pub(crate) fn hydrate_edit(def: &HoleDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let r = def.recipe();
    let diameter = r.diameter.resolve(params).unwrap_or(0.6);
    let (term, depth) = match &r.extent {
        HoleExtent::ThroughAll => ("ThroughAll", 1.0),
        HoleExtent::Distance(d) => ("Distance", d.resolve(params).unwrap_or(1.0)),
        HoleExtent::ToSurface(_) => ("ToSurface", 1.0),
    };
    panel_map([
        (
            "placement",
            sel_val(vec![format!("face:body:{}", def.body_source().0)]),
        ),
        ("diameter", expr_val(diameter, "cm")),
        ("termination", PanelValue::Choice(term.into())),
        ("depth", expr_val(depth, "cm")),
    ])
}
