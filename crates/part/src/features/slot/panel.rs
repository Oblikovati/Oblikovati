// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Slot panel, and its `features.add` request.
use super::KIND_SLOT;
use crate::features::{
    field::{choice, one_pick, quantity, size, toggle},
    hole::{SEAT, TERMINATION, add_seat, add_termination},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "slot",
        "Slot Geometry",
        &[
            one_pick("placement", "Placement Face", SelectorKind::Face),
            choice("shape", "Shape", &["Rounded", "Rectangular"], "Rounded"),
            size("length", "Length", Dimension::Length, "20 mm"),
            size("width", "Width", Dimension::Length, "6 mm"),
            quantity("rotation", "Rotation", Dimension::Angle, "0 deg"),
            FieldBlueprint::Choice {
                id: "end_mill",
                label: "End Mill",
                options: &["Flat", "Angle"],
                default_selected: "Flat",
                radio: true,
            },
            size(
                "end_mill_point_angle",
                "Point Angle",
                Dimension::Angle,
                "90 deg",
            ),
            toggle("flip", "Flip Direction", false),
            toggle("extend_start", "Extend Start", false),
            toggle("imate", "iMate", false),
        ],
    ),
    open_section("behavior", "Behavior", TERMINATION),
    open_section("seat", "Seat", SEAT),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("placement")?;
    let shapes = [("Rounded", "rounded"), ("Rectangular", "rectangular")];
    input.not_applicable(&["end_mill", "end_mill_point_angle", "imate"]);
    let mut args = json!({
        "faceRef": input.face_key("placement", &face)?,
        "shape": input.choice_as("shape", &shapes)?,
        "length": input.expression("length")?,
        "width": input.expression("width")?,
        "rotation": input.nonzero_expression("rotation")?,
        "flipDirection": input.toggle("flip")?,
        "extendStart": input.toggle("extend_start")?,
    });
    add_termination(input, &mut args)?;
    add_seat(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_SLOT, args))
}
