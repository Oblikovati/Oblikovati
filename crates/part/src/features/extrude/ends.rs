// SPDX-License-Identifier: GPL-2.0-only
//! Where the extrusion of the panel starts, and where each of its sides ends (#4424, #4425).
use super::direction::{self, ASYMMETRIC};
use crate::document::PartDocument;
use crate::feature::sketch_prism::{
    ExtrudeEndCondition, SketchPrismDefinition, SketchPrismExtent, SketchPrismRecipe,
};
use crate::features::{
    field::{NEW_SOLID, choice, picks, quantity, size, toggle},
    panel_input::{PanelInput, point_text},
    panel_values::{body_values, choice_value, length_value},
    shown_fields::missing_selection,
    spec::{FieldBlueprint, InitialPanelValues, expr_val, panel_map, sel_val},
    wire_helpers::dto::format_plane_ref,
};
use crate::kernel::body_queries::hex_key;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Map, Value, json};

const SKETCH_PLANE: &str = "Sketch Plane";
const REFERENCE: &str = "Reference";
const TO_BODY: &str = "To Body";
const TO_NEXT: &str = "To Next";

pub(super) const START: FieldBlueprint =
    choice("start", "From", &[SKETCH_PLANE, REFERENCE], SKETCH_PLANE);
pub(super) const START_PLANE: FieldBlueprint = picks(
    "from_face",
    "Start Plane",
    SelectorKind::WorkPlane,
    0,
    Some(1),
);
pub(super) const EXTENT: FieldBlueprint = choice(
    "extent",
    "Extent",
    &[
        "Distance",
        "Through All",
        TO_NEXT,
        "To Face",
        "Offset From Face",
        TO_BODY,
    ],
    "Distance",
);
/// The end is the first place where the extrusion touches this body (#4432).
pub(super) const END_BODY: FieldBlueprint =
    picks("to_body", "End Body", SelectorKind::Body, 0, Some(1));
pub(super) const SECOND_BODY: FieldBlueprint =
    picks("to_body2", "End Body B", SelectorKind::Body, 0, Some(1));
pub(super) const END_FACE: FieldBlueprint =
    picks("to_face", "End Face", SelectorKind::Boundary, 0, Some(1));
pub(super) const OFFSET: FieldBlueprint = size("offset", "Offset", Dimension::Length, "10 mm");
pub(super) const REVERSE_OFFSET: FieldBlueprint = toggle("reverse_offset", "Reverse Offset", false);
pub(super) const SECOND_EXTENT: FieldBlueprint = choice(
    "extent2",
    "Extent B",
    &["Distance", "Through All", TO_NEXT, "To Face", TO_BODY],
    "Distance",
);
pub(super) const SECOND_FACE: FieldBlueprint =
    picks("to_face2", "End Face B", SelectorKind::Boundary, 0, Some(1));
pub(super) const SECOND_TAPER: FieldBlueprint =
    quantity("taper2", "Taper B", Dimension::Angle, "0 deg");

/// The fields and the arguments of one side.
struct Side {
    extent: &'static str,
    distance: &'static str,
    face: &'static str,
    body: &'static str,
    args: [&'static str; 5],
}

const FIRST: Side = Side {
    extent: "extent",
    distance: "distance",
    face: "to_face",
    body: "to_body",
    args: ["extent", "distance", "toFace", "toVertexGeom", "toBody"],
};
const SECOND: Side = Side {
    extent: "extent2",
    distance: "distance2",
    face: "to_face2",
    body: "to_body2",
    args: [
        "extent2",
        "distance2",
        "toFace2",
        "toVertexGeom2",
        "toBody2",
    ],
};
const ENDS: &[(&str, &str)] = &[
    ("Distance", "distance"),
    ("Through All", "through-all"),
    (TO_NEXT, "to-next"),
    ("To Face", "to-face"),
    ("Offset From Face", "offset-from-surface"),
    (TO_BODY, "to-body"),
];

/// The value of a choice; a field without a value has its default.
fn chosen<'a>(values: &'a InitialPanelValues, field: &str, default: &'a str) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Choice(choice)) if !choice.is_empty() => choice,
        _ => default,
    }
}

