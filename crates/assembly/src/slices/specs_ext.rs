// SPDX-License-Identifier: GPL-2.0-only
//! Additional assembly command slice specifications (`Ground`, `Transform`).

use super::{
    AssemblySliceMeta, AssemblySliceSpec, OCC_SECTIONS, SMALL_ICON_BUTTON, TRANSFORM_SECTIONS,
};
use oblikovati_api::wire::{METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_TRANSFORM};
use oblikovati_command_core::WireEndpoint;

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
