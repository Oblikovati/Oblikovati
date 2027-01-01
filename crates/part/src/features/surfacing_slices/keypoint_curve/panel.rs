// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Keypoint Curve. The point fields have the order of the curve.
use super::{
    super::{
        curve_edit::KIND_EDIT_CURVE,
        panel_parts::{number, shown_choice},
    },
    DEFINITIONS, KIND_KEYPOINT_CURVE, LINE_ARC, LINE_AT_ANGLE, LINE_MODES, SHAPES,
    chain::{line_arc, polyline},
    keypoint_shape,
};
use crate::{
    feature::surfacing_feature::KeypointShape,
    features::{
        field::{choice, picks, quantity, toggle},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{open_section, prelude::*},
        wire_helpers::wire_err,
    },
};
use serde_json::{Value, json};

const MODE: &str = "mode";

/// Reset keeps the shape, because a command of the ribbon chose it.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| {
        values.retain(|field, value| {
            matches!(field.as_str(), "shape" | MODE) || matches!(value, PanelValue::Selection(_))
        });
    },
};

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section("keypoint_curve", "Keypoint Curve", CURVE_FIELDS),
    open_section(
        "ellipse",
        "New Ellipse Options",
        &[
            choice(
                "definition",
                "Ellipse Definition",
                &[DEFINITIONS[0].0, DEFINITIONS[1].0],
                DEFINITIONS[0].0,
            ),
            quantity("ratio", "Axis Length Ratio", Dimension::Unitless, "0.5"),
            quantity("sweep", "Sweep", Dimension::Angle, "360 deg"),
        ],
    ),
    open_section("control", "Control Options", &[RESET]),
];

const CURVE_FIELDS: &[FieldBlueprint] = &[
    choice(
        "shape",
        "Shape",
        &["Line", "Arc", LINE_ARC, "Circle", "Ellipse"],
        "Line",
    ),
    FieldBlueprint::Choice {
        id: MODE,
        label: "Mode",
        options: &[
            LINE_MODES[0].0,
            LINE_MODES[1].0,
            LINE_MODES[2].0,
            LINE_MODES[3].0,
        ],
        default_selected: LINE_MODES[0].0,
        radio: true,
    },
    picks(
        "reference",
        "Reference Line",
        SelectorKind::Edge,
        1,
        Some(1),
    ),
    picks("points", "Points", SelectorKind::Vertex, 1, None),
    picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
    quantity("radius", "Radius", Dimension::Length, "1 cm"),
    quantity("distance", "Distance", Dimension::Length, "1 cm"),
    quantity("angle", "Angle", Dimension::Angle, "90 deg"),
    quantity("length", "Length", Dimension::Length, "1 cm"),
    toggle("closed", "Close the Polyline", false),
    quantity("degree", "Degree", Dimension::Unitless, "1"),
];

/// The fields of each shape after the shape itself. The first lines are the modes of a line.
const FIELDS: [(&str, &[&str]); 8] = [
    (LINE_MODES[0].0, &[MODE, "points", "degree"]),
    (LINE_MODES[1].0, &[MODE, "points", "closed", "degree"]),
    (LINE_MODES[2].0, &[MODE, "reference", "distance"]),
    (
        LINE_MODES[3].0,
        &[MODE, "reference", "points", "angle", "length", "degree"],
    ),
    ("Arc", &["points"]),
    (LINE_ARC, &["points"]),
    ("Circle", &["points", "axis", "radius"]),
    (
        "Ellipse",
        &["definition", "points", "axis", "ratio", "sweep"],
    ),
];

/// What each mode of a line does, below the modes.
pub(crate) fn modes_note(values: &InitialPanelValues) -> Option<(&'static str, String)> {
    let text = "Line: Draw a single line. Polyline: Draw a series of connected lines (polyline). \
                Parallel Line: Draw a line parallel to a curve. Line at Angle: Draw a line at an \
                angle to a line.";
    is_shown(MODE, values).then(|| (MODE, text.into()))
}