/// Two references give the start and the end, thus there is no direction to choose.
fn is_between(values: &InitialPanelValues) -> bool {
    chosen(values, "start", "") == REFERENCE && chosen(values, "extent", "") == "To Face"
}

fn is_asymmetric(values: &InitialPanelValues) -> bool {
    chosen(values, "direction", "") == ASYMMETRIC && !is_between(values)
}

/// If the panel shows a field for the choices of the user.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let first = chosen(values, "extent", "Distance");
    let second = chosen(values, "extent2", "Distance");
    match field {
        "from_face" => chosen(values, "start", "") == REFERENCE,
        "direction" => !is_between(values),
        "distance" => first == "Distance",
        "to_face" => matches!(first, "To Face" | "Offset From Face"),
        "to_body" => matches!(first, TO_BODY | TO_NEXT),
        "offset" | "reverse_offset" => first == "Offset From Face",
        "extent2" | "taper2" | "swap_sides" => is_asymmetric(values),
        "distance2" => is_asymmetric(values) && second == "Distance",
        "to_face2" => is_asymmetric(values) && second == "To Face",
        "to_body2" => is_asymmetric(values) && matches!(second, TO_BODY | TO_NEXT),
        "flip_side" => chosen(values, "boolean", "") == "Cut",
        "solids" => chosen(values, "boolean", "") != NEW_SOLID,
        _ => true,
    }
}

/// To Next finds the next body itself when the user does not select one.
fn has_optional_body(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        "to_body" => chosen(values, "extent", "") == TO_NEXT,
        "to_body2" => chosen(values, "extent2", "") == TO_NEXT,
        _ => false,
    }
}

const A_FACE: &str = "Select Face or a different reference";

/// A visible selector of a start or an end that has no reference.
pub(crate) fn missing_face(field: &str, values: &InitialPanelValues) -> Option<String> {
    let (label, expected) = match field {
        "from_face" => ("Start Plane", A_FACE),
        "to_face" => ("End Face", A_FACE),
        "to_face2" => ("End Face B", A_FACE),
        "to_body" => ("End Body", "Select Body"),
        "to_body2" => ("End Body B", "Select Body"),
        _ => return None,
    };
    let is_needed = is_shown(field, values) && !has_optional_body(field, values);
    let is_missing = is_needed && missing_selection(field, values);
    is_missing.then(|| format!("{label}: {expected}, got 0 of 1"))
}

/// The arguments for the start, the two ends, the direction, and the tapers.
pub(super) fn arguments(input: &mut PanelInput<'_>) -> Result<Map<String, Value>, DomainError> {
    let mut args = side(input, &FIRST)?;
    start_plane(input, &mut args)?;
    let taper = input.nonzero_expression("taper")?;
    args.extend(taper.map(|taper| ("taper".into(), json!(taper))));
    if args["extent"] == "from-to" {
        input.not_applicable(&["direction"]);
        without_second_side(input);
        return Ok(args);
    }
    match direction::argument(input)? {
        Some(ASYMMETRIC) => second_side(input, &mut args)?,
        direction => {
            without_second_side(input);
            args.extend(direction.map(|name| ("direction".into(), json!(name))));
        }
    }
    Ok(args)
}

/// A start at a reference changes the name of the extent.
fn start_plane(
    input: &mut PanelInput<'_>,
    args: &mut Map<String, Value>,
) -> Result<(), DomainError> {
    let start = input.choice_as("start", &[(SKETCH_PLANE, ""), (REFERENCE, REFERENCE)])?;
    if start.is_empty() {
        input.not_applicable(&["from_face"]);
        return Ok(());
    }
    let extent = match args["extent"].as_str() {
        Some("distance") => "distance-from-face",
        Some("to-face") => "from-to",
        _ => return Err(input.refuse("start", "the extent Distance, or ToFace with a plane")),
    };
    args.insert("extent".into(), json!(extent));
    args.insert("fromFace".into(), json!(input.plane_ref("from_face")?));
    Ok(())
}

