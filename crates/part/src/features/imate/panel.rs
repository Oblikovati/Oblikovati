// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Create iMate panel, and its `features.add` request.
use super::KIND_IMATE;
use crate::features::{
    field::{choice, note, one_pick, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const AUTOMATIC: &str = "Automatic";
const TYPES: &[&str] = &[
    "Mate",
    "Angle",
    "Tangent",
    "Insert",
    "Rotation",
    "Rotation-Translation",
];
const SOLUTIONS: &[&str] = &[
    AUTOMATIC,
    "Mate",
    "Flush",
    "Directed Angle",
    "Undirected Angle",
    "Explicit Reference Vector",
    "Inside",
    "Outside",
    "Opposed",
    "Aligned",
    "Forward",
    "Reverse",
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "imate",
        "Create iMate",
        &[
            one_pick("face", "Face", SelectorKind::Face),
            choice("type", "Type", TYPES, "Mate"),
            choice("solution", "Solution", SOLUTIONS, AUTOMATIC),
            note("offset", "Offset"),
            note("angle", "Angle"),
            note("ratio", "Ratio"),
            toggle("suppress", "Suppress", false),
        ],
    ),
    open_section(
        "limits",
        "Limits",
        &[note("maximum", "Maximum"), note("minimum", "Minimum")],
    ),
    open_section(
        "matching",
        "Matching List",
        &[note("matching", "iMate Names")],
    ),
];

fn split_matching_names(raw: Option<String>) -> Option<Vec<String>> {
    raw.map(|names| {
        names
            .split(',')
            .map(|name| name.trim().to_owned())
            .collect()
    })
}

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("face")?;
    let solution = input.choice("solution")?;
    let args = json!({
        "faceRef": input.face_key("face", &face)?,
        "type": input.choice("type")?,
        "solution": (solution != AUTOMATIC).then_some(solution),
        "offset": input.note("offset")?,
        "angle": input.note("angle")?,
        "ratio": input.note("ratio")?,
        "maximum": input.note("maximum")?,
        "minimum": input.note("minimum")?,
        "matchingList": split_matching_names(input.note("matching")?),
        "suppress": input.toggle("suppress")?,
    });
    Ok(PanelRequest::feature(KIND_IMATE, args))
}
