// SPDX-License-Identifier: GPL-2.0-only
//! Face fillet (`faceRefsA`/`faceRefsB`/`width`) and corner setback parsing for `Modify.Fillet`.
use super::wire_add::FilletShape;
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        fillet_options::{FilletCornerSetback, FilletMode, FilletOptions},
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{positive_length, require_unused},
        selection::{BodySelection, face_selection, find_body_by_key, tangent_propagation},
        wire_helpers::{
            dto::{decode_wire_ref, decode_wire_refs},
            json_opt_length_cm, wire_err,
        },
    },
    tolerances::DIRECTION_TOL,
    vec3::dot,
};
use oblikovati_api::wire::featureargs::Fillet;
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// True when the wire request specifies a face fillet (`faceRefsA` or `faceRefsB`).
pub(super) fn has_face_fillet(args: &Fillet) -> bool {
    args.face_refs_a.as_deref().is_some_and(|v| !v.is_empty())
        || args.face_refs_b.as_deref().is_some_and(|v| !v.is_empty())
}

/// Resolve a face fillet between `faceRefsA` and `faceRefsB`, optionally driven by chord `width`.
pub(super) fn face_fillet_shape(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Fillet,
) -> Result<FilletShape, DomainError> {
    let flat = ["edgeRefs", "edgesGeom", "edgeSets"];
    require_unused(v, &flat, "fillet with faceRefsA/faceRefsB:")?;
    let part = eval.evaluate(doc)?;
    let (faces_a, faces_b) = resolve_face_pair(&part, args)?;
    let picked = shared_boundary_edges(&part, &faces_a, &faces_b)?;
    let radius = face_fillet_radius(doc, &part, v, &faces_a, &faces_b)?;
    let options = super::wire_add::chain_options(tangent_propagation(v, "fillet")?);
    Ok(FilletShape {
        picked,
        radius,
        options,
    })
}

fn resolve_face_pair(
    part: &EvaluatedPart,
    args: &Fillet,
) -> Result<(BodySelection, BodySelection), DomainError> {
    let keys_a = decode_wire_refs(args.face_refs_a.as_deref(), "faceRefsA")?;
    let keys_b = decode_wire_refs(args.face_refs_b.as_deref(), "faceRefsB")?;
    let faces_a = face_selection(part, keys_a, None, "fillet faceRefsA")?;
    let faces_b = face_selection(part, keys_b, None, "fillet faceRefsB")?;
    if faces_a.body != faces_b.body {
        let expected = "two face sets on the same body";
        return Err(wire_err("fillet faceRefsA/faceRefsB", expected));
    }
    Ok((faces_a, faces_b))
}

fn shared_boundary_edges(
    part: &EvaluatedPart,
    faces_a: &BodySelection,
    faces_b: &BodySelection,
) -> Result<BodySelection, DomainError> {
    let body = find_body_by_key(part, &faces_a.body, "face fillet")?;
    let edges_a = collect_face_edges(part, body, &faces_a.keys)?;
    let edges_b = collect_face_edges(part, body, &faces_b.keys)?;
    let keys = common_unique_edges(edges_a, &edges_b);
    if keys.is_empty() {
        let expected = "two face sets that share at least one edge";
        return Err(wire_err("fillet faceRefsA/faceRefsB", expected));
    }
    Ok(BodySelection {
        body: faces_a.body.clone(),
        keys,
    })
}

fn common_unique_edges(edges_a: Vec<Vec<u8>>, edges_b: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut keys = Vec::new();
    for edge in edges_a {
        if edges_b.contains(&edge) && !keys.contains(&edge) {
            keys.push(edge);
        }
    }
    keys
}

