// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Thread panel, and its `features.add` request.
use crate::features::{
    field::{choice, one_pick, quantity, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

const AUTOMATIC: &str = "Automatic";

/// The names in the thread tables of `threads.tableQuery`; a test compares the two.
pub(crate) const DESIGNATIONS: &[&str] = &[
    "M2x0.4",
    "M2x0.25",
    "M3x0.5",
    "M3x0.35",
    "M4x0.7",
    "M4x0.5",
    "M5x0.8",
    "M5x0.5",
    "M6x1",
    "M6x0.75",
    "M8x1.25",
    "M8x1",
    "M9x1.25",
    "M9x1",
    "M9x0.75",
    "M9x0.5",
    "M10x1.5",
    "M10x1.25",
    "M10x1",
    "M12x1.75",
    "M12x1.5",
    "M12x1.25",
    "M16x2",
    "M16x1.5",
    "M20x2.5",
    "M20x1.5",
    "M24x3",
    "M24x2",
    "#6-32 UNC",
    "#6-40 UNC",
    "#8-32 UNC",
    "#8-36 UNC",
    "#10-24 UNC",
    "#10-32 UNC",
    "1/4-20 UNC",
    "1/4-28 UNC",
    "3/8-16 UNC",
    "3/8-24 UNC",
    "1/2-13 UNC",
    "1/2-20 UNC",
    "G 1/4",
    "G 3/8",
    "G 1/2",
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "input",
        "Input Geometry",
        &[
            one_pick("face", "Face", SelectorKind::Face),
            choice("designation", "Designation", DESIGNATIONS, "M10x1.5"),
            choice(
                "class",
                "Class",
                &[AUTOMATIC, "6g", "6H", "2A", "2B", "3A", "3B", "A", "B"],
                AUTOMATIC,
            ),
            toggle("left_handed", "Left Hand", false),
        ],
    ),
    open_section(
        "extent",
        "Extent",
        &[
            toggle("full_length", "Full Length", true),
            size("length", "Length", Dimension::Length, "10 mm"),
            quantity("offset", "Offset", Dimension::Length, "0 mm"),
        ],
    ),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("face")?;
    let class = input.choice("class")?;
    let mut args = json!({
        "faceRef": input.face_key("face", &face)?,
        "designation": input.choice("designation")?,
        "class": (class != AUTOMATIC).then_some(class),
        "leftHanded": input.toggle("left_handed")?,
    });
    if !input.toggle("full_length")? {
        args["length"] = json!(input.expression("length")?);
        args["offset"] = json!(input.nonzero_expression("offset")?);
    }
    input.not_applicable(&["length", "offset"]);
    Ok(PanelRequest::feature(featureargs::KIND_THREAD, args))
}
