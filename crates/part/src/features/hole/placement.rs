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
    let expressions = args.center_expr.as_deref().unwrap_or_default();
    if expressions.is_empty() {
        let center = vector_arg(
            args.center.clone().filter(|c| !c.is_empty()),
            &format!("{subject} center"),
        )?;
        return Ok(center.map_or(HolePosition::FaceCentroid, |center| {
            HolePosition::ModelPoint(center.map(DatumLength::Constant))
        }));
    }
    let [x, y, z] = expressions else {
        let subject = format!("{subject} centerExpr {expressions:?}");
        return Err(wire_err(subject, "three expressions"));
    };
    let coordinate = |text: &String| {
        let length = datum_length(doc, &json!({ "centerExpr": text }), "centerExpr")?;
        length.ok_or_else(|| {
            wire_err(
                format!("{subject} centerExpr"),
                "three expressions that are not empty",
            )
        })
    };
    let center = [coordinate(x)?, coordinate(y)?, coordinate(z)?];
    Ok(HolePosition::ModelPoint(center))
}

/// Where the tool stops. No choice means the depth, or all material without a depth.
pub(crate) fn extent(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Hole,
    subject: &str,
) -> Result<HoleExtent, DomainError> {
    let termination = match args.termination.trim() {
        "" if args.depth.trim().is_empty() => "through-all",
        "" => "distance",
        given => given,
    };
    let unused: &[&str] = match termination {
        "distance" => &["toFace", "toFaceGeom"],
        "through-all" => &["depth", "toFace", "toFaceGeom"],
        "to-face" => &["depth"],
        other => {
            let subject = format!("{subject} termination {other:?}");
            return Err(wire_err(subject, "distance, through-all, or to-face"));
        }
    };
    require_unused(v, unused, &format!("{subject} {termination}:"))?;
    match termination {
        "distance" => positive_length(doc, v, "depth", subject).map(HoleExtent::Distance),
        "through-all" => Ok(HoleExtent::ThroughAll),
        _ => stop_surface(doc, part, args, subject).map(HoleExtent::ToSurface),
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

/// The recess at the start of the tool.
pub(crate) fn seat(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    subject: &str,
) -> Result<HoleSeat, DomainError> {
    let (sunk, counter) = (
        ["sinkDiameter", "includedAngle"],
        ["counterDiameter", "counterDepth"],
    );
    let kind = args.type_.trim();
    let unused: &[&str] = match kind {
        "counterbore" | "spotface" => &sunk,
        "countersink" => &counter,
        "" | "drilled" | "tapped" => &[sunk[0], sunk[1], counter[0], counter[1]],
        other => {
            let expected = "drilled, counterbore, countersink, spotface, or tapped";
            return Err(wire_err(format!("{subject} type {other:?}"), expected));
        }
    };
    require_unused(v, unused, &format!("{subject} {kind}:"))?;
    let size = |key: &str| positive_length(doc, v, key, subject);
    match kind {
        "counterbore" => Ok(HoleSeat::Counterbore {
            diameter: size("counterDiameter")?,
            depth: size("counterDepth")?,
        }),
        "spotface" => Ok(HoleSeat::Spotface {
            diameter: size("counterDiameter")?,
            depth: size("counterDepth")?,
        }),
        "countersink" => Ok(HoleSeat::Countersink {
            diameter: size("sinkDiameter")?,
            angle_deg: degrees(doc, v, "includedAngle")?.ok_or_else(|| {
                wire_err(
                    format!("{subject} includedAngle"),
                    "an angle for a countersink",
                )
            })?,
        }),
        _ => Ok(HoleSeat::None),
    }
}

pub(super) fn degrees(
    doc: &PartDocument,
    v: &Value,
    key: &str,
) -> Result<Option<f64>, DomainError> {
    Ok(json_opt_angle_rad(doc, v, key)?.map(f64::to_degrees))
}
