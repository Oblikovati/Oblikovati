// SPDX-License-Identifier: GPL-2.0-only
//! The fields that a panel shows for the choices of the user. A field that has no effect for the
//! chosen type stays out of the panel (#4432).

use super::{
    body_name, chamfer, emboss, extrude, hole, list_field::has_steps, mirror,
    pattern_fields::BY_POINT, revolve, spec::InitialPanelValues, sweep,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_parameters::ParameterSheet;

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
        (_, body_name::FIELD) => body_name::makes_body(command, values),
        (extrude::COMMAND, _) => extrude::ends::is_shown(field, values),
        (hole::COMMAND | "Modify.Slot", _) => hole::is_shown(field, values),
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
        (emboss::COMMAND, "wrap") => choice("mode", "") != emboss::FROM_PLANE,
        (emboss::COMMAND, "wrap_face") => is_on("wrap") && choice("mode", "") != emboss::FROM_PLANE,
        (revolve::COMMAND, "angle2") => choice("direction", "") == revolve::ASYMMETRIC,
        (revolve::COMMAND | sweep::COMMAND, "boolean") => !is_on("surface"),
        (sweep::COMMAND, "taper" | "twist") => choice("orientation", "") != sweep::FIXED,
        ("Modify.MoveBodies", "dx" | "dy" | "dz") => choice("mode", "FreeDrag") == "FreeDrag",
        ("Modify.MoveBodies", "axis" | "reverse") => choice("mode", "FreeDrag") != "FreeDrag",
        ("Modify.MoveBodies", "distance") => choice("mode", "FreeDrag") == "MoveAlongRay",
        ("Modify.MoveBodies", "angle") => choice("mode", "FreeDrag") == "RotateAboutLine",
        ("Pattern.Mirror", mirror::SURFACES) => choice("mode", "Solid") == "Solid",
        // A mirrored solid is always an exact copy.
        ("Pattern.Mirror", "creation_method") => choice("mode", "Solid") == "Features",
        ("Pattern.Circular", "base_point") => choice("orientation", "Rotational") == "Fixed",
        ("Pattern.Circular", "members" | "member_angle") => has_steps(values.get("irregular")),
        ("Pattern.Rectangular", "members1" | "member_distance1") => {
            has_steps(values.get("irregular1"))
        }
        ("Pattern.Rectangular", "members2" | "member_distance2") => {
            has_steps(values.get("irregular2"))
        }
        ("Pattern.Circular" | "Pattern.Rectangular", "occurrence_base") => {
            choice("inclusion", "") == BY_POINT
        }
        _ => true,
    }
}

/// Why the feature cannot have the value of a field, when the reason needs other fields.
pub(crate) fn refusal(
    command: &str,
    field: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<String> {
    match command {
        extrude::COMMAND => extrude::ends::missing_face(field, values),
        hole::COMMAND | "Modify.Slot" => hole::refusal(field, values, parameters),
        _ => None,
    }
}

/// A line with a computed size, and the field above it.
pub(crate) fn computed_size(
    command: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<(&'static str, String)> {
    match command {
        // Without a partial chamfer the panel has no such control, and thus no line.
        "Modify.Chamfer" => {
            chamfer::driven_note(values, parameters).map(|text| ("partial_driven", text))
        }
        hole::COMMAND => hole::bore_note(values, parameters),
        _ => None,
    }
}

/// A choice field without the option that the other values do not permit.
pub(crate) fn without_unavailable(
    command: &str,
    mut control: PanelControlSpec,
    values: &InitialPanelValues,
) -> PanelControlSpec {
    let through_all = PanelValue::Choice("Through All".into());
    let is_through = command == extrude::COMMAND && values.get("extent") == Some(&through_all);
    if let PanelControlSpec::EnumChoice {
        id,
        options,
        selected,
        ..
    } = &mut control
        && is_through
        && id == "boolean"
    {
        // A join through all material has no end. An option that is in use stays in view.
        options.retain(|option| option != "Join" || option == selected);
    }
    control
}
