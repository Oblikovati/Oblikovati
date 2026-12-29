// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Direct Edit panel, and the `features.add` request that they make.
use crate::feature::direct_edit::{
    DirectEditCoordinateMode, DirectEditOperationKind, DirectEditScaleMode,
};
use crate::features::{
    panel_input::{PanelInput, PanelRequest, TargetPick},
    spec::prelude::*,
};
use serde_json::json;

pub(super) const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "target",
        label: "Body (Faces for Delete)",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Operation",
        options: &["Move", "Size", "Scale", "Rotate", "Delete"],
        default_selected: "Scale",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "scale_mode",
        label: "Scale Mode",
        options: &["Uniform", "Non Uniform"],
        default_selected: "Uniform",
        radio: true,
    },
    FieldBlueprint::PositiveQuantity {
        id: "scale",
        label: "Factor (Scale)",
        dimension: Dimension::Unitless,
        default_expr: "1.1",
    },
    FieldBlueprint::PositiveQuantity {
        id: "scale_x",
        label: "X",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
    FieldBlueprint::PositiveQuantity {
        id: "scale_y",
        label: "Y",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
    FieldBlueprint::PositiveQuantity {
        id: "scale_z",
        label: "Z",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
    FieldBlueprint::Choice {
        id: "coordinate",
        label: "Coordinate",
        options: &["Local", "World"],
        default_selected: "Local",
        radio: false,
    },
    FieldBlueprint::Selector {
        id: "axis",
        label: "Direction / Rotation Axis",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "snap_parallel",
        label: "Snap Parallel",
        kind: SelectorKind::Face,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance (Move)",
        dimension: Dimension::Length,
        default_expr: "1 cm",
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle (Rotate)",
        dimension: Dimension::Angle,
        default_expr: "15 deg",
    },
];

/// The field that a number on the command line changes in this mode.
pub(crate) fn primary_quantity(mode: Option<&str>) -> Option<&'static str> {
    match mode {
        Some("Move" | "Size") => Some("distance"),
        Some("Rotate") => Some("angle"),
        Some("Delete") => None,
        _ => Some("scale"),
    }
}

const MODES: &[(&str, &str)] = &[
    ("Move", "move"),
    ("Size", "size"),
    ("Scale", "scale"),
    ("Rotate", "rotate"),
    ("Delete", "delete"),
];

const SCALE_MODES: &[(&str, &str)] = &[("Uniform", "uniform"), ("Non Uniform", "non-uniform")];
const COORD_MODES: &[(&str, &str)] = &[("Local", "local"), ("World", "world")];
const UNUSED_FIELDS: &[&str] = &[
    "axis",
    "distance",
    "angle",
    "scale",
    "scale_mode",
    "scale_x",
    "scale_y",
    "scale_z",
    "coordinate",
    "snap_parallel",
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", MODES)?;
    let mut args = json!({ "operation": mode });
    match input.body_or_faces("target")? {
        TargetPick::Body(body) => args["bodyKey"] = json!(body),
        TargetPick::Faces(faces) => args["faceRefs"] = json!(faces),
    }
    fill_mode_args(mode, input, &mut args)?;
    input.not_applicable(UNUSED_FIELDS);
    Ok(PanelRequest::feature(featureargs::KIND_DIRECT_EDIT, args))
}

fn fill_rotate_args(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    let axis = input.axis("axis")?;
    args["axisPoint"] = json!(axis.origin);
    args["axisDir"] = json!(axis.direction);
    args["angle"] = json!(input.expression("angle")?);
    args["coordinate"] = json!(input.choice_as("coordinate", COORD_MODES)?);
    Ok(())
}

fn fill_scale_args(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    let scale_mode = input.choice_as("scale_mode", SCALE_MODES)?;
    args["scaleMode"] = json!(scale_mode);
    args["scale"] = json!(input.number("scale")?);
    if scale_mode == "non-uniform" {
        args["scaleX"] = json!(input.number("scale_x")?);
        args["scaleY"] = json!(input.number("scale_y")?);
        args["scaleZ"] = json!(input.number("scale_z")?);
    }
    Ok(())
}

fn fill_mode_args(
    mode: &str,
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    match mode {
        "move" => {
            args["direction"] = json!(input.axis("axis")?.direction);
            args["distance"] = json!(input.expression("distance")?);
        }
        "size" => args["distance"] = json!(input.expression("distance")?),
        "rotate" => fill_rotate_args(input, args)?,
        "scale" => fill_scale_args(input, args)?,
        _ => {}
    }
    Ok(())
}

/// The values that show the inputs of an existing direct edit.
pub(super) fn shown_values(body: &Vec<u8>, kind: &DirectEditOperationKind) -> InitialPanelValues {
    let mut values = panel_map([
        ("target", target_values(body, kind)),
        ("mode", choice_value(kind.mode().label())),
    ]);
    values.extend(shown_mode_inputs(kind));
    values
}

fn shown_rotate_inputs(
    coordinate: DirectEditCoordinateMode,
    origin: [f64; 3],
    axis: [f64; 3],
    angle_deg: f64,
) -> InitialPanelValues {
    panel_map([
        ("coordinate", choice_value(coordinate.label())),
        ("axis", axis_values(origin, axis)),
        ("angle", expr_val(angle_deg, "deg")),
    ])
}

fn shown_scale_inputs(
    mode: DirectEditScaleMode,
    uniform: f64,
    factors: [f64; 3],
) -> InitialPanelValues {
    panel_map([
        ("scale_mode", choice_value(mode.label())),
        ("scale", expr_val(uniform, "")),
        ("scale_x", expr_val(factors[0], "")),
        ("scale_y", expr_val(factors[1], "")),
        ("scale_z", expr_val(factors[2], "")),
    ])
}

fn shown_mode_inputs(kind: &DirectEditOperationKind) -> InitialPanelValues {
    use DirectEditOperationKind as K;
    match kind {
        K::Move { translation, .. } => {
            let (axis, distance) = step_values(*translation);
            panel_map([("axis", axis), ("distance", distance)])
        }
        K::Size { offset, .. } => panel_map([("distance", expr_val(*offset, "cm"))]),
        K::Rotate { .. } | K::Scale { .. } => shown_rotate_or_scale(kind),
        K::Delete { .. } => InitialPanelValues::new(),
    }
}

fn shown_rotate_or_scale(kind: &DirectEditOperationKind) -> InitialPanelValues {
    match kind {
        DirectEditOperationKind::Rotate {
            coordinate,
            origin,
            axis,
            angle_deg,
            ..
        } => shown_rotate_inputs(*coordinate, *origin, *axis, *angle_deg),
        DirectEditOperationKind::Scale {
            mode,
            uniform,
            factors,
            ..
        } => shown_scale_inputs(*mode, *uniform, *factors),
        _ => InitialPanelValues::new(),
    }
}

fn target_values(body: &Vec<u8>, kind: &DirectEditOperationKind) -> PanelValue {
    match kind {
        DirectEditOperationKind::Move { faces, .. }
        | DirectEditOperationKind::Size { faces, .. }
        | DirectEditOperationKind::Rotate { faces, .. }
        | DirectEditOperationKind::Delete { faces }
            if !faces.is_empty() =>
        {
            face_values(faces)
        }
        _ => body_values([body]),
    }
}
