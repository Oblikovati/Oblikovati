// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Keypoint Curve. The point fields have the order of the curve.
use super::{
    super::{
        achieved::{self, USED_SPANS, USED_SPANS_ROW},
        curve_edit::KIND_EDIT_CURVE,
        panel_parts::{number, shown_choice},
    },
    ARC_MODES, DEFINITIONS, KIND_KEYPOINT_CURVE, LINE_ARC, LINE_AT_ANGLE, LINE_MODES, RECTANGLE,
    SHAPES,
    arc_modes::{ARC_MODE, ROUND, SIDE, arc_request},
    chain::{Part, line_arc, polyline},
    form_fields::{DEGREE, FORM, FORMS, SPANS, segments, shown_form, with_form},
    keypoint_shape,
    rectangle::rectangle,
};
use crate::{
    feature::surfacing_feature::KeypointShape,
    features::{
        field::{choice, picks, quantity, toggle},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{open_section, prelude::*},
        wire_helpers::wire_err,
    },
    vec3::dist,
};
use serde_json::{Value, json};

const MODE: &str = "mode";
pub(super) const SEGMENTS: &str = "segments";
/// The choice between a radius and a diameter for a circle.
pub(super) const SIZE: &str = "size";
pub(super) const RADIUS: &str = "Radius";
pub(super) const DIAMETER: &str = "Diameter";
pub(super) const TWO_POINT_ARC: &str = ARC_MODES[1].0;
const CONCENTRIC_ARC: &str = ARC_MODES[3].0;

/// Reset keeps the shape, because a command of the ribbon chose it.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| {
        values.retain(|field, value| {
            matches!(field.as_str(), "shape" | MODE | ARC_MODE)
                || matches!(value, PanelValue::Selection(_))
        });
    },
};

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section("keypoint_curve", "Keypoint Curve", CURVE_FIELDS),
    open_section(
        "circle",
        "Circle Options for the keypoint circle",
        &[quantity(SEGMENTS, "Segments", Dimension::Unitless, "1")],
    ),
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
        &["Line", "Arc", LINE_ARC, "Circle", "Ellipse", RECTANGLE],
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
    FieldBlueprint::Choice {
        id: ARC_MODE,
        label: "Arc Mode",
        options: &[
            ARC_MODES[0].0,
            TWO_POINT_ARC,
            ARC_MODES[2].0,
            CONCENTRIC_ARC,
        ],
        default_selected: ARC_MODES[0].0,
        radio: true,
    },
    picks(
        "reference",
        "Reference Line",
        SelectorKind::Curve,
        1,
        Some(1),
    ),
    picks(ROUND, "Arc or Circle", SelectorKind::Edge, 1, Some(1)),
    picks("points", "Points", SelectorKind::Vertex, 1, None),
    picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
    choice(SIZE, "Size", &[RADIUS, DIAMETER], RADIUS),
    quantity("radius", RADIUS, Dimension::Length, "1 cm"),
    quantity("diameter", DIAMETER, Dimension::Length, "2 cm"),
    picks(SIDE, "Side", SelectorKind::Vertex, 0, Some(1)),
    toggle("major", "Major Sweep", false),
    quantity("width", "Width", Dimension::Length, "1 cm"),
    quantity("height", "Height", Dimension::Length, "1 cm"),
    quantity("distance", "Distance", Dimension::Length, "1 cm"),
    quantity("angle", "Angle", Dimension::Angle, "90 deg"),
    quantity("length", "Length", Dimension::Length, "1 cm"),
    toggle("closed", "Close the Polyline", false),
    quantity("degree", "Degree", Dimension::Unitless, "1"),
    choice(
        FORM,
        "Representation",
        &[FORMS[0].0, FORMS[1].0],
        FORMS[0].0,
    ),
    quantity(DEGREE, "Degree", Dimension::Unitless, "6"),
    quantity(SPANS, "Spans", Dimension::Unitless, "1"),
    USED_SPANS_ROW,
];

/// The fields of each shape after the shape itself. Lines and arcs have a line for each mode.
const FIELDS: [(&str, &[&str]); 12] = [
    (LINE_MODES[0].0, &[MODE, "points", "degree"]),
    (LINE_MODES[1].0, &[MODE, "points", "closed", "degree"]),
    (LINE_MODES[2].0, &[MODE, "reference", "distance"]),
    (
        LINE_MODES[3].0,
        &[MODE, "reference", "points", "angle", "length", "degree"],
    ),
    (
        ARC_MODES[0].0,
        &[ARC_MODE, "points", FORM, DEGREE, SPANS, USED_SPANS],
    ),
    (
        TWO_POINT_ARC,
        &[
            ARC_MODE, "points", "axis", "radius", SIDE, "major", FORM, DEGREE, SPANS, USED_SPANS,
        ],
    ),
    (
        ARC_MODES[2].0,
        &[ARC_MODE, "points", FORM, DEGREE, SPANS, USED_SPANS],
    ),
    (
        CONCENTRIC_ARC,
        &[
            ARC_MODE, ROUND, "points", "major", FORM, DEGREE, SPANS, USED_SPANS,
        ],
    ),
    (LINE_ARC, &["points"]),
    (
        "Circle",
        &[
            "points", "axis", SIZE, "radius", "diameter", FORM, DEGREE, SPANS, USED_SPANS, SEGMENTS,
        ],
    ),
    (RECTANGLE, &["points", "axis", "width", "height"]),
    (
        "Ellipse",
        &["definition", "points", "axis", "ratio", "sweep"],
    ),
];

