// SPDX-License-Identifier: GPL-2.0-only
//! The arguments that a Hole and a Slot share: the place, the end, and the seat of the tool.
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        hole::{HoleExtent, HolePosition, HoleSeat, HoleTerminationSurface},
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{datum_length, positive_length, require_unused, vector_arg},
        selection::{BodySelection, face_at, face_selection},
        wire_helpers::{
            ResolvedPlaneRef, dto::decode_wire_ref, json_opt_angle_rad,
            resolve_origin_or_work_plane, wire_err,
        },
    },
};
use oblikovati_api::wire::featureargs::Hole;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The face that `faceRef` or `placementFaceGeom` names.
pub(crate) fn placement_face(
    part: &EvaluatedPart,
    args: &Hole,
    subject: &str,
) -> Result<BodySelection, DomainError> {
    let key = match args.placement_face_geom.as_deref() {
        Some(selector) => face_at(part, selector, &format!("{subject} placementFaceGeom"))?,
        None => decode_wire_ref(&args.face_ref, &format!("{subject} faceRef"))?,
    };
    face_selection(part, vec![key], None, subject)
}

/// No center means the centroid of the face.
pub(crate) fn position(
    doc: &PartDocument,
    args: &Hole,
    subject: &str,
) -> Result<HolePosition, DomainError> {
    match args.center_expr.as_deref().unwrap_or_default() {
        [] => fixed_position(args, subject),
        [x, y, z] => {
            let at = |text| center_coordinate(doc, text, subject);
            Ok(HolePosition::ModelPoint([at(x)?, at(y)?, at(z)?]))
        }
        expressions => {
            let subject = format!("{subject} centerExpr {expressions:?}");
            Err(wire_err(subject, "three expressions"))
        }
    }
}

fn fixed_position(args: &Hole, subject: &str) -> Result<HolePosition, DomainError> {
    let center = args.center.clone().filter(|center| !center.is_empty());
    let center = vector_arg(center, &format!("{subject} center"))?;
    Ok(center.map_or(HolePosition::FaceCentroid, |center| {
        HolePosition::ModelPoint(center.map(DatumLength::Constant))
    }))
}

fn center_coordinate(
    doc: &PartDocument,
    text: &String,
    subject: &str,
) -> Result<DatumLength, DomainError> {
    let length = datum_length(doc, &json!({ "centerExpr": text }), "centerExpr")?;
    let expected = "three expressions that are not empty";
    length.ok_or_else(|| wire_err(format!("{subject} centerExpr"), expected))
}

/// Where the tool stops. No choice means the depth, or all material without a depth.
pub(crate) fn extent(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Hole,
    subject: &str,
) -> Result<HoleExtent, DomainError> {
    let termination = normalized_termination(args);
    let unused = unused_by_termination(termination, subject)?;
    require_unused(v, unused, &format!("{subject} {termination}:"))?;
    match termination {
        "distance" => positive_length(doc, v, "depth", subject).map(HoleExtent::Distance),
        "through-all" => Ok(HoleExtent::ThroughAll),
        _ => stop_surface(doc, part, args, subject).map(HoleExtent::ToSurface),
    }
}

fn normalized_termination(args: &Hole) -> &str {
    match args.termination.trim() {
        "" if args.depth.trim().is_empty() => "through-all",
        "" => "distance",
        given => given,
    }
}

fn unused_by_termination(
    termination: &str,
    subject: &str,
) -> Result<&'static [&'static str], DomainError> {
    match termination {
        "distance" => Ok(&["toFace", "toFaceGeom"]),
        "through-all" => Ok(&["depth", "toFace", "toFaceGeom"]),
        "to-face" => Ok(&["depth"]),
        other => Err(wire_err(
            format!("{subject} termination {other:?}"),
            "distance, through-all, or to-face",
        )),
    }
}

