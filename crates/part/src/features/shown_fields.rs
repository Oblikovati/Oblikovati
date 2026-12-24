// SPDX-License-Identifier: GPL-2.0-only
//! The fields that a panel shows for the choices of the user. A field that has no effect for the
//! chosen type stays out of the panel (#4432).

use super::{chamfer, spec::InitialPanelValues};
use oblikovati_command_core::PanelValue;

/// The field of the partial chamfer that follows from the other two dimensions.
fn driven_field(driven: &str) -> &'static str {
    match driven {
        "To Start" => "partial_start",
        "Chamfer" => "partial_length",
        _ => "partial_end",
    }
}

/// True when the panel of `command` shows `field` for these values.
pub(crate) fn is_shown(command: &str, field: &str, values: &InitialPanelValues) -> bool {
    let choice = |id: &str, first: &'static str| match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => first.to_owned(),
    };
    let is_on = |id: &str| values.get(id) == Some(&PanelValue::Toggle(true));
    match (command, field) {
        // A radius that changes needs exactly one edge, thus a chain has no effect there.
        ("Modify.Fillet", "radius" | "chain") => choice("type", "Constant") == "Constant",
        ("Modify.Fillet", "positions") => choice("type", "Constant") == "Variable",
        ("Modify.Chamfer", "distance2" | "swap") => {
            choice("mode", "EqualDistance") == "TwoDistances"
        }
        ("Modify.Chamfer", "angle") => choice("mode", "EqualDistance") == "DistanceAndAngle",
        ("Modify.Chamfer", "reference_face") => choice("mode", "EqualDistance") != "EqualDistance",
        ("Modify.Chamfer", chamfer::EDGE_LENGTH) => false,
        ("Modify.Chamfer", id) if id.starts_with("partial_") => {
            // The driven dimension is the rest of the edge, thus the user cannot type it.
            is_on("partial") && driven_field(&choice("partial_driven", "To End")) != id
        }
        ("Modify.MoveBodies", "dx" | "dy" | "dz") => choice("mode", "FreeDrag") == "FreeDrag",
        ("Modify.MoveBodies", "axis" | "reverse") => choice("mode", "FreeDrag") != "FreeDrag",
        ("Modify.MoveBodies", "distance") => choice("mode", "FreeDrag") == "MoveAlongRay",
        ("Modify.MoveBodies", "angle") => choice("mode", "FreeDrag") == "RotateAboutLine",
        _ => true,
    }
}