/// What each mode of a line or of an arc does, below the modes.
pub(crate) fn modes_note(values: &InitialPanelValues) -> Option<(&'static str, String)> {
    if is_shown(ARC_MODE, values) {
        let text = "Arc (three point): Draw a three-point arc. Arc (two point): Draw a two-point \
                    arc with a radius, on the side of the pointer. Arc Tangent to Curve: Draw an \
                    arc from the end of a keypoint curve. Concentric Arc: Draw an arc about the \
                    center of an arc or a circle.";
        return Some((ARC_MODE, text.into()));
    }
    let text = "Line: Draw a single line. Polyline: Draw a series of connected lines (polyline). \
                Parallel Line: Draw a line parallel to a curve. Line at Angle: Draw a line at an \
                angle to a line.";
    is_shown(MODE, values).then(|| (MODE, text.into()))
}

/// The panel shows only the fields of the chosen shape.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let shape = match chosen(values, "shape", "Line") {
        "Line" => chosen(values, MODE, LINE_MODES[0].0),
        "Arc" => chosen(values, ARC_MODE, ARC_MODES[0].0),
        shape => shape,
    };
    let fields = FIELDS.iter().find(|(name, _)| *name == shape);
    let has_field = fields.is_some_and(|(_, fields)| fields.contains(&field));
    matches!(field, "shape" | "reset")
        || (has_field && size_is_open(shape, field, values) && achieved::is_shown(field, values))
}

fn chosen<'a>(values: &'a InitialPanelValues, id: &str, first: &'a str) -> &'a str {
    match values.get(id) {
        Some(PanelValue::Choice(chosen)) => chosen,
        _ => first,
    }
}

/// A second point gives the size of a circle or of a rectangle, thus no field gives it.
fn size_is_open(shape: &str, field: &str, values: &InitialPanelValues) -> bool {
    let has_size =
        matches!(values.get("points"), Some(PanelValue::Selection(points)) if points.len() > 1);
    let size = chosen(values, SIZE, RADIUS);
    match (shape, field) {
        ("Circle", "radius") => !has_size && size == RADIUS,
        ("Circle", "diameter") => !has_size && size == DIAMETER,
        ("Circle", SIZE) | (RECTANGLE, "width" | "height") => !has_size,
        _ => true,
    }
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
            several(parts.into_iter().map(part_args).collect())
        }
        "rectangle" => several(rectangle(input)?.into_iter().map(part_args).collect()),
        "arc" => arc_request(input),
        "circle" => circle_request(input),
        _ => ellipse_request(input),
    }
}

/// Two points are a line, and three are an arc.
fn part_args(part: Part) -> Value {
    let shape = ["line", "arc"][part.len() - 2];
    json!({ "shape": shape, "points": part })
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

/// The second point, when there is one, is a place on the circle.
fn circle_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let points = input.points("points")?;
    let radius = circle_radius(input, &points)?;
    let axis = input.axis_or("axis", "origin/axis/z")?.direction;
    if input.count(SEGMENTS)? > 1 {
        return circle_of_arcs(input, points[0], axis, &radius);
    }
    let args = json!({
        "shape": "circle",
        "points": &points[..1],
        "axis": axis,
        "radius": radius,
    });
    with_form(input, args).map(made)
}

/// The radius as an expression. Checks that there is a center.
fn circle_radius(input: &mut PanelInput<'_>, points: &[[f64; 3]]) -> Result<String, DomainError> {
    let is_diameter = points.len() == 1 && input.choice(SIZE)? == DIAMETER;
    Ok(match *points {
        [center, place] => format!("{} cm", dist(center, place)),
        [_] if is_diameter => format!("{} cm", input.length_cm("diameter")? / 2.0),
        [_] => input.expression("radius")?,
        _ => return Err(input.refuse("points", "the center, and one place on the circle or none")),
    })
}

fn circle_of_arcs(
    input: &mut PanelInput<'_>,
    center: [f64; 3],
    axis: [f64; 3],
    radius: &str,
) -> Result<PanelRequest, DomainError> {
    let radius = eval_length_expr_cm(input.doc, radius, "radius", 0.0)?;
    let arcs = segments(center, axis, radius, input.count(SEGMENTS)?);
    let arcs = arcs.map_err(|cause| wire_err("Circle", cause))?;
    let arcs = arcs
        .into_iter()
        .map(|arc| with_form(input, part_args(arc.to_vec())));
    several(arcs.collect::<Result<_, _>>()?)
}

fn ellipse_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(made(json!({
        "shape": "ellipse",
        "points": input.points("points")?,
        "axis": input.axis_or("axis", "origin/axis/z")?.direction,
        "definition": input.choice_as("definition", &DEFINITIONS)?,
        "ratio": input.number("ratio")?,
        "sweep": input.expression("sweep")?,
    })))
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
    shown.extend(sizes(&shape).into_iter().chain(shown_form(def)));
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
