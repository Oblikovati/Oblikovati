// SPDX-License-Identifier: GPL-2.0-only
//! Declarative command-slice specs for Auxiliary, Break, Break Out, Slice, and Overlay
//! drawing view commands (#4301, #4347).

use super::spec::{DrawingSliceMeta, DrawingSliceSpec, FieldBlueprint, SectionBlueprint};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY, METHOD_DRAWING_VIEWS_ADD_BREAK,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT, METHOD_DRAWING_VIEWS_ADD_SLICE,
        METHOD_DRAWING_VIEWS_LIST,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};

const AUXILIARY_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Derived View",
    fields: &[
        FieldBlueprint::selector("parent", "Parent View", SelectorKind::AnyEntity, 1, Some(1)),
        FieldBlueprint::selector("location", "Placement", SelectorKind::AnyEntity, 1, Some(1)),
    ],
}];

const VIEW_MODIFIER_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "view_modifier",
    title: "View Region",
    fields: &[
        FieldBlueprint::selector("view", "Target View", SelectorKind::AnyEntity, 1, Some(1)),
        FieldBlueprint::selector("region", "Boundary", SelectorKind::AnyEntity, 1, Some(1)),
    ],
}];

pub(super) const AUXILIARY_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AuxiliaryView",
        label: "Auxiliary View",
        tab: "Place Views",
        category: "Create",
        alias: "AUX",
        primary_word: "AUXILIARY",
        aliases: &["AUXVIEW"],
        syntax: "AUXILIARY <parent> <edge>",
        prompt: "Select parent view edge for auxiliary projection",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_AUXILIARY, "Add auxiliary view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List auxiliary views"),
        ],
    },
    sections: AUXILIARY_VIEW_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const BREAK_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.BreakView",
        label: "Break",
        tab: "Place Views",
        category: "Modify",
        alias: "BRK",
        primary_word: "BREAKVIEW",
        aliases: &["BRKVIEW"],
        syntax: "BREAKVIEW <view> <start> <end>",
        prompt: "Select drawing view then break start and end points",
        options: &["HORIZONTAL", "VERTICAL", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_BREAK, "Add break to drawing view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List drawing views"),
        ],
    },
    sections: VIEW_MODIFIER_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const BREAK_OUT_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.BreakOutView",
        label: "Break Out",
        tab: "Place Views",
        category: "Modify",
        alias: "BKO",
        primary_word: "BREAKOUT",
        aliases: &["BKOVIEW"],
        syntax: "BREAKOUT <view> <profile>",
        prompt: "Select drawing view with closed break-out sketch",
        options: &["DEPTH", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(
                METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
                "Add break-out section to drawing view",
            ),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List drawing views"),
        ],
    },
    sections: VIEW_MODIFIER_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const SLICE_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SliceView",
        label: "Slice",
        tab: "Place Views",
        category: "Modify",
        alias: "SLC",
        primary_word: "SLICEVIEW",
        aliases: &["SLCVIEW"],
        syntax: "SLICEVIEW <view> <line>",
        prompt: "Select the view to slice",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_SLICE, "Slice drawing view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List drawing views"),
        ],
    },
    sections: VIEW_MODIFIER_SECTIONS,
    primary_quantity_id: None,
};

pub(super) const OVERLAY_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.OverlayView",
        label: "Overlay View",
        tab: "Place Views",
        category: "Modify",
        alias: "OVL",
        primary_word: "OVERLAY",
        aliases: &["OVLVIEW"],
        syntax: "OVERLAY <view> <rep>",
        prompt: "Select base view and positional representation",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[WireEndpoint::host_query(
            METHOD_DRAWING_VIEWS_LIST,
            "List drawing views for overlay",
        )],
    },
    sections: VIEW_MODIFIER_SECTIONS,
    primary_quantity_id: None,
};
