// SPDX-License-Identifier: GPL-2.0-only
//! Extra Assembly slice specs kept separate to hold `slices/mod.rs` under 500 lines.

use super::{
    TRANSFORM_SECTIONS,
    spec::{AssemblySliceMeta, AssemblySliceSpec},
};
use oblikovati_api::{types::SMALL_ICON_BUTTON, wire::METHOD_ASSEMBLY_TRANSFORM};
use oblikovati_command_core::WireEndpoint;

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
