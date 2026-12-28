// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Direct Edit panel, and the `features.add` request that they make.
use crate::feature::direct_edit::DirectEditOperationKind;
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
    FieldBlueprint::Selector {
        id: "axis",
        label: "Direction / Rotation Axis",
        kind: SelectorKind::Axis,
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
    FieldBlueprint::PositiveQuantity {
        id: "scale",
        label: "Factor (Scale)",
        dimension: Dimension::Unitless,
        default_expr: "1.1",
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

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", MODES)?;
    let mut args = json!({ "operation": mode });
    match input.body_or_faces("target")? {
        TargetPick::Body(body) => args["bodyKey"] = json!(body),
        TargetPick::Faces(faces) => args["faceRefs"] = json!(faces),
    }
    fill_mode_args(mode, input, &mut args)?;
    input.not_applicable(&["axis", "distance", "angle", "scale"]);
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
        "scale" => args["scale"] = json!(input.number("scale")?),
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

fn shown_rotate_inputs(origin: [f64; 3], axis: [f64; 3], angle_deg: f64) -> InitialPanelValues {
    panel_map([
        ("axis", axis_values(origin, axis)),
        ("angle", expr_val(angle_deg, "deg")),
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
        K::Rotate {
            origin,
            axis,
            angle_deg,
            ..
        } => shown_rotate_inputs(*origin, *axis, *angle_deg),
        K::Scale { uniform, .. } => panel_map([("scale", expr_val(*uniform, ""))]),
        K::Delete { .. } => InitialPanelValues::new(),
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