fn without_second_side(input: &mut PanelInput<'_>) {
    input.not_applicable(&["extent2", "distance2", "to_face2", "to_body2", "taper2"]);
}

fn second_side(
    input: &mut PanelInput<'_>,
    args: &mut Map<String, Value>,
) -> Result<(), DomainError> {
    let second = side(input, &SECOND)?;
    let from_distance = matches!(
        args["extent"].as_str(),
        Some("distance" | "distance-from-face")
    );
    if from_distance && second["extent2"] == "distance" {
        args.insert("secondDistance".into(), second["distance2"].clone());
    } else {
        args.extend(second);
    }
    let taper = input.expression("taper2")?;
    let is_tapered = args.contains_key("taper") || input.nonzero_expression("taper2")?.is_some();
    // Without this argument the second side has the taper of the first one.
    args.extend(is_tapered.then(|| ("secondTaper".into(), json!(taper))));
    Ok(())
}

fn side(input: &mut PanelInput<'_>, side: &Side) -> Result<Map<String, Value>, DomainError> {
    let extent = input.choice_as(side.extent, ENDS)?;
    let (used, mut args) = end_field(input, side, extent)?;
    // A point as the target gives its own extent.
    args.entry(side.args[0]).or_insert_with(|| json!(extent));
    leave_out_other_fields(input, side, used);
    if side.extent == FIRST.extent {
        args.extend(offset(input, extent)?);
    }
    Ok(args)
}

/// The field that gives the place of the end, and its argument.
fn end_field(
    input: &mut PanelInput<'_>,
    side: &Side,
    extent: &str,
) -> Result<(&'static str, Map<String, Value>), DomainError> {
    let [_, distance, _, _, body] = side.args;
    let argument = |name: &str, value| Map::from_iter([(name.to_owned(), json!(value))]);
    let field = side.distance;
    Ok(match extent {
        "distance" => (field, argument(distance, input.expression(field)?)),
        "to-body" => {
            let key = hex_key(&input.single_body(side.body)?);
            (side.body, argument(body, key))
        }
        "to-next" => (side.body, selected_next_body(input, side)?),
        "to-face" | "offset-from-surface" => (side.face, target(input, side)?),
        _ => ("", Map::new()),
    })
}

/// To Next with a selected body ends at the first face of that body (#4432).
fn selected_next_body(
    input: &mut PanelInput<'_>,
    side: &Side,
) -> Result<Map<String, Value>, DomainError> {
    let [extent, _, _, _, body] = side.args;
    let Some(key) = input.body_keys(side.body)?.into_iter().next() else {
        return Ok(Map::new());
    };
    Ok(Map::from_iter([
        (extent.to_owned(), json!("to-body")),
        (body.to_owned(), json!(key)),
    ]))
}

/// An end reads one of the three fields of its side at most.
fn leave_out_other_fields(input: &mut PanelInput<'_>, side: &Side, used: &str) {
    for field in [side.distance, side.face, side.body] {
        if field != used {
            input.not_applicable(&[field]);
        }
    }
}

fn offset(input: &mut PanelInput<'_>, extent: &str) -> Result<Map<String, Value>, DomainError> {
    if extent != "offset-from-surface" {
        input.not_applicable(&["offset", "reverse_offset"]);
        return Ok(Map::new());
    }
    let mut args = Map::from_iter([("offset".to_owned(), json!(input.expression("offset")?))]);
    let is_reversed = input.toggle("reverse_offset")?;
    args.extend(is_reversed.then(|| ("reverseOffset".to_owned(), json!(true))));
    Ok(args)
}

