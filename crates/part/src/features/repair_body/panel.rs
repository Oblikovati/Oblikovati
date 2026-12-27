// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Repair Bodies panel, and its `features.add` request.
use super::KIND_REPAIR_BODIES;
use crate::{
    features::{
        field::{choice, one_pick, size},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    kernel::body_queries::hex_key,
};
use serde_json::json;

pub(super) const STITCH: &str = "Stitch";
pub(super) const REVERSE: &str = "Reverse Normals";
pub(super) const HEAL: &str = "Heal Errors";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "repair",
    "Repair Bodies",
    &[
        one_pick("body", "Body", SelectorKind::Body),
        choice("operation", "Operation", &[HEAL, STITCH, REVERSE], HEAL),
        size(
            "tolerance",
            "Stitch Tolerance",
            Dimension::Length,
            "0.01 mm",
        ),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let operations = [
        (HEAL, "heal"),
        (STITCH, "stitch"),
        (REVERSE, "reverseNormals"),
    ];
    let operation = input.choice_as("operation", &operations)?;
    let mut args = json!({
        "bodyKey": hex_key(&input.single_body("body")?),
        "operation": operation,
    });
    if operation == "stitch" {
        args["tolerance"] = json!(input.expression("tolerance")?);
    }
    input.not_applicable(&["tolerance"]);
    Ok(PanelRequest::feature(KIND_REPAIR_BODIES, args))
}
