// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.Chamfer` (alias `"CF"`).

use crate::feature::chamfer::ChamferDefinition;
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Chamfer feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Chamfer feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Chamfer feature"),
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
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mode",
        options: &["EqualDistance", "TwoDistances", "DistanceAndAngle"],
        default_selected: "EqualDistance",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "chamfer",
    title: "Chamfer",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Chamfer",
        label: "Chamfer",
        tab: "3D Model",
        category: "Modify",
        alias: "CF",
        primary_word: "CHAMFEREDGE",
        aliases: &["CHAMFER"],
        syntax: "CHAMFEREDGE (edges) <distance> [EqualDistance|TwoDistances|DistanceAndAngle]",
        prompt: "Select solid edges and enter chamfer distance",
        options: &["EqualDistance", "TwoDistances", "DistanceAndAngle"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
};

/// Hydrate initial Browser Edit panel values from an authored [`ChamferDefinition`].
pub(crate) fn hydrate_edit(def: &ChamferDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    let dist = def.distance().resolve(params).unwrap_or(0.2);
    let edges = (0..def.edges().len())
        .map(|i| format!("edge:{i}"))
        .collect();
    values.insert("edges".into(), PanelValue::Selection(edges));
    values.insert(
        "distance".into(),
        PanelValue::Expression(format!("{dist:.4} cm")),
    );
    values
}