/// A point gives the plane through it that is parallel to the sketch.
fn target(input: &mut PanelInput<'_>, side: &Side) -> Result<Map<String, Value>, DomainError> {
    let [extent_arg, _, face_arg, vertex_arg, _] = side.args;
    let item = input.single_pick(side.face)?;
    let is_point = item.contains(',') || item.trim_start_matches("origin/").starts_with("point/");
    if !is_point {
        let face = input.plane_ref(side.face)?;
        return Ok(Map::from_iter([(face_arg.to_owned(), json!(face))]));
    }
    if input.choice_as(side.extent, ENDS)? != "to-face" {
        return Err(input.refuse(side.face, "a face or a plane for an offset"));
    }
    let points = input.points(side.face)?;
    Ok(Map::from_iter([
        (extent_arg.to_owned(), json!("to-vertex")),
        (vertex_arg.to_owned(), json!(points[0])),
    ]))
}

fn shown_extent(
    extent: &SketchPrismExtent,
    depth: PanelValue,
    doc: &PartDocument,
) -> InitialPanelValues {
    match extent {
        SketchPrismExtent::DistanceFromPlane { from } => shown_from_distance(from, depth),
        SketchPrismExtent::ToFace { to } => shown_face(&FIRST, to),
        SketchPrismExtent::FromTo { from, to } => shown_from_to(from, to),
        SketchPrismExtent::Directional { first, second } => {
            shown_directional(first, second.as_ref(), doc)
        }
        SketchPrismExtent::ThroughAll { .. } => {
            panel_map([("extent", choice_value("Through All"))])
        }
    }
}

fn shown_from_distance(
    from: &crate::feature::work_plane::WorkPlaneReference,
    depth: PanelValue,
) -> InitialPanelValues {
    let mut values = shown_start(from);
    values.insert("distance".into(), depth);
    values
}

fn shown_from_to(
    from: &crate::feature::work_plane::WorkPlaneReference,
    to: &crate::feature::work_plane::WorkPlaneReference,
) -> InitialPanelValues {
    let mut values = shown_start(from);
    values.extend(shown_face(&FIRST, to));
    values
}

fn shown_directional(
    first: &ExtrudeEndCondition,
    second: Option<&ExtrudeEndCondition>,
    doc: &PartDocument,
) -> InitialPanelValues {
    let mut values = shown_side(&FIRST, first, doc);
    if let Some(end) = second {
        values.extend(shown_side(&SECOND, end, doc));
    }
    values
}

/// The panel values for the start and the ends of an existing extrusion.
///
/// A form that the panel does not have becomes the nearest choice; the edit then finds a different
/// feature and refuses.
pub(super) fn shown(recipe: &SketchPrismRecipe, doc: &PartDocument) -> InitialPanelValues {
    let depth = length_value(&recipe.displacement[2], doc);
    let mut values = match &recipe.extent {
        None => panel_map([("distance", depth)]),
        Some(extent) => shown_extent(extent, depth, doc),
    };
    if let Some(second) = recipe.second_depth.as_ref() {
        values.insert("distance2".into(), length_value(second, doc));
    }
    values
}

fn shown_start(plane: &crate::feature::work_plane::WorkPlaneReference) -> InitialPanelValues {
    InitialPanelValues::from([
        ("start".into(), choice_value(REFERENCE)),
        ("from_face".into(), sel_val(vec![format_plane_ref(plane)])),
    ])
}