/// The bore stops at a plane of the part or at a face.
fn stop_surface(
    doc: &PartDocument,
    part: &EvaluatedPart,
    args: &Hole,
    subject: &str,
) -> Result<HoleTerminationSurface, DomainError> {
    if let Some(selector) = args.to_face_geom.as_deref() {
        return face_at(part, selector, &format!("{subject} toFaceGeom"))
            .map(HoleTerminationSurface::Face);
    }
    let text = args.to_face.trim();
    match resolve_origin_or_work_plane(doc, text, &format!("{subject} toFace")) {
        Ok(ResolvedPlaneRef::Origin(plane)) => Ok(HoleTerminationSurface::OriginPlane(plane)),
        Ok(ResolvedPlaneRef::WorkPlane(id)) => Ok(HoleTerminationSurface::WorkPlane(id)),
        Err(_) => stop_face(part, text, subject).map(HoleTerminationSurface::Face),
    }
}

fn stop_face(part: &EvaluatedPart, text: &str, subject: &str) -> Result<Vec<u8>, DomainError> {
    let refuse = |cause: DomainError| {
        let expected = format!("a planar face key, plane/<id>, or origin/plane/<name> ({cause})");
        wire_err(format!("{subject} toFace {text:?}"), expected)
    };
    let key = decode_wire_ref(text, "toFace").map_err(refuse)?;
    let mut found =
        face_selection(part, vec![key], None, &format!("{subject} toFace")).map_err(refuse)?;
    Ok(found.keys.remove(0))
}

fn counter_seat(
    doc: &PartDocument,
    v: &Value,
    subject: &str,
    is_spotface: bool,
) -> Result<HoleSeat, DomainError> {
    let diameter = positive_length(doc, v, "counterDiameter", subject)?;
    let depth = positive_length(doc, v, "counterDepth", subject)?;
    Ok(if is_spotface {
        HoleSeat::Spotface { diameter, depth }
    } else {
        HoleSeat::Counterbore { diameter, depth }
    })
}

fn countersink_seat(doc: &PartDocument, v: &Value, subject: &str) -> Result<HoleSeat, DomainError> {
    Ok(HoleSeat::Countersink {
        diameter: positive_length(doc, v, "sinkDiameter", subject)?,
        angle_deg: sink_angle(doc, v, subject)?,
    })
}

/// The recess at the start of the tool.
pub(crate) fn seat(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    subject: &str,
) -> Result<HoleSeat, DomainError> {
    let kind = args.type_.trim();
    let label = format!("{subject} {kind}:");
    require_unused(v, unused_by_seat(kind, subject)?, &label)?;
    match kind {
        "counterbore" => counter_seat(doc, v, subject, false),
        "spotface" => counter_seat(doc, v, subject, true),
        "countersink" => countersink_seat(doc, v, subject),
        _ => Ok(HoleSeat::None),
    }
}

/// The sizes that a hole of this kind does not have.
fn unused_by_seat(kind: &str, subject: &str) -> Result<&'static [&'static str], DomainError> {
    match kind {
        "counterbore" | "spotface" => Ok(&["sinkDiameter", "includedAngle"]),
        "countersink" => Ok(&["counterDiameter", "counterDepth"]),
        "" | "drilled" | "tapped" => Ok(&[
            "sinkDiameter",
            "includedAngle",
            "counterDiameter",
            "counterDepth",
        ]),
        other => {
            let expected = "drilled, counterbore, countersink, spotface, or tapped";
            Err(wire_err(format!("{subject} type {other:?}"), expected))
        }
    }
}

fn sink_angle(doc: &PartDocument, v: &Value, subject: &str) -> Result<f64, DomainError> {
    let expected = "an angle for a countersink";
    degrees(doc, v, "includedAngle")?
        .ok_or_else(|| wire_err(format!("{subject} includedAngle"), expected))
}

pub(super) fn degrees(
    doc: &PartDocument,
    v: &Value,
    key: &str,
) -> Result<Option<f64>, DomainError> {
    Ok(json_opt_angle_rad(doc, v, key)?.map(f64::to_degrees))
}
