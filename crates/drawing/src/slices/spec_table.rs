// SPDX-License-Identifier: GPL-2.0-only
//! Static command-slice metadata tables for Drawing vertical slices.

use super::{
    DrawingCommandKind,
    spec::{DrawingSliceMeta, DrawingSliceSpec, FieldBlueprint, SectionBlueprint},
    spec_table_views::{
        AUXILIARY_VIEW_SPEC, BREAK_OUT_VIEW_SPEC, BREAK_VIEW_SPEC, OVERLAY_VIEW_SPEC,
        SLICE_VIEW_SPEC,
    },
};
use oblikovati_api::{
    types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
    wire::{
        METHOD_DRAWING_ADD_SHEET, METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, METHOD_DRAWING_ANNOTATIONS_LIST,
        METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_SET_MODEL_REFERENCE,
        METHOD_DRAWING_STYLES_SET_STANDARD, METHOD_DRAWING_VIEWS_ADD_BASE,
        METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_DRAWING_VIEWS_DELETE, METHOD_DRAWING_VIEWS_LIST,
        METHOD_DRAWING_VIEWS_ROTATE, METHOD_DRAWING_VIEWS_SET_LABEL,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;

const ALL_SPECS: [(DrawingCommandKind, &DrawingSliceSpec); DrawingCommandKind::ALL.len()] = [
    (DrawingCommandKind::BaseView, &BASE_VIEW_SPEC),
    (DrawingCommandKind::ProjectedView, &PROJECTED_VIEW_SPEC),
    (DrawingCommandKind::SectionView, &SECTION_VIEW_SPEC),
    (DrawingCommandKind::DetailView, &DETAIL_VIEW_SPEC),
    (DrawingCommandKind::AuxiliaryView, &AUXILIARY_VIEW_SPEC),
    (DrawingCommandKind::BreakView, &BREAK_VIEW_SPEC),
    (DrawingCommandKind::BreakOutView, &BREAK_OUT_VIEW_SPEC),
    (DrawingCommandKind::SliceView, &SLICE_VIEW_SPEC),
    (DrawingCommandKind::OverlayView, &OVERLAY_VIEW_SPEC),
    (DrawingCommandKind::AddSheet, &ADD_SHEET_SPEC),
    (DrawingCommandKind::SetModelReference, &MODEL_REF_SPEC),
    (DrawingCommandKind::AddNote, &NOTE_SPEC),
    (DrawingCommandKind::AddCenterline, &CENTERLINE_SPEC),
    (DrawingCommandKind::SetStandard, &STANDARD_SPEC),
];

const _: () = {
    let mut i = 0;
    while i < ALL_SPECS.len() {
        assert!(ALL_SPECS[i].0 as usize == i);
        i += 1;
    }
};

pub(super) const fn spec_for(kind: DrawingCommandKind) -> &'static DrawingSliceSpec {
    ALL_SPECS[kind as usize].1
}

const BASE_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "base_view",
    title: "Base View",
    fields: &[
        FieldBlueprint::selector(
            "placement",
            "Sheet Location",
            SelectorKind::AnyEntity,
            1,
            Some(1),
        ),
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Front", "Top", "Right", "Iso"],
            "Front",
        ),
        FieldBlueprint::quantity("scale", "Scale", Dimension::Unitless, "1"),
    ],
}];

pub(super) const PARENT_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Derived View",
    fields: &[
        FieldBlueprint::selector("parent", "Parent View", SelectorKind::AnyEntity, 1, Some(1)),
        FieldBlueprint::selector("location", "Placement", SelectorKind::AnyEntity, 1, Some(1)),
    ],
}];

const SHEET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "sheet",
    title: "Sheet",
    fields: &[
        FieldBlueprint::text("name", "Name"),
        PAPER_SIZE_FIELD,
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Landscape", "Portrait"],
            "Landscape",
        ),
    ],
}];

const PAPER_SIZE_FIELD: FieldBlueprint =
    FieldBlueprint::choice("size", "Paper Size", &["A4", "A3", "A2", "A1", "A0"], "A3");

const MODEL_REF_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "sheet",
    title: "Sheet",
    fields: &[PAPER_SIZE_FIELD],
}];

const ANNOTATION_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "annotation",
    title: "Annotation",
    fields: &[FieldBlueprint::selector(
        "anchor",
        "Anchor Point",
        SelectorKind::AnyEntity,
        1,
        Some(1),
    )],
}];

const STANDARD_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "standard",
    title: "Drafting Standard",
    fields: &[FieldBlueprint::choice(
        "standard",
        "Standard",
        &["iso", "ansi"],
        "iso",
    )],
}];

