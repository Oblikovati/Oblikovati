// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Keypoint Curve. The point fields have the order of the curve.
use super::{
    super::panel_parts::{number, shown_choice},
    DEFINITIONS, KIND_KEYPOINT_CURVE, SHAPES, keypoint_shape,
};
use crate::{
    feature::surfacing_feature::KeypointShape,
    features::{
        field::{choice, picks, quantity},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{open_section, prelude::*},
    },
};
use serde_json::{Value, json};

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "keypoint_curve",
    "Keypoint Curve",
    &[
        choice(
            "shape",
            "Shape",
            &["Line", "Arc", "Circle", "Ellipse"],
            "Line",
        ),
        choice(
            "definition",
            "Ellipse Definition",
            &[DEFINITIONS[0].0, DEFINITIONS[1].0],
            DEFINITIONS[0].0,
        ),
        picks("points", "Points", SelectorKind::Vertex, 1, Some(3)),
        picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
        quantity("radius", "Radius", Dimension::Length, "1 cm"),
        quantity("ratio", "Axis Length Ratio", Dimension::Unitless, "0.5"),
        quantity("sweep", "Sweep", Dimension::Angle, "360 deg"),
    ],
)];
const OF_CIRCLE: &[&str] = &["axis", "radius"];
const OF_ELLIPSE: &[&str] = &["definition", "axis", "ratio", "sweep"];

/// The panel shows only the fields of the chosen shape.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let shape = match values.get("shape") {
        Some(PanelValue::Choice(shape)) => shape.as_str(),
        _ => "Line",
    };
    match shape {
        "Circle" => !OF_ELLIPSE.contains(&field) || OF_CIRCLE.contains(&field),
        "Ellipse" => field != "radius",
        _ => !OF_CIRCLE.contains(&field) && !OF_ELLIPSE.contains(&field),
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let shape = input.choice_as("shape", SHAPES)?;
    let mut args = json!({ "shape": shape, "points": input.points("points")? });
    match shape {
        "circle" => {
            let axis = input.axis_or("axis", "origin/axis/z")?;
            args["axis"] = json!(axis.direction);
            args["radius"] = json!(input.expression("radius")?);
            input.not_applicable(&["definition", "ratio", "sweep"]);
        }
        "ellipse" => add_ellipse(input, &mut args)?,
        _ => input.not_applicable(&["definition", "axis", "radius", "ratio", "sweep"]),
    }
    Ok(PanelRequest::feature(KIND_KEYPOINT_CURVE, args))
}

fn add_ellipse(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let axis = input.axis_or("axis", "origin/axis/z")?;
    args["axis"] = json!(axis.direction);
    args["definition"] = json!(input.choice_as("definition", &DEFINITIONS)?);
    args["ratio"] = json!(input.number("ratio")?);
    args["sweep"] = json!(input.expression("sweep")?);
    input.not_applicable(&["radius"]);
    Ok(())
}

pub(super) fn shape_name_and_points(shape: &KeypointShape) -> (&'static str, Vec<[f64; 3]>) {
    match *shape {
        KeypointShape::Line { start, end } => ("line", vec![start, end]),
        KeypointShape::Arc { start, middle, end } => ("arc", vec![start, middle, end]),
        KeypointShape::Circle { center, .. } => ("circle", vec![center]),
        KeypointShape::Ellipse { points, .. } => ("ellipse", points.to_vec()),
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
    shown.extend(sizes(&shape));
    if let KeypointShape::Ellipse { ratio, sweep, .. } = shape {
        let sizes = [("ratio", number(ratio)), ("sweep", expr_val(sweep, "deg"))];
        shown.extend(panel_map(sizes));
    }
    shown
}

fn sizes(shape: &KeypointShape) -> InitialPanelValues {
    match *shape {
        KeypointShape::Circle { normal, radius, .. } => panel_map([
            ("axis", axis_values([0.0; 3], normal)),
            ("radius", expr_val(radius, "cm")),
        ]),
        KeypointShape::Ellipse {
            by_ends, normal, ..
        } => {
            let definition = DEFINITIONS[usize::from(by_ends)].1;
            panel_map([
                ("definition", shown_choice(&DEFINITIONS, definition)),
                ("axis", axis_values([0.0; 3], normal)),
            ])
        }
        _ => InitialPanelValues::new(),
    }
}
