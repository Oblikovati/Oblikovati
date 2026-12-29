// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of `directEdit`.
//!
//! The contract has no body argument, so an operation without faces acts on the body of `bodyKey`
//! or `bodyIndex`, or on the only solid of the part.
use crate::{
    eval::EvaluatedPart,
    feature::direct_edit::{
        DirectEditCoordinateMode, DirectEditDefinition, DirectEditOperation,
        DirectEditOperationKind, DirectEditScaleMode, DirectEditSelectionFilter,
    },
    features::{
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{contract_args, require_unused, vector_arg},
        selection::{face_selection, find_body_by_key},
        spec::prelude::*,
        wire_helpers::{json_opt_angle_rad, json_opt_length_cm},
    },
    tolerances::DIRECTION_TOL,
    vec3::{add, norm},
};
use oblikovati_api::wire::featureargs::DirectEdit;

type Faces = Vec<Vec<u8>>;

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["bodyIndex"],
    number: &["scale", "scaleX", "scaleY", "scaleZ"],
    text: &["distance", "angle", "bodyKey"],
    list: &[
        "faceRefs",
        "translation",
        "direction",
        "axisPoint",
        "axisDir",
        "base",
    ],
    choice: &[
        ("operation", &["move", "size", "rotate", "delete", "scale"]),
        ("scaleMode", &["uniform", "non-uniform"]),
        ("coordinate", &["local", "world"]),
    ],
    ..NO_ARGS
};

/// The value arguments, and the operations that use each.
const VALUES: &[(&str, &[&str])] = &[
    ("translation", &["move"]),
    ("direction", &["move"]),
    ("distance", &["move", "size"]),
    ("axisPoint", &["rotate"]),
    ("axisDir", &["rotate"]),
    ("angle", &["rotate"]),
    ("coordinate", &["rotate"]),
    ("scale", &["scale"]),
    ("scaleMode", &["scale"]),
    ("scaleX", &["scale"]),
    ("scaleY", &["scale"]),
    ("scaleZ", &["scale"]),
    ("base", &["scale"]),
];

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: DirectEdit = contract_args(v, featureargs::KIND_DIRECT_EDIT)?;
    check_unused_direct_edit_args(v, args.operation.trim())?;
    let (body, faces) = target(doc, eval, v, &args)?;
    let mut kind = operation_kind(doc, v, args, faces)?;
    place_local_axis(&eval.evaluate(doc)?, &body, &mut kind)?;
    let op = DirectEditOperation {
        name: format!("{}1", kind.mode().label()),
        kind,
    };
    let def = DirectEditDefinition::new(body, vec![op]).map_err(|c| wire_err("directEdit", c))?;
    Ok((
        json_name(v, "Direct Edit"),
        PartFeatureDefinition::DirectEdit(Box::new(def)),
    ))
}

/// The local system has the directions of the part and its origin at the center of mass of the
/// body. The recipe keeps the axis in the part, as it did before `local` had an effect, thus a
/// file does not change when it opens (#4432).
fn place_local_axis(
    part: &EvaluatedPart,
    body: &[u8],
    kind: &mut DirectEditOperationKind,
) -> Result<(), DomainError> {
    let DirectEditOperationKind::Rotate {
        coordinate: DirectEditCoordinateMode::Local,
        origin,
        ..
    } = kind
    else {
        return Ok(());
    };
    let solid = find_body_by_key(part, body, "directEdit body")?;
    let center = solid.centroid(part.scope(), part.document_guid());
    *origin = add(*origin, center.map_err(|c| wire_err("directEdit", c))?);
    Ok(())
}

fn check_unused_direct_edit_args(v: &Value, name: &str) -> Result<(), DomainError> {
    let unused: Vec<_> = VALUES
        .iter()
        .filter(|(_, users)| !users.contains(&name))
        .map(|(key, _)| *key)
        .collect();
    require_unused(v, &unused, &format!("directEdit {name}"))
}

fn operation_kind(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
    faces: Faces,
) -> Result<DirectEditOperationKind, DomainError> {
    match args.operation.trim() {
        "move" => move_by(doc, v, args, faces),
        "size" => size_by(doc, v, faces),
        "rotate" => rotate(doc, v, args, faces),
        "delete" => Ok(DirectEditOperationKind::Delete { faces }),
        "scale" => scale(v, args),
        other => Err(wire_err(
            format!("directEdit operation {other:?}"),
            "move, size, rotate, delete, or scale",
        )),
    }
}

fn size_by(
    doc: &PartDocument,
    v: &Value,
    faces: Faces,
) -> Result<DirectEditOperationKind, DomainError> {
    let offset = distance(doc, v)?;
    Ok(DirectEditOperationKind::Size { faces, offset })
}

fn check_face_count(mode: &str, count: usize) -> Result<(), DomainError> {
    let subj = format!("directEdit {mode} with {count} faces");
    let uses_faces = matches!(mode, "delete" | "move" | "size" | "rotate");
    if uses_faces && count == 0 && !matches!(mode, "move" | "rotate") {
        return Err(wire_err(subj, "at least one face"));
    }
    if !uses_faces && count > 0 {
        return Err(wire_err(
            subj,
            "no faces; only move, size, rotate, and delete use faces",
        ));
    }
    Ok(())
}

