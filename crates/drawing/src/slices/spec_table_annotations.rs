// SPDX-License-Identifier: GPL-2.0-only
//! Command specs of the notes, the tables, and the dimensions that a user puts on a sheet (#4399).

use super::spec::{DrawingSliceMeta, DrawingSliceSpec, FieldBlueprint, SectionBlueprint};
use oblikovati_api::{
    types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
    wire::{
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        METHOD_DRAWING_ANNOTATIONS_LIST, METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        METHOD_DRAWING_DIMENSIONS_LIST,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::Dimension;

const ANCHOR_FIELD: FieldBlueprint = FieldBlueprint::selector(
    "anchor",
    "Anchor Point",
    SelectorKind::AnyEntity,
    1,
    Some(1),
);

pub(super) const ANNOTATION_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "annotation",
    title: "Annotation",
    fields: &[ANCHOR_FIELD],
}];

const NOTE_ENDPOINTS: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, "Add drawing note"),
    WireEndpoint::host_query(METHOD_DRAWING_ANNOTATIONS_LIST, "List drawing annotations"),
];

pub(super) const NOTE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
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
        wire_endpoints: NOTE_ENDPOINTS,
    },
    sections: &[SectionBlueprint {
        id: "annotation",
        title: "Annotation",
        fields: &[FieldBlueprint::text("text", "Text"), ANCHOR_FIELD],
    }],
    primary_quantity_id: None,
};

pub(super) const LEADER_TEXT_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.LeaderText",
        label: "Leader Text",
        tab: "Annotate",
        category: "Text",
        alias: "LT",
        primary_word: "LEADERTEXT",
        aliases: &["DLEADER"],
        syntax: "LEADERTEXT <arrow point> <text point>",
        prompt: "Click the arrow point, then the location of the text",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: NOTE_ENDPOINTS,
    },
    sections: &[SectionBlueprint {
        id: "annotation",
        title: "Annotation",
        fields: &[
            FieldBlueprint::text("text", "Text"),
            FieldBlueprint::selector("arrow", "Arrow Point", SelectorKind::AnyEntity, 1, Some(1)),
            ANCHOR_FIELD,
        ],
    }],
    primary_quantity_id: None,
};

pub(super) const GENERAL_TABLE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.GeneralTable",
        label: "Table",
        tab: "Annotate",
        category: "Table",
        alias: "GT",
        primary_word: "GENERALTABLE",
        aliases: &["DTABLE"],
        syntax: "GENERALTABLE <point>",
        prompt: "Click a location on the sheet to place table",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(
                METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
                "Add table to drawing sheet",
            ),
            WireEndpoint::host_query(METHOD_DRAWING_ANNOTATIONS_LIST, "List drawing annotations"),
        ],
    },
    sections: &[SectionBlueprint {
        id: "table",
        title: "Table",
        fields: &[
            FieldBlueprint::text("source", "Source"),
            FieldBlueprint::toggle(
                "first_row_headings",
                "Use First Row for Column Headers",
                true,
            ),
            FieldBlueprint::quantity("columns", "Columns", Dimension::Unitless, "4"),
            FieldBlueprint::quantity("rows", "Rows", Dimension::Unitless, "10"),
            FieldBlueprint::text("title", "Title"),
            FieldBlueprint::choice(
                "heading",
                "Heading",
                &["Top", "Bottom", "No Heading"],
                "Top",
            ),
            FieldBlueprint::selector(
                "location",
                "Sheet Location",
                SelectorKind::AnyEntity,
                1,
                Some(1),
            ),
        ],
    }],
    primary_quantity_id: None,
};

/// The panel edits a dimension. The picks on the sheet make the dimension before.
pub(super) const GENERAL_DIMENSION_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.GeneralDimension",
        label: "Dimension",
        tab: "Annotate",
        category: "Dimension",
        alias: "GD",
        primary_word: "GENERALDIM",
        aliases: &["DDIM"],
        syntax: "GENERALDIM <geometry> [<geometry>] <point>",
        prompt: "Select model or sketch geometry",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, "Add a length"),
            WireEndpoint::host_command(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, "Add a radius"),
            WireEndpoint::host_command(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, "Add an angle"),
            WireEndpoint::host_query(METHOD_DRAWING_DIMENSIONS_LIST, "List dimensions"),
        ],
    },
    sections: DIMENSION_SECTIONS,
    primary_quantity_id: None,
};

/// The methods with a value for the limits; a fit class needs a table of fits.
pub(super) const TOLERANCE_METHODS: &[&str] = &[
    "Default",
    "Basic",
    "Reference",
    "Symmetric",
    "Deviation",
    "Limits - Stacked",
    "Limits - Linear",
    "MAX",
    "MIN",
];

/// The position in the list is the number of decimal places.
pub(super) const PRECISIONS: &[&str] = &["0", "0.1", "0.12", "0.123", "0.1234"];

const DIMENSION_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "text",
        title: "Text",
        fields: &[
            FieldBlueprint::text("text", "Dimension Text"),
            FieldBlueprint::toggle("hide_value", "Hide Dimension Value", false),
        ],
    },
    SectionBlueprint {
        id: "precision",
        title: "Precision and Tolerance",
        fields: &[
            FieldBlueprint::text("override", "Override Displayed Value"),
            FieldBlueprint::choice(
                "tolerance",
                "Tolerance Method",
                TOLERANCE_METHODS,
                "Default",
            ),
            FieldBlueprint::quantity("upper", "Upper", Dimension::Unitless, "0"),
            FieldBlueprint::quantity("lower", "Lower", Dimension::Unitless, "0"),
            FieldBlueprint::choice("precision", "Primary Unit", PRECISIONS, "0.12"),
        ],
    },
    SectionBlueprint {
        id: "inspection",
        title: "Inspection Dimension",
        fields: &[
            FieldBlueprint::choice("shape", "Shape", &["None", "Rounded", "Angular"], "None"),
            FieldBlueprint::text("label", "Label"),
            FieldBlueprint::text("rate", "Inspection Rate"),
        ],
    },
];