const BASE_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.BaseView",
        label: "Base View",
        tab: "Place Views",
        category: "Create",
        alias: "BV",
        primary_word: "BASEVIEW",
        aliases: &["BASE"],
        syntax: "BASEVIEW <orientation> <scale> <point>",
        prompt: "Click on sheet to place Base View",
        options: &["FRONT", "TOP", "RIGHT", "ISO", "DONE"],
        default_chord: Some("Shift+B"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_BASE, "Add drawing base view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List drawing views"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_DELETE, "Delete drawing view"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ROTATE, "Rotate drawing view"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_SET_LABEL, "Update drawing view label"),
        ],
    },
    sections: BASE_VIEW_SECTIONS,
    primary_quantity_id: Some("scale"),
};

const PROJECTED_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.ProjectedView",
        label: "Projected View",
        tab: "Place Views",
        category: "Create",
        alias: "PV",
        primary_word: "PROJECTED",
        aliases: &["PROJVIEW"],
        syntax: "PROJECTED <parent> <point>",
        prompt: "Select parent view then placement point",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_PROJECTED, "Add projected view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List projected views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const SECTION_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SectionView",
        label: "Section View",
        tab: "Place Views",
        category: "Create",
        alias: "SEC",
        primary_word: "SECTION",
        aliases: &["SECVIEW"],
        syntax: "SECTION <parent> <cutting-line>",
        prompt: "Select parent view then cutting line",
        options: &["FULL", "DISTANCE", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_SECTION, "Add section view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List section views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const DETAIL_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.DetailView",
        label: "Detail View",
        tab: "Place Views",
        category: "Create",
        alias: "DET",
        primary_word: "DETAIL",
        aliases: &["DETVIEW"],
        syntax: "DETAIL <parent> <fence>",
        prompt: "Select parent view then detail center",
        options: &["CIRCLE", "RECT", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_DETAIL, "Add detail view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List detail views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const ADD_SHEET_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddSheet",
        label: "New Sheet",
        tab: "Place Views",
        category: "Sheets",
        alias: "SHT",
        primary_word: "NEWSHEET",
        aliases: &["ADDSHEET"],
        syntax: "NEWSHEET <size>",
        prompt: "Select paper size and press Enter",
        options: &["A4", "A3", "A2", "A1", "A0", "OK"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_ADD_SHEET, "Add drawing sheet"),
            WireEndpoint::host_query(METHOD_DRAWING_LIST_SHEETS, "List drawing sheets"),
        ],
    },
    sections: SHEET_SECTIONS,
    primary_quantity_id: None,
};

const MODEL_REF_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SetModelReference",
        label: "Set Model Reference",
        tab: "Place Views",
        category: "Create",
        alias: "DREF",
        primary_word: "MODELREF",
        aliases: &["SETMODEL"],
        syntax: "MODELREF <path>",
        prompt: "Select model reference path",
        options: &["OK"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_SET_MODEL_REFERENCE,
            "Set drawing referenced Part or Assembly",
        )],
    },
    sections: MODEL_REF_SECTIONS,
    primary_quantity_id: None,
};

const NOTE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddNote",
        label: "Text Note",
        tab: "Annotate",
        category: "Text",
        alias: "DN",
        primary_word: "NOTE",
        aliases: &["DNOTE"],
        syntax: "NOTE <point>",
        prompt: "Click anchor point for drawing note",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, "Add drawing note"),
            WireEndpoint::host_query(METHOD_DRAWING_ANNOTATIONS_LIST, "List drawing annotations"),
        ],
    },
    sections: ANNOTATION_SECTIONS,
    primary_quantity_id: None,
};

const CENTERLINE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddCenterline",
        label: "Centerline",
        tab: "Annotate",
        category: "Symbols",
        alias: "CL",
        primary_word: "CENTERLINE",
        aliases: &["CLINE"],
        syntax: "CENTERLINE <view>",
        prompt: "Select drawing view for centerlines",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
            "Add centerlines to drawing view",
        )],
    },
    sections: ANNOTATION_SECTIONS,
    primary_quantity_id: None,
};

const STANDARD_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SetStandard",
        label: "Drafting Standard",
        tab: "Manage",
        category: "Styles",
        alias: "DSTD",
        primary_word: "STANDARD",
        aliases: &["DRAFTSTD"],
        syntax: "STANDARD <iso|ansi>",
        prompt: "Choose ISO or ANSI drafting standard",
        options: &["ISO", "ANSI", "OK"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_STYLES_SET_STANDARD,
            "Switch active ISO/ANSI drafting standard",
        )],
    },
    sections: STANDARD_SECTIONS,
    primary_quantity_id: None,
};