fn target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &DirectEdit,
) -> Result<(Vec<u8>, Faces), DomainError> {
    let faces = decode_wire_refs(args.face_refs.as_deref(), "directEdit faceRefs")?;
    check_face_count(args.operation.trim(), faces.len())?;
    if faces.is_empty() {
        return resolve_solid_target_body(doc, eval, v, "directEdit body").map(|b| (b, faces));
    }
    face_selection(&eval.evaluate(doc)?, faces, None, "directEdit").map(|p| (p.body, p.keys))
}

fn move_by(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
    faces: Faces,
) -> Result<DirectEditOperationKind, DomainError> {
    let translation = move_translation(doc, v, args)?;
    let filter = if faces.is_empty() {
        DirectEditSelectionFilter::Solids
    } else {
        DirectEditSelectionFilter::Faces
    };
    Ok(DirectEditOperationKind::Move {
        filter,
        faces,
        translation,
    })
}

fn move_translation(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
) -> Result<[f64; 3], DomainError> {
    if let Some(translation) = vector_arg(args.translation, "directEdit translation")? {
        require_unused(v, &["direction", "distance"], "directEdit translation:")?;
        return Ok(translation);
    }
    let direction = unit(args.direction, "directEdit direction")?;
    let dist = distance(doc, v)?;
    Ok(direction.map(|part| part * dist))
}

fn distance(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    let distance = json_opt_length_cm(doc, v, "distance")?;
    distance.ok_or_else(|| wire_err("directEdit distance", "a length"))
}

fn unit(raw: Option<Vec<f64>>, subject: &str) -> Result<[f64; 3], DomainError> {
    let given = vector_arg(raw, subject)?;
    let vector = given.ok_or_else(|| wire_err(subject, "a direction of three numbers"))?;
    let length = norm(vector);
    match length > DIRECTION_TOL {
        true => Ok(vector.map(|part| part / length)),
        false => Err(wire_err(
            format!("{subject} {vector:?}"),
            "a direction that is not zero",
        )),
    }
}

fn coordinate_mode(v: &Value) -> DirectEditCoordinateMode {
    match v.get("coordinate").and_then(Value::as_str) {
        Some("local") => DirectEditCoordinateMode::Local,
        _ => DirectEditCoordinateMode::World,
    }
}

fn selection_filter(faces: &[Vec<u8>]) -> DirectEditSelectionFilter {
    match faces.is_empty() {
        true => DirectEditSelectionFilter::Solids,
        false => DirectEditSelectionFilter::Faces,
    }
}

fn rotate(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
    faces: Faces,
) -> Result<DirectEditOperationKind, DomainError> {
    let origin = vector_arg(args.axis_point, "directEdit axisPoint")?
        .ok_or_else(|| wire_err("directEdit axisPoint", "a point in cm"))?;
    let angle_deg = json_opt_angle_rad(doc, v, "angle")?
        .ok_or_else(|| wire_err("directEdit angle", "an angle"))?
        .to_degrees();
    Ok(DirectEditOperationKind::Rotate {
        filter: selection_filter(&faces),
        faces,
        coordinate: coordinate_mode(v),
        origin,
        axis: unit(args.axis_dir, "directEdit axisDir")?,
        angle_deg,
    })
}

fn scale_axis(v: &Value, key: &str, fallback: f64) -> Result<f64, DomainError> {
    let val = v.get(key).and_then(Value::as_f64).unwrap_or(fallback);
    if val.is_finite() && val > 0.0 {
        return Ok(val);
    }
    Err(wire_err(
        format!("directEdit {key} {val}"),
        "a factor of more than zero",
    ))
}

fn scale_factors(
    v: &Value,
    mode: DirectEditScaleMode,
    factor: f64,
) -> Result<[f64; 3], DomainError> {
    match mode {
        DirectEditScaleMode::Uniform => Ok([factor; 3]),
        DirectEditScaleMode::NonUniform => Ok([
            scale_axis(v, "scaleX", factor)?,
            scale_axis(v, "scaleY", factor)?,
            scale_axis(v, "scaleZ", factor)?,
        ]),
    }
}

fn parse_scale_mode(v: &Value) -> DirectEditScaleMode {
    match v.get("scaleMode").and_then(Value::as_str) {
        Some("non-uniform") => DirectEditScaleMode::NonUniform,
        _ => DirectEditScaleMode::Uniform,
    }
}

fn scale(v: &Value, args: DirectEdit) -> Result<DirectEditOperationKind, DomainError> {
    let factor = args.scale;
    if !(factor.is_finite() && factor > 0.0) {
        return Err(wire_err(
            format!("directEdit scale {factor}"),
            "a factor of more than zero",
        ));
    }
    let mode = parse_scale_mode(v);
    let factors = scale_factors(v, mode, factor)?;
    let base = Some(vector_arg(args.base, "directEdit base")?.unwrap_or_default());
    Ok(DirectEditOperationKind::Scale {
        mode,
        uniform: factor,
        factors,
        base,
    })
}
