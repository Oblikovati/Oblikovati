// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of `directEdit`.
//!
//! The contract has no body argument, so an operation without faces acts on the body of `bodyKey`
//! or `bodyIndex`, or on the only solid of the part.
use crate::{
    feature::direct_edit::{
        DirectEditCoordinateMode, DirectEditDefinition, DirectEditOperation,
        DirectEditOperationKind, DirectEditScaleMode, DirectEditSelectionFilter,
    },
    features::{
        feature_args::{contract_args, require_unused, vector_arg},
        selection::face_selection,
        spec::prelude::*,
        wire_helpers::{json_opt_angle_rad, json_opt_length_cm},
    },
    tolerances::DIRECTION_TOL,
    vec3::norm,
};
use oblikovati_api::wire::featureargs::DirectEdit;

type Faces = Vec<Vec<u8>>;

/// The value arguments, and the operations that use each.
const VALUES: &[(&str, &[&str])] = &[
    ("translation", &["move"]),
    ("direction", &["move"]),
    ("distance", &["move"]),
    ("axisPoint", &["rotate"]),
    ("axisDir", &["rotate"]),
    ("angle", &["rotate"]),
    ("scale", &["scale"]),
    ("base", &["scale"]),
];

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: DirectEdit = contract_args(v, featureargs::KIND_DIRECT_EDIT)?;
    let name = args.operation.trim();
    let unused = VALUES.iter().filter(|(_, users)| !users.contains(&name));
    let unused: Vec<_> = unused.map(|(key, _)| *key).collect();
    require_unused(v, &unused, &format!("directEdit {name}"))?;
    let (body, faces) = target(doc, eval, v, &args)?;
    let kind = match name {
        "move" => move_by(doc, v, args, faces)?,
        "rotate" => rotate(doc, v, args)?,
        "delete" => DirectEditOperationKind::Delete { faces },
        "scale" => scale(args)?,
        other => {
            let subject = format!("directEdit operation {other:?}");
            return Err(wire_err(
                subject,
                "move, rotate, delete, or scale; a push of one face (size) is not available",
            ));
        }
    };
    let name = format!("{}1", kind.mode().label());
    let operation = DirectEditOperation { name, kind };
    let def = DirectEditDefinition::new(body, vec![operation]);
    let def = def.map_err(|cause| wire_err("directEdit", cause))?;
    let def = PartFeatureDefinition::DirectEdit(Box::new(def));
    Ok((json_name(v, "Direct"), def))
}

fn target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &DirectEdit,
) -> Result<(Vec<u8>, Faces), DomainError> {
    let faces = decode_wire_refs(args.face_refs.as_deref(), "directEdit faceRefs")?;
    let mode = args.operation.trim();
    let subject = format!("directEdit {mode} with {} faces", faces.len());
    let takes_faces = matches!(mode, "delete" | "move");
    match (takes_faces, faces.is_empty()) {
        (true, true) if mode == "delete" => Err(wire_err(subject, "at least one face")),
        (true, false) => {
            let picked = face_selection(&eval.evaluate(doc)?, faces, None, "directEdit")?;
            Ok((picked.body, picked.keys))
        }
        (_, true) => {
            let body = resolve_solid_target_body(doc, eval, v, "directEdit body")?;
            Ok((body, faces))
        }
        (false, false) => {
            let expected =
                "no faces; the engine changes the whole body, and only move and delete use faces";
            Err(wire_err(subject, expected))
        }
    }
}

fn move_by(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
    faces: Faces,
) -> Result<DirectEditOperationKind, DomainError> {
    let translation = match vector_arg(args.translation, "directEdit translation")? {
        Some(translation) => {
            require_unused(v, &["direction", "distance"], "directEdit translation:")?;
            translation
        }
        None => {
            let direction = unit(args.direction, "directEdit direction")?;
            let distance = distance(doc, v)?;
            direction.map(|part| part * distance)
        }
    };
    let filter = match faces.is_empty() {
        true => DirectEditSelectionFilter::Solids,
        false => DirectEditSelectionFilter::Faces,
    };
    Ok(DirectEditOperationKind::Move {
        filter,
        faces,
        translation,
    })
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

fn rotate(
    doc: &PartDocument,
    v: &Value,
    args: DirectEdit,
) -> Result<DirectEditOperationKind, DomainError> {
    let origin = vector_arg(args.axis_point, "directEdit axisPoint")?;
    let angle = json_opt_angle_rad(doc, v, "angle")?;
    Ok(DirectEditOperationKind::Rotate {
        filter: DirectEditSelectionFilter::Solids,
        faces: Vec::new(),
        coordinate: DirectEditCoordinateMode::World,
        origin: origin.ok_or_else(|| wire_err("directEdit axisPoint", "a point in cm"))?,
        axis: unit(args.axis_dir, "directEdit axisDir")?,
        angle_deg: angle
            .ok_or_else(|| wire_err("directEdit angle", "an angle"))?
            .to_degrees(),
    })
}

fn scale(args: DirectEdit) -> Result<DirectEditOperationKind, DomainError> {
    let factor = args.scale;
    if !(factor.is_finite() && factor > 0.0) {
        let subject = format!("directEdit scale {factor}");
        return Err(wire_err(subject, "a factor of more than zero"));
    }
    let base = vector_arg(args.base, "directEdit base")?;
    Ok(DirectEditOperationKind::Scale {
        mode: DirectEditScaleMode::Uniform,
        uniform: factor,
        factors: [factor; 3],
        base: Some(base.unwrap_or_default()),
    })
}
