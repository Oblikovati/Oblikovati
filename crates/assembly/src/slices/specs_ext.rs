// SPDX-License-Identifier: GPL-2.0-only
//! Extra Assembly slice specs kept separate to hold `slices/mod.rs` under 500 lines.

use super::{
    OCC_SECTIONS, TRANSFORM_SECTIONS,
    spec::{AssemblySliceMeta, AssemblySliceSpec, FieldBlueprint, SectionBlueprint},
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE,
        METHOD_ASSEMBLY_TRANSFORM,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};

const REPLACE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "replace",
    title: "Replace Component",
    fields: &[
        FieldBlueprint::selector("occurrence", "Occurrence", SelectorKind::Body, 1, Some(1)),
        FieldBlueprint::selector(
            "replacement",
            "Replacement",
            SelectorKind::AnyEntity,
            0,
            Some(1),
        ),
    ],
}];

pub(super) const REMOVE_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Remove",
        label: "Remove Occurrence",
        tab: "Assemble",
        category: "Component",
        alias: "AREM",
        primary_word: "REMOVE",
        aliases: &["DELOCC"],
        syntax: "REMOVE <occurrence>",
        prompt: "Select occurrence to remove from assembly",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_REMOVE,
            "Remove occurrence from assembly",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const REPLACE_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Replace",
        label: "Replace Component",
        tab: "Assemble",
        category: "Component",
        alias: "AREP",
        primary_word: "REPLACE",
        aliases: &["SWAP"],
        syntax: "REPLACE <occurrence> <component>",
        prompt: "Select occurrence to replace",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_REPLACE,
            "Replace occurrence component",
        )],
    },
    sections: REPLACE_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const GROUND_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Ground",
        label: "Ground Occurrence",
        tab: "Assemble",
        category: "Relationships",
        alias: "GND",
        primary_word: "GROUND",
        aliases: &["UNGROUND"],
        syntax: "GROUND <occurrence>",
        prompt: "Select occurrence to ground or unground",
        options: &["ON", "OFF", "DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_GROUND,
            "Toggle occurrence grounded flag",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const TRANSFORM_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Transform",
        label: "Move Component",
        tab: "Assemble",
        category: "Position",
        alias: "ATR",
        primary_word: "TRANSFORM",
        aliases: &["MOVECOMP"],
        syntax: "TRANSFORM <occurrence> <offset>",
        prompt: "Select occurrence to transform",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_TRANSFORM,
            "Update occurrence transform",
        )],
    },
    sections: TRANSFORM_SECTIONS,
    primary_quantity_id: Some("offset"),
};
