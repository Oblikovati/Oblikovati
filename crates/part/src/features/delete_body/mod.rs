// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.DeleteBody` (alias `"DB"`).

use crate::feature::part::DeleteBodyDefinition;
use crate::features::spec::{
    FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{METHOD_BODY_DELETE, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_BODY_DELETE, "Delete a solid body"),
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Delete Body feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Delete Body feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Delete Body feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "bodies",
        label: "Body",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "scope",
        label: "Scope",
        options: &["SingleBody", "KeepConsumed"],
        default_selected: "SingleBody",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "delete_body",
    title: "Delete Body",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.DeleteBody",
        label: "Delete Body",
        tab: "3D Model",
        category: "Modify",
        alias: "DB",
        primary_word: "DELETEBODY",
        aliases: &["DELBODY"],
        syntax: "DELETEBODY (body) [SingleBody|KeepConsumed]",
        prompt: "Select solid body to delete",
        options: &["SingleBody", "KeepConsumed"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
};

/// Hydrate initial Browser Edit panel values from an authored [`DeleteBodyDefinition`].
pub(crate) fn hydrate_edit(def: &DeleteBodyDefinition) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    values.insert(
        "bodies".into(),
        PanelValue::Selection(vec![format!("body:{}", def.source().0)]),
    );
    values
}
