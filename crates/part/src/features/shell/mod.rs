// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` specification for `Modify.Shell` (alias `"SH"`).

use crate::feature::shell::{ShellDefinition, ShellDirection};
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Shell feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Shell feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Shell feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "remove_faces",
        label: "Remove Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "thickness",
        label: "Thickness",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Inside", "Outside", "Both"],
        default_selected: "Inside",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "shell",
    title: "Shell",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Shell",
        label: "Shell",
        tab: "3D Model",
        category: "Modify",
        alias: "SH",
        primary_word: "SHELL",
        aliases: &[],
        syntax: "SHELL (faces) <thickness> [Inside|Outside|Both]",
        prompt: "Select faces to remove and enter wall thickness",
        options: &["Inside", "Outside", "Both"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("thickness"),
};

/// Hydrate initial Browser Edit panel values from an authored [`ShellDefinition`].
pub(crate) fn hydrate_edit(def: &ShellDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let mut values = InitialPanelValues::new();
    let recipe = def.recipe();
    let thickness = def.resolved_thickness(params).unwrap_or(0.2);
    let dir = match recipe.direction {
        ShellDirection::Inside => "Inside",
        ShellDirection::Outside => "Outside",
        ShellDirection::Both => "Both",
    };
    let faces = (0..def.openings().len().max(1))
        .map(|i| format!("face:{i}"))
        .collect();
    values.insert("remove_faces".into(), PanelValue::Selection(faces));
    values.insert(
        "thickness".into(),
        PanelValue::Expression(format!("{thickness:.4} cm")),
    );
    values.insert("direction".into(), PanelValue::Choice(dir.into()));
    values
}