/// The panel shows only the fields of the chosen shape.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let chosen = |id: &str| match values.get(id) {
        Some(PanelValue::Choice(chosen)) => chosen.as_str(),
        _ => "Line",
    };
    let shape = match chosen("shape") {
        "Line" => chosen(MODE),
        shape => shape,
    };
    let fields = FIELDS.iter().find(|(name, _)| *name == shape);
    matches!(field, "shape" | "reset") || fields.is_some_and(|(_, fields)| fields.contains(&field))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let values = input.values().clone();
    let fields = SECTIONS.iter().flat_map(|section| section.fields);
    let hidden = fields.map(|field| field.id());
    let hidden: Vec<_> = hidden.filter(|id| !is_shown(id, &values)).collect();
    input.not_applicable(&hidden);
    match input.choice_as("shape", SHAPES)? {
        "line" => line_request(input),
        "lineArc" => {
            let parts = line_arc(&input.points("points")?);
            let parts = parts.map_err(|cause| wire_err("Line-arc", cause))?;
            let shapes = ["line", "arc"];
            let made = parts.into_iter();
            let made = made.map(|part| json!({ "shape": shapes[part.len() - 2], "points": part }));
            several(made.collect())
        }
        shape => round_request(input, shape),
    }
}

fn line_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as(MODE, &LINE_MODES)?;
    if mode == "parallel" {
        return parallel_request(input);
    }
    let (points, degree) = (input.points("points")?, input.count("degree")?);
    if mode == "polyline" {
        let lines = polyline(&points, input.toggle("closed")?);
        let lines = lines.map_err(|cause| wire_err("Polyline", cause))?;
        let line = |ends| json!({ "shape": "line", "points": ends, "degree": degree });
        return several(lines.into_iter().map(line).collect());
    }
    let mut args = json!({ "shape": mode, "points": points, "degree": degree });
    if mode == LINE_AT_ANGLE {
        args["curve"] = input.curves("reference")?.remove(0);
        args["angle"] = json!(input.expression("angle")?);
        args["length"] = json!(input.expression("length")?);
    }
    Ok(made(args))
}

/// An offset follows its line, thus the two lines stay parallel. A negative distance is the other
/// side.
fn parallel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if input.length_cm("distance")? == 0.0 {
        return Err(input.refuse("distance", "a distance that is not 0"));
    }
    let args = json!({
        "curve": input.curves("reference")?.remove(0),
        "operation": "offset",
        "plane": "xy",
        "distance": input.expression("distance")?,
    });
    Ok(PanelRequest::feature(KIND_EDIT_CURVE, args))
}

fn made(args: Value) -> PanelRequest {
    PanelRequest::feature(KIND_KEYPOINT_CURVE, args)
}

/// One feature for each part of a chain. All of them are one undo step.
fn several(parts: Vec<Value>) -> Result<PanelRequest, DomainError> {
    let mut parts = parts.into_iter().map(made);
    let first = parts.next();
    let first = first.ok_or_else(|| wire_err(KIND_KEYPOINT_CURVE, "one part or more"))?;
    Ok(first.and(parts.collect()))
}

fn round_request(input: &mut PanelInput<'_>, shape: &str) -> Result<PanelRequest, DomainError> {
    let mut args = json!({ "shape": shape, "points": input.points("points")? });
    if shape == "arc" {
        return Ok(made(args));
    }
    args["axis"] = json!(input.axis_or("axis", "origin/axis/z")?.direction);
    match shape {
        "circle" => args["radius"] = json!(input.expression("radius")?),
        _ => {
            args["definition"] = json!(input.choice_as("definition", &DEFINITIONS)?);
            args["ratio"] = json!(input.number("ratio")?);
            args["sweep"] = json!(input.expression("sweep")?);
        }
    }
    Ok(made(args))
}

pub(super) fn shape_name_and_points(shape: &KeypointShape) -> (&'static str, Vec<[f64; 3]>) {
    match *shape {
        KeypointShape::Line { start, end, .. } => ("line", vec![start, end]),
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
    let axis = |normal| ("axis", axis_values([0.0; 3], normal));
    match *shape {
        KeypointShape::Circle { normal, radius, .. } => {
            panel_map([axis(normal), ("radius", expr_val(radius, "cm"))])
        }
        KeypointShape::Ellipse {
            by_ends, normal, ..
        } => {
            let definition = DEFINITIONS[usize::from(by_ends)].1;
            let definition = shown_choice(&DEFINITIONS, definition);
            panel_map([("definition", definition), axis(normal)])
        }
        KeypointShape::Line { degree, .. } => {
            let mode = (MODE, choice_value(LINE_MODES[0].0));
            panel_map([mode, ("degree", number(degree as f64))])
        }
        KeypointShape::Arc { .. } => InitialPanelValues::new(),
    }
}
