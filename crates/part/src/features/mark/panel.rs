// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Mark panel, and its `features.add` request.
use super::KIND_MARK;
use crate::{
    features::{
        field::{choice, picks, toggle},
        panel_input::{PanelInput, PanelRequest, SketchPick},
        spec::{open_section, prelude::*},
    },
    kernel::body_queries::hex_key,
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "selection_sets",
    "Selection Sets",
    &[
        picks(
            "curves",
            "Sketch Geometry",
            SelectorKind::SketchEntity,
            1,
            None,
        ),
        choice(
            "type",
            "Type",
            &["Mark Surface", "Mark Through"],
            "Mark Surface",
        ),
        choice(
            "method",
            "Method",
            &["Project to Closest Face", "Wrap to Face"],
            "Project to Closest Face",
        ),
        picks("faces", "Faces", SelectorKind::Face, 0, None),
        toggle("automatic_face_chain", "Automatic Face Chain", false),
        picks("body", "Body", SelectorKind::Body, 0, Some(1)),
    ],
)];

const MARK_TYPES: &[(&str, &str)] = &[("Mark Surface", "surface"), ("Mark Through", "through")];
const MARK_METHODS: &[(&str, &str)] = &[
    ("Project to Closest Face", "project"),
    ("Wrap to Face", "wrap"),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let curves = input.sketch_picks("curves")?;
    let mut args = json!({
        "sketchIndex": curves[0].sketch.index,
        "entities": entities(input, &curves)?,
        "type": input.choice_as("type", MARK_TYPES)?,
        "method": input.choice_as("method", MARK_METHODS)?,
        "automaticFaceChain": input.toggle("automatic_face_chain")?,
    });
    if !input.picks("faces")?.is_empty() {
        args["faceRefs"] = json!(input.faces("faces")?);
    }
    if input.optional_pick("body")?.is_some() {
        args["bodyKey"] = json!(hex_key(&input.single_body("body")?));
    }
    Ok(PanelRequest::feature(KIND_MARK, args))
}

/// The numbers of the selected curves; a selected sketch means all of its curves.
fn entities(
    input: &PanelInput<'_>,
    curves: &[SketchPick],
) -> Result<Option<Vec<u64>>, DomainError> {
    let refuse = || input.refuse("curves", "one sketch, or curves of one sketch");
    if curves.iter().any(|pick| pick.sketch != curves[0].sketch) {
        return Err(refuse());
    }
    if let [SketchPick { item: None, .. }] = curves {
        return Ok(None);
    }
    curves
        .iter()
        .map(|p| match &p.item {
            Some((k, n)) if k == "entity" => Ok(*n),
            _ => Err(refuse()),
        })
        .collect::<Result<_, _>>()
        .map(Some)
}