fn collect_face_edges(
    part: &EvaluatedPart,
    body: &crate::kernel::NamedSolid,
    faces: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, DomainError> {
    let mut edges = Vec::new();
    for face in faces {
        let boundary = body.face_boundary_edges(part.scope(), part.document_guid(), face);
        edges.extend(boundary.map_err(|cause| wire_err("face fillet", cause))?);
    }
    Ok(edges)
}

fn face_fillet_radius(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    faces_a: &BodySelection,
    faces_b: &BodySelection,
) -> Result<DatumLength, DomainError> {
    let Some(width_cm) = json_opt_length_cm(doc, v, "width")? else {
        return positive_length(doc, v, "radius", "face fillet");
    };
    if width_cm <= 0.0 {
        let subj = format!("face fillet width {width_cm}");
        return Err(wire_err(subj, "a positive chord width"));
    }
    let alpha = dihedral_angle(part, faces_a, faces_b)?;
    let radius = width_cm / (2.0 * (alpha * 0.5).sin());
    Ok(DatumLength::Constant(radius))
}

fn dihedral_angle(
    part: &EvaluatedPart,
    faces_a: &BodySelection,
    faces_b: &BodySelection,
) -> Result<f64, DomainError> {
    let body = find_body_by_key(part, &faces_a.body, "face fillet width")?;
    let na = planar_normal(part, body, &faces_a.keys[0])?;
    let nb = planar_normal(part, body, &faces_b.keys[0])?;
    let cos_a = dot(na, nb).clamp(-1.0, 1.0);
    if cos_a.abs() >= 1.0 - DIRECTION_TOL {
        return Err(wire_err(
            "face fillet width",
            "two non-parallel planar faces",
        ));
    }
    Ok(cos_a.acos())
}

fn planar_normal(
    part: &EvaluatedPart,
    body: &crate::kernel::NamedSolid,
    face: &[u8],
) -> Result<[f64; 3], DomainError> {
    let plane = body.face_plane(part.scope(), part.document_guid(), face);
    Ok(plane
        .map_err(|e| wire_err("face fillet width", e))?
        .normal())
}

/// Parse optional `cornerSetback` wire object and attach it to `options`.
pub(super) fn apply_wire_setback(
    doc: &PartDocument,
    v: &Value,
    radius: DatumLength,
    options: &mut FilletOptions,
) -> Result<(), DomainError> {
    let raw = &v["cornerSetback"];
    if raw.is_null() {
        return Ok(());
    }
    let minimal = raw["minimal"].as_bool().unwrap_or(false);
    let setback = FilletCornerSetback {
        vertex: parse_setback_vertex(raw)?,
        minimal,
        distances: parse_setback_distances(doc, raw, radius, minimal)?,
    };
    options.mode = FilletMode::CornerSetback;
    options.corner_setback = Some(setback);
    Ok(())
}

fn parse_setback_vertex(raw: &Value) -> Result<Vec<u8>, DomainError> {
    let text = raw["vertexRef"].as_str().unwrap_or_default().trim();
    let hex = text.strip_prefix("vertex:").unwrap_or(text);
    if hex.is_empty() {
        return Err(wire_err(
            "fillet cornerSetback vertexRef",
            "a vertex reference",
        ));
    }
    decode_wire_ref(hex, "cornerSetback.vertexRef")
}

fn parse_setback_distances(
    doc: &PartDocument,
    raw: &Value,
    radius: DatumLength,
    minimal: bool,
) -> Result<Vec<DatumLength>, DomainError> {
    let list = raw["distances"].as_array().map_or(&[][..], Vec::as_slice);
    if list.is_empty() {
        return empty_setback_distances(radius, minimal);
    }
    list.iter()
        .enumerate()
        .map(|(idx, item)| parse_one_distance(doc, item, idx))
        .collect()
}

fn empty_setback_distances(
    radius: DatumLength,
    minimal: bool,
) -> Result<Vec<DatumLength>, DomainError> {
    match minimal {
        true => Ok(vec![radius]),
        false => Err(wire_err(
            "fillet cornerSetback distances",
            "at least one setback distance or minimal: true",
        )),
    }
}

fn parse_one_distance(
    doc: &PartDocument,
    item: &Value,
    idx: usize,
) -> Result<DatumLength, DomainError> {
    let holder = serde_json::json!({ "distance": item });
    let subject = format!("fillet cornerSetback.distances[{idx}]");
    positive_length(doc, &holder, "distance", &subject)
}
