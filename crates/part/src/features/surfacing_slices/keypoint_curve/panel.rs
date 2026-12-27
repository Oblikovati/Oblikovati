// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Keypoint Curve. The point fields have the order of the curve.
use super::{super::panel_parts::shown_choice, KIND_KEYPOINT_CURVE, SHAPES, keypoint_shape};
use crate::{
    feature::surfacing_feature::KeypointShape,
    features::{
        field::{choice, picks, quantity},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{open_section, prelude::*},
    },
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "keypoint_curve",
    "Keypoint Curve",
    &[
        choice("shape", "Shape", &["Line", "Arc", "Circle"], "Line"),
        picks("points", "Points", SelectorKind::Vertex, 1, Some(3)),
        picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
        quantity("radius", "Radius", Dimension::Length, "1 cm"),
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let shape = input.choice_as("shape", SHAPES)?;
    let mut args = json!({ "shape": shape, "points": input.points("points")? });
    match shape {
        "circle" => {
            let axis = input.axis_or("axis", "origin/axis/z")?;
            args["axis"] = json!(axis.direction);
            args["radius"] = json!(input.expression("radius")?);
        }
        _ => input.not_applicable(&["axis", "radius"]),
    }
    Ok(PanelRequest::feature(KIND_KEYPOINT_CURVE, args))
}

fn shape_name_and_points(shape: &KeypointShape) -> (&'static str, Vec<[f64; 3]>) {
    match *shape {
        KeypointShape::Line { start, end } => ("line", vec![start, end]),
        KeypointShape::Arc { start, middle, end } => ("arc", vec![start, middle, end]),
        KeypointShape::Circle { center, .. } => ("circle", vec![center]),
    }
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(shape) = keypoint_shape(def) else {
        return InitialPanelValues::new();
    };
    let (name, points) = shape_name_and_points(&shape);
    let points = points.into_iter().map(point_text).collect();
    let mut shown = panel_map([
        ("shape", shown_choice(SHAPES, name)),
        ("points", sel_val(points)),
    ]);
    if let KeypointShape::Circle { normal, radius, .. } = shape {
        shown.extend(panel_map([
            ("axis", axis_values([0.0; 3], normal)),
            ("radius", expr_val(radius, "cm")),
        ]));
    }
    shown
}
