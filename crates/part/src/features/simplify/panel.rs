// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Simplify panel, and its `features.add` request.
use crate::features::{
    field::{choice, picks, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

const ENVELOPES: &[&str] = &[
    "None",
    "All in One Envelope",
    "Each Top-Level Component",
    "Selected Bodies",
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "bodies",
        "Bodies",
        &[
            choice(
                "mode",
                "Selected Bodies",
                &["Exclude", "Include"],
                "Exclude",
            ),
            picks("bodies", "Bodies", SelectorKind::Body, 0, None),
            toggle("by_size", "Exclude by Size", false),
            size("diagonal", "Maximum Diagonal", Dimension::Length, "10 mm"),
        ],
    ),
    open_section(
        "envelopes",
        "Replace with Envelopes",
        &[
            choice("envelope", "Envelope", ENVELOPES, "None"),
            picks(
                "envelope_bodies",
                "Envelope Bodies",
                SelectorKind::Body,
                0,
                None,
            ),
        ],
    ),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [("Exclude", "exclude"), ("Include", "include")];
    let envelopes = [
        (ENVELOPES[0], "none"),
        (ENVELOPES[1], "allInOne"),
        (ENVELOPES[2], "each"),
        (ENVELOPES[3], "selected"),
    ];
    let mut args = json!({
        "bodyMode": input.choice_as("mode", &modes)?,
        "bodyKeys": input.body_keys("bodies")?,
        "envelope": input.choice_as("envelope", &envelopes)?,
        "envelopeBodyKeys": input.body_keys("envelope_bodies")?,
    });
    if input.toggle("by_size")? {
        args["maxDiagonal"] = json!(input.expression("diagonal")?);
    }
    input.not_applicable(&["diagonal"]);
    Ok(PanelRequest::feature(featureargs::KIND_SIMPLIFY, args))
}