/// The name of the first end when the model limits it. An end at a depth gives `None`.
/// Example: an extrusion through all its target body gives `Some("Through All")`.
pub(crate) fn end_without_depth(prism: &SketchPrismDefinition) -> Option<&'static str> {
    match prism.recipe().extent.as_ref()? {
        SketchPrismExtent::DistanceFromPlane { .. } => None,
        SketchPrismExtent::ToFace { .. } | SketchPrismExtent::FromTo { .. } => Some("To Face"),
        SketchPrismExtent::ThroughAll { .. } => Some("Through All"),
        SketchPrismExtent::Directional { first, .. } => match first {
            ExtrudeEndCondition::Blind { .. } => None,
            ExtrudeEndCondition::UpToNext => Some("To Next"),
            ExtrudeEndCondition::OffsetFromSurface { .. } => Some("Offset From Face"),
            ExtrudeEndCondition::UpToSurface { .. } | ExtrudeEndCondition::UpToVertex { .. } => {
                Some("To Face")
            }
            ExtrudeEndCondition::ThroughAll => Some("Through All"),
            ExtrudeEndCondition::UpToBody { .. } => Some(TO_BODY),
        },
    }
}

fn shown_face(
    side: &Side,
    face: &crate::feature::work_plane::WorkPlaneReference,
) -> InitialPanelValues {
    InitialPanelValues::from([
        (side.extent.into(), choice_value("To Face")),
        (side.face.into(), sel_val(vec![format_plane_ref(face)])),
    ])
}

fn shown_offset_side(
    side: &Side,
    target: &crate::feature::work_plane::WorkPlaneReference,
    offset: &crate::feature::work_geometry::DatumLength,
    reverse_offset: bool,
    doc: &PartDocument,
) -> InitialPanelValues {
    let mut values = shown_face(side, target);
    values.insert(side.extent.into(), choice_value("Offset From Face"));
    values.extend(shown_offset(offset, reverse_offset, doc));
    values
}

fn shown_side(side: &Side, end: &ExtrudeEndCondition, doc: &PartDocument) -> InitialPanelValues {
    let named = |name| (side.extent, choice_value(name));
    match end {
        ExtrudeEndCondition::Blind { distance } => {
            let distance = length_value(distance, doc);
            panel_map([named("Distance"), (side.distance, distance)])
        }
        ExtrudeEndCondition::UpToNext => panel_map([named("To Next")]),
        ExtrudeEndCondition::UpToSurface { target } => shown_face(side, target),
        ExtrudeEndCondition::UpToVertex { point } => shown_vertex_side(side, *point),
        ExtrudeEndCondition::OffsetFromSurface {
            target,
            offset,
            reverse_offset,
        } => shown_offset_side(side, target, offset, *reverse_offset, doc),
        ExtrudeEndCondition::ThroughAll => panel_map([named("Through All")]),
        ExtrudeEndCondition::UpToBody { body_key } => shown_body_side(side, body_key),
    }
}

fn shown_body_side(side: &Side, body_key: &Option<Vec<u8>>) -> InitialPanelValues {
    panel_map([
        (side.extent, choice_value(TO_BODY)),
        (side.body, body_values(body_key)),
    ])
}

fn shown_vertex_side(side: &Side, point: [f64; 3]) -> InitialPanelValues {
    panel_map([
        (side.extent, choice_value("To Face")),
        (side.face, sel_val(vec![point_text(point)])),
    ])
}

/// Exchange the distances, the ends, and the tapers of the two sides.
pub(super) fn swap_sides(values: &mut InitialPanelValues) {
    let defaults = [
        ("extent", "extent2", choice_value("Distance")),
        ("distance", "distance2", expr_val(10.0, "mm")),
        ("to_face", "to_face2", sel_val(Vec::new())),
        ("to_body", "to_body2", sel_val(Vec::new())),
        ("taper", "taper2", expr_val(0.0, "deg")),
    ];
    for (first, second, default) in defaults {
        let one = values.remove(first).unwrap_or_else(|| default.clone());
        let other = values.remove(second).unwrap_or(default);
        values.insert(first.into(), other);
        values.insert(second.into(), one);
    }
}

fn shown_offset(
    offset: &crate::feature::work_geometry::DatumLength,
    is_reversed: bool,
    doc: &PartDocument,
) -> InitialPanelValues {
    InitialPanelValues::from([
        ("offset".into(), length_value(offset, doc)),
        ("reverse_offset".into(), PanelValue::Toggle(is_reversed)),
    ])
}
