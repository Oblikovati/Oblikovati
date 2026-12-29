// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Simplify panel, and its `features.add` request.
use crate::feature::simplify::SimplifyEnvelopeType;
use crate::features::{
    field::{choice, picks, size, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

/// The labels of [`SimplifyEnvelopeType::label`], in the order of its list.
const ENVELOPE_TYPES: &[&str] = &[
    SimplifyEnvelopeType::OrthogonalBoundingBox.label(),
    SimplifyEnvelopeType::OrientedMinimumBoundingBox.label(),
    SimplifyEnvelopeType::OrientedMinimumBoundingCylinder.label(),
];

const DEFAULT_TYPE: &str = ENVELOPE_TYPES[0];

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
            toggle("by_size", "Exclude Bodies by Size", false),
            size("diagonal", "Max. Diagonal", Dimension::Length, "10 mm"),
            toggle("fill", "Fill Internal Voids", false),
            toggle("internal", "Remove Internal Bodies", false),
        ],
    ),
    open_section(
        "envelopes",
        "Replace with Envelopes",
        &[
            choice("envelope", "Envelope", ENVELOPES, "None"),
            choice(
                "envelope_type",
                "Envelope Type",
                ENVELOPE_TYPES,
                DEFAULT_TYPE,
            ),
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

const MODES: [(&str, &str); 2] = [("Exclude", "exclude"), ("Include", "include")];
const ENVELOPE_WORDS: [(&str, &str); 4] = [
    (ENVELOPES[0], "none"),
    (ENVELOPES[1], "allInOne"),
    (ENVELOPES[2], "each"),
    (ENVELOPES[3], "selected"),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let envelope = input.choice_as("envelope", &ENVELOPE_WORDS)?;
    let mut args = json!({
        // The user can see that all controls are off, thus this feature needs no work to do.
        "preset": "noSimplification",
        "bodyMode": input.choice_as("mode", &MODES)?,
        "bodyKeys": input.body_keys("bodies")?,
        "fillVoids": input.toggle("fill")?,
        "removeInternal": input.toggle("internal")?,
        "envelope": envelope,
    });
    if input.toggle("by_size")? {
        args["maxDiagonal"] = json!(input.expression("diagonal")?);
    }
    add_envelope(input, &mut args, envelope)?;
    input.not_applicable(&["diagonal", "envelope_type", "envelope_bodies"]);
    Ok(PanelRequest::feature(featureargs::KIND_SIMPLIFY, args))
}

fn add_envelope(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    envelope: &str,
) -> Result<(), DomainError> {
    if envelope != "none" {
        args["envelopeType"] = json!(envelope_type(input)?);
    }
    if TAKES_BODIES.contains(&envelope) {
        args["envelopeBodyKeys"] = json!(input.body_keys("envelope_bodies")?);
    }
    Ok(())
}

/// The word of the wire for the chosen envelope type.
fn envelope_type(input: &mut PanelInput<'_>) -> Result<&'static str, DomainError> {
    let words = SimplifyEnvelopeType::WORDS.map(|(word, kind)| (kind.label(), word));
    input.choice_as("envelope_type", &words)
}

/// The envelopes that can go around some of the bodies.
const TAKES_BODIES: [&str; 2] = ["allInOne", "selected"];

/// True when a field has an effect for the chosen envelope and the size limit.
pub(crate) fn is_shown(field: &str, envelope: &str, by_size: bool) -> bool {
    match field {
        "diagonal" => by_size,
        "envelope_type" => envelope != ENVELOPES[0],
        "envelope_bodies" => envelope == ENVELOPES[1] || envelope == ENVELOPES[3],
        _ => true,
    }
}
