// SPDX-License-Identifier: GPL-2.0-only
//! `objectTransforms.set`: the request for the tools Set Pivot and Center Pivot (#4405).

use super::center::{CV_BOX, CV_CENTROID, GEOMETRY_BOX};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        surfacing_slices::zero_transforms::transforms_of,
        wire_ext::{decode_json, encode_json},
        wire_helpers::{parse_length_str_cm, wire_err},
    },
    locators::{body_of_key, keyed_bodies},
};
use oblikovati_api::wire::{
    METHOD_OBJECT_TRANSFORMS_SET as SET, ObjectTransformsResult, ObjectTransformsSetArgs,
};
use oblikovati_foundation::DomainError;

const SET_PIVOT: &str = "setPivot";
const CENTER_PIVOT: &str = "centerPivot";
/// The name of each method in a request and in the panel. The first one is the usual one.
const METHODS: [(&str, &str); 3] = [
    ("cvCentroid", CV_CENTROID),
    ("cvBoundingBox", CV_BOX),
    ("geometryBoundingBox", GEOMETRY_BOX),
];

/// Answer `objectTransforms.set` with the transforms of the bodies after the change.
pub(crate) fn set_object_transforms(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ObjectTransformsSetArgs = decode_json(SET, json)?;
    check_operation(&args.operation)?;
    refuse_idle_options(&args)?;
    let moves = moved_pivots(&args)?;
    let part = eval.evaluate(doc)?;
    for (body, place) in new_places(doc, &part, &args)? {
        doc.move_object_pivots(&part, moves, (body, place))?;
    }
    let part = eval.evaluate(doc)?;
    let keys = args.body_keys.unwrap_or_default();
    encode_json(&ObjectTransformsResult {
        transforms: Some(transforms_of((doc, &part), &keys)?),
    })
}

fn check_operation(operation: &str) -> Result<(), DomainError> {
    if [SET_PIVOT, CENTER_PIVOT].contains(&operation) {
        return Ok(());
    }
    let expected = format!("{SET_PIVOT:?} or {CENTER_PIVOT:?}; an object has no own axes yet");
    Err(wire_err(format!("operation {operation:?}"), expected))
}

/// An option that the operation does not read is refused, because it has no effect.
fn refuse_idle_options(args: &ObjectTransformsSetArgs) -> Result<(), DomainError> {
    let point = args.point.as_deref().unwrap_or_default();
    let rotation = args.rotation.as_deref().unwrap_or_default();
    let uv = args.source_uv.as_deref().unwrap_or_default();
    let read_by = |operation| args.operation == operation;
    let options = [
        ("point", !point.is_empty(), read_by(SET_PIVOT)),
        ("method", !args.method.is_empty(), read_by(CENTER_PIVOT)),
        ("axes", !args.axes.is_empty(), false),
        ("rotation", !rotation.is_empty(), false),
        ("source", args.source.is_some(), false),
        ("sourceUv", !uv.is_empty(), false),
    ];
    let idle = options.iter().find(|(_, given, read)| *given && !read);
    idle.map_or(Ok(()), |(name, ..)| Err(idle_option(name, args)))
}

fn idle_option(name: &str, args: &ObjectTransformsSetArgs) -> DomainError {
    let value = serde_json::to_value(args).unwrap_or_default();
    let subject = format!("{name} {}", value[name]);
    wire_err(subject, format!("no {name} for {:?}", args.operation))
}

/// Whether the rotate pivot, the scale pivot and the handle move.
fn moved_pivots(args: &ObjectTransformsSetArgs) -> Result<[bool; 3], DomainError> {
    let switches = [&args.rotate_pivot, &args.scale_pivot, &args.move_handle];
    let moves = switches.map(|switch| switch.as_deref().copied().unwrap_or(true));
    if moves[0] || moves[1] {
        return Ok(moves);
    }
    let expected = "one of them or the two of them true";
    Err(wire_err("rotatePivot false, scalePivot false", expected))
}

/// The number of each body, and the place in cm where its pivots go.
fn new_places(
    doc: &PartDocument,
    part: &EvaluatedPart,
    args: &ObjectTransformsSetArgs,
) -> Result<Vec<(usize, [f64; 3])>, DomainError> {
    let bodies = body_numbers(part, args.body_keys.as_deref().unwrap_or_default())?;
    if args.operation == SET_PIVOT {
        let place = typed_point(doc, args.point.as_deref().unwrap_or_default())?;
        return Ok(bodies.into_iter().map(|body| (body, place)).collect());
    }
    let method = center_method(&args.method)?;
    let centers = bodies.into_iter();
    let centers = centers.map(|body| Ok((body, part.object_center(doc, body, method)?)));
    centers.collect()
}

fn body_numbers(part: &EvaluatedPart, keys: &[String]) -> Result<Vec<usize>, DomainError> {
    if keys.is_empty() {
        return Err(wire_err("bodyKeys []", "one or more keys of bodies"));
    }
    let bodies = keyed_bodies(part)?;
    let numbers = keys.iter().map(|key| {
        let wanted = &body_of_key(&bodies, "bodyKeys", key)?.key;
        // The key comes from the list, thus it has a place there.
        let place = bodies.iter().position(|body| body.key == *wanted);
        Ok(place.unwrap_or_default())
    });
    numbers.collect()
}

fn typed_point(doc: &PartDocument, typed: &[String]) -> Result<[f64; 3], DomainError> {
    let refused = || wire_err(format!("point {typed:?}"), "three lengths: X, Y and Z");
    let typed: &[String; 3] = typed.try_into().map_err(|_| refused())?;
    let mut place = [0.0; 3];
    for (at, text) in place.iter_mut().zip(typed) {
        *at = parse_length_str_cm(doc, "point", text)?.ok_or_else(refused)?;
    }
    Ok(place)
}

fn center_method(name: &str) -> Result<&'static str, DomainError> {
    let name = if name.is_empty() { METHODS[0].0 } else { name };
    let found = METHODS.iter().find(|(wire, _)| *wire == name);
    let expected = || format!("one of {:?}", METHODS.map(|(wire, _)| wire));
    let found = found.ok_or_else(|| wire_err(format!("method {name:?}"), expected()))?;
    Ok(found.1)
}
