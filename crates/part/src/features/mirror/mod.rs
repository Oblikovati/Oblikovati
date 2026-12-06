// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Pattern.Mirror` (alias `"MIR"`).

use crate::feature::mirror::{MirrorDefinition, MirrorMode, MirrorSolidOperation};
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint, panel_map,
    sel_val,
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Mirror feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Mirror feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Mirror feature"),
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
        id: "mirror_plane",
        label: "Mirror Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mirror Mode",
        options: &["Features", "Solid"],
        default_selected: "Solid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Solid Output",
        options: &["NewSolid", "Join"],
        default_selected: "NewSolid",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mirror",
    title: "Mirror",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Mirror",
        label: "Mirror",
        tab: "3D Model",
        category: "Pattern",
        alias: "MIR",
        primary_word: "MIRRORBODY",
        aliases: &["MIRROR"],
        syntax: "MIRRORBODY (body) (plane) [Features|Solid] [NewSolid|Join]",
        prompt: "Select solid or features and mirror plane",
        options: &["Features", "Solid", "NewSolid", "Join"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
};

/// Hydrate initial Browser Edit panel values from an authored [`MirrorDefinition`].
pub(crate) fn hydrate_edit(def: &MirrorDefinition) -> InitialPanelValues {
    let r = def.recipe();
    let sources = if r.sources.is_empty() {
        vec![format!(
            "body:{}",
            def.solid_body_source().map_or(0, |id| id.0)
        )]
    } else {
        r.sources
            .iter()
            .map(|id| format!("feature:{}", id.0))
            .collect()
    };
    let mode = match r.mode {
        MirrorMode::Features => "Features",
        MirrorMode::Solid => "Solid",
    };
    let op = match r.solid_operation {
        MirrorSolidOperation::NewSolid => "NewSolid",
        MirrorSolidOperation::Join => "Join",
    };
    panel_map([
        ("sources", sel_val(sources)),
        ("mode", PanelValue::Choice(mode.into())),
        ("operation", PanelValue::Choice(op.into())),
    ])
}
