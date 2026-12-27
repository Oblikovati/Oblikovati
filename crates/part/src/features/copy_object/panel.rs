// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Copy Object panel, and its `features.add` request.
use super::KIND_COPY_OBJECT;
use crate::features::{
    field::{choice, picks, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SURFACE: &str = "Surface";
pub(super) const COMPOSITE: &str = "Composite";
pub(super) const JOIN: &str = "Join Existing";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "copy",
    "Copy Object",
    &[
        picks("bodies", "Bodies", SelectorKind::Body, 1, None),
        choice("output", "Output", &[SURFACE, COMPOSITE, JOIN], SURFACE),
        picks("target", "Existing Surface", SelectorKind::Body, 0, Some(1)),
        toggle("delete", "Delete Original", false),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let outputs = [
        (SURFACE, "surface"),
        (COMPOSITE, "composite"),
        (JOIN, "join"),
    ];
    let target = input.body_keys("target")?;
    let args = json!({
        "bodyKeys": input.body_keys("bodies")?,
        "output": input.choice_as("output", &outputs)?,
        "targetBodyKey": target.first(),
        "deleteOriginal": input.toggle("delete")?,
    });
    Ok(PanelRequest::feature(KIND_COPY_OBJECT, args))
}
