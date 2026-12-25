// SPDX-License-Identifier: GPL-2.0-only
//! Command specs of the notes, the tables, and the dimensions that a user puts on a sheet (#4399).

use crate::model::{DrawingToleranceMethod as Method, HOLE_FITS, SHAFT_FITS};

use super::{
    panel_commit::HEADINGS,
    spec::{DrawingSliceMeta, DrawingSliceSpec, FieldBlueprint, FieldLook, SectionBlueprint},
};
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
    // The second click is the opposite corner of a box.
    Some(2),
);

const TEXT_FIELD: FieldBlueprint =
    FieldBlueprint::text("text", "Text").with_look(FieldLook::Required);
/// The pieces of the text that are bold or italic. The Format Text window gives them.
const RUNS_FIELD: FieldBlueprint =
    FieldBlueprint::text("runs", "Text Format").with_look(FieldLook::Hidden);
/// The formatting that this version of a note has.
const NOTE_STYLES: &[&str] = &["Note Text (ISO)"];
/// The heights of the drafting standards, and the height of a new note.
pub(super) const NOTE_HEIGHTS: &[&str] = &[
    "0.120 in", "0.156 in", "0.250 in", "2.50 mm", "3.50 mm", "5.00 mm", "7.00 mm",
];

const NOTE_ENDPOINTS: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, "Add drawing note"),
    WireEndpoint::host_query(METHOD_DRAWING_ANNOTATIONS_LIST, "List drawing annotations"),
];

const NOTE_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::choice("style", "Style", NOTE_STYLES, NOTE_STYLES[0]),
    FieldBlueprint::choice("height", "Size", NOTE_HEIGHTS, NOTE_HEIGHTS[0]),
    TEXT_FIELD,
    RUNS_FIELD,
    ANCHOR_FIELD,
];

pub(super) const NOTE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddNote",
        label: "Text",
        tab: "Annotate",
        category: "Text",
        alias: "DN",
        primary_word: "NOTE",
        aliases: &["DNOTE"],
        syntax: "NOTE <point>",
        prompt: "Select a location or two corners for the text",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: NOTE_ENDPOINTS,
    },
    sections: &[SectionBlueprint::new(
        "annotation",
        "Annotation",
        NOTE_FIELDS,
    )],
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
        prompt: "Select a location for the arrow",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: NOTE_ENDPOINTS,
    },
    sections: &[SectionBlueprint::new(
        "annotation",
        "Annotation",
        &[
            TEXT_FIELD,
            RUNS_FIELD,
            // The first point has the arrow, and the text starts at the last one.
            FieldBlueprint::selector("points", "Leader Points", SelectorKind::AnyEntity, 2, None),
        ],
    )],
    primary_quantity_id: None,
};

const TABLE_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::text("source", "Source"),
    FieldBlueprint::toggle(
        "first_row_headings",
        "Use First Row for Column Headers",
        true,
    ),
    FieldBlueprint::quantity("columns", "Columns", Dimension::Unitless, "4"),
    FieldBlueprint::quantity("rows", "Rows", Dimension::Unitless, "10"),
    FieldBlueprint::text("title", "Title"),
    FieldBlueprint::choice("heading", "Heading", HEADINGS, HEADINGS[0]),
    FieldBlueprint::selector(
        "location",
        "Sheet Location",
        SelectorKind::AnyEntity,
        // OK comes first and the click for the place comes after it, thus the panel can be empty.
        0,
        Some(1),
    ),
];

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
        prompt: "Choose the source and the size of the table, then press OK",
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
    sections: &[SectionBlueprint::new("table", "Table", TABLE_FIELDS)],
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

/// The labels of the methods, in the order of the model.
pub(super) const TOLERANCE_METHODS: &[&str] = &{
    let mut labels = [""; Method::ALL.len()];
    let mut at = 0;
    while at < labels.len() {
        labels[at] = Method::ALL[at].label();
        at += 1;
    }
    labels
};

/// The position in the list is the number of decimal places.
pub(super) const PRECISIONS: &[&str] = &[
    "0",
    "0.1",
    "0.12",
    "0.123",
    "0.1234",
    "0.12345",
    "0.123456",
    "0.1234567",
    "0.12345678",
];

const DIMENSION_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "text",
        "Text",
        &[
            FieldBlueprint::text("text", "Dimension Text"),
            FieldBlueprint::toggle("hide_value", "Hide Dimension Value", false),
        ],
    ),
    SectionBlueprint::new(
        "precision",
        "Precision and Tolerance",
        &[
            FieldBlueprint::text("model_value", "Model Value"),
            FieldBlueprint::toggle("overridden", "Override Displayed Value", false),
            FieldBlueprint::text("override", "Displayed Value"),
            FieldBlueprint::choice(
                "tolerance",
                "Tolerance Method",
                TOLERANCE_METHODS,
                "Default",
            ),
            FieldBlueprint::quantity("upper", "Upper", Dimension::Unitless, "0"),
            FieldBlueprint::quantity("lower", "Lower", Dimension::Unitless, "0"),
            FieldBlueprint::choice("hole", "Hole", HOLE_FITS, "H7"),
            FieldBlueprint::choice("shaft", "Shaft", SHAFT_FITS, "g6"),
            FieldBlueprint::choice("precision", "Primary Unit", PRECISIONS, "0.12"),
        ],
    )
    .closed(),
    SectionBlueprint::new(
        "inspection",
        "Inspection",
        &[
            FieldBlueprint::toggle("inspected", "Inspection Dimension", false),
            FieldBlueprint::choice("shape", "Shape", &["Rounded", "Angular"], "Rounded")
                .with_look(FieldLook::Radio),
            FieldBlueprint::text("label", "Label"),
            FieldBlueprint::text("rate", "Inspection Rate"),
        ],
    )
    .closed(),
    SectionBlueprint::new(
        "arrowheads",
        "Options",
        &[
            FieldBlueprint::toggle("first_inside", "1st Arrowhead Inside", true),
            FieldBlueprint::toggle("second_inside", "2nd Arrowhead Inside", true),
            FieldBlueprint::toggle("leader", "Leader", false),
        ],
    )
    .closed(),
    // The host keeps this answer for the next dimensions; it is not a value of this one.
    SectionBlueprint::new(
        "creation",
        "New Dimensions",
        &[FieldBlueprint::toggle(
            "when_created",
            "Edit dimension when created",
            true,
        )],
    ),
];
