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

const FASTENER_SIZES: &[&str] = &[
    "M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12", "M16", "M20", "M24", "#2", "#4",
    "#6", "#8", "#10", "1/4", "5/16", "3/8", "1/2",
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "input",
        "Input Geometry",
        &[
            one_pick("placement", "Placement Face", SelectorKind::Face),
            choice("shape", "Shape", &["Rounded", "Rectangular"], "Rounded"),
            FieldBlueprint::Choice {
                id: "hole_type",
                label: "Hole Type",
                options: &["Simple", "Clearance"],
                default_selected: "Simple",
                radio: true,
            },
            choice("fastener", "Fastener Size", FASTENER_SIZES, "M2"),
            choice("fit", "Fit", &["Close", "Normal", "Loose"], "Normal"),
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
            FieldBlueprint::Choice {
                id: "center_marks",
                label: "Center Marks",
                options: &["None", "Center", "End Centers", "All"],
                default_selected: "None",
                radio: true,
            },
            toggle("flip", "Flip Direction", false),
            toggle("extend_start", "Extend Start", false),
            toggle("imate", "iMate", false),
        ],
    ),
    open_section("behavior", "Behavior", TERMINATION),
    open_section("seat", "Seat", SEAT),
];

const SLOT_SHAPES: [(&str, &str); 2] = [("Rounded", "rounded"), ("Rectangular", "rectangular")];
const SLOT_MARKS: [(&str, &str); 4] = [
    ("None", "none"),
    ("Center", "center"),
    ("End Centers", "end-centers"),
    ("All", "all"),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("placement")?;
    input.not_applicable(&["end_mill", "end_mill_point_angle", "imate"]);
    let mut args = json!({
        "faceRef": input.face_key("placement", &face)?,
        "shape": input.choice_as("shape", &SLOT_SHAPES)?,
        "length": input.expression("length")?,
        "rotation": input.nonzero_expression("rotation")?,
        "centerMarks": input.choice_as("center_marks", &SLOT_MARKS)?,
        "flipDirection": input.toggle("flip")?,
        "extendStart": input.toggle("extend_start")?,
    });
    add_slot_width(input, &mut args)?;
    add_termination(input, &mut args)?;
    add_seat(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_SLOT, args))
}

fn add_slot_width(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    if input.choice("hole_type")? == "Clearance" {
        let fits = [("Close", "close"), ("Normal", "medium"), ("Loose", "free")];
        let (fastener, fit) = (input.choice("fastener")?, input.choice_as("fit", &fits)?);
        args["clearance"] = json!({ "fastener": fastener, "fit": fit });
        input.not_applicable(&["width"]);
    } else {
        args["width"] = json!(input.expression("width")?);
        input.not_applicable(&["fastener", "fit"]);
    }
    Ok(())
}
