// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `analysis.measure` (`area`, `length`, `loopLength`, `distance`,
//! `minDistance`, and `angle`) across live evaluated `PartDocument` bodies (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_body_analysis::require_non_empty_key,
        wire_continuity_curve::{angle_between_deg, first_xyz, unit_or_x},
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{
        NamedSolid,
        body_queries::{EDGE_EVAL_POINT, EDGE_EVAL_TANGENT, shape_distance_cm},
    },
    tolerances::CONFUSION_TOL,
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::wire::{
    FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, METHOD_ANALYSIS_MEASURE, MeasureArgs,
    MeasureResult,
};
use oblikovati_foundation::DomainError;

pub(super) fn handle_measure(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: MeasureArgs = decode_json(METHOD_ANALYSIS_MEASURE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let (value, unit) = measure_body_quantity(solid, &evaluated, &args)?;
    encode_json(&MeasureResult {
        type_: args.type_,
        value,
        unit: unit.to_owned(),
    })
}

fn measure_body_quantity(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &MeasureArgs,
) -> Result<(f64, &'static str), DomainError> {
    match args.type_.as_str() {
        "area" => Ok((measure_area_mm2(solid, evaluated, &args.key_a)?, "mm²")),
        "length" => Ok((measure_length_mm(solid, evaluated, &args.key_a)?, "mm")),
        "loopLength" => Ok((measure_loop_length_mm(solid, evaluated, &args.key_a)?, "mm")),
        "distance" | "minDistance" => Ok((measure_distance_mm(solid, evaluated, args)?, "mm")),
        "angle" => Ok((measure_angle_deg(solid, evaluated, args)?, "deg")),
        other => Err(wire_err(
            METHOD_ANALYSIS_MEASURE,
            format!(
                "measure type {other:?}: expected \"area\", \"length\", \"loopLength\", \"distance\", \"minDistance\", or \"angle\""
            ),
        )),
    }
}

fn measure_area_mm2(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
) -> Result<f64, DomainError> {
    let face_key = require_non_empty_key(
        METHOD_ANALYSIS_MEASURE,
        key_a,
        "keyA",
        "a non-empty face reference key",
    )?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let area_cm2 = solid
        .face_area_cm2(scope, guid, face_key)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    Ok(area_cm2 * 100.0)
}

fn measure_length_mm(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
) -> Result<f64, DomainError> {
    let edge_key = require_non_empty_key(
        METHOD_ANALYSIS_MEASURE,
        key_a,
        "keyA",
        "a non-empty edge reference key",
    )?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let cm = solid
        .body_edge_length_cm(scope, guid, edge_key)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    Ok(cm * 10.0)
}

fn measure_loop_length_mm(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
) -> Result<f64, DomainError> {
    let entity_key = require_non_empty_key(
        METHOD_ANALYSIS_MEASURE,
        key_a,
        "keyA",
        "a non-empty face or edge reference key",
    )?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let cm = solid
        .body_loop_length_cm(scope, guid, entity_key)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    Ok(cm * 10.0)
}

fn measure_distance_mm(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &MeasureArgs,
) -> Result<f64, DomainError> {
    let m = METHOD_ANALYSIS_MEASURE;
    let key_a = require_non_empty_key(m, &args.key_a, "keyA", "a first reference key")?;
    let key_b = require_non_empty_key(m, &args.key_b, "keyB", "a second reference key")?;
    let shape_a = resolve_measure_shape(solid, evaluated, key_a)?;
    let shape_b = resolve_measure_shape(solid, evaluated, key_b)?;
    let cm = shape_distance_cm(&shape_a, &shape_b).map_err(|e| wire_err(m, e))?;
    Ok(cm * 10.0)
}

fn resolve_measure_shape(
    primary: &NamedSolid,
    evaluated: &EvaluatedPart,
    key: &str,
) -> Result<Shape, DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if let Ok(found) = primary.resolve_any_shape_by_wire_key(scope, guid, key) {
        return Ok(found);
    }
    for (_, other) in evaluated.evaluation().ordered_body_slots() {
        if let Ok(found) = other.resolve_any_shape_by_wire_key(scope, guid, key) {
            return Ok(found);
        }
    }
    Err(wire_err(
        METHOD_ANALYSIS_MEASURE,
        format!("entity key {key:?}: expected valid body, face, edge, or vertex reference key"),
    ))
}

fn measure_angle_deg(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &MeasureArgs,
) -> Result<f64, DomainError> {
    let key_a = require_non_empty_key(
        METHOD_ANALYSIS_MEASURE,
        &args.key_a,
        "keyA",
        "a non-empty face, edge, or vertex reference key",
    )?;
    if !args.key_c.trim().is_empty() {
        return measure_three_vertex_angle_deg(solid, evaluated, key_a, &args.key_b, &args.key_c);
    }
    if !args.key_b.trim().is_empty() {
        return measure_two_entity_angle_deg(solid, evaluated, key_a, args.key_b.trim());
    }
    measure_edge_dihedral_angle_deg(solid, evaluated, key_a)
}

fn measure_two_entity_angle_deg(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
    key_b: &str,
) -> Result<f64, DomainError> {
    let da = resolve_entity_direction(solid, evaluated, key_a, "keyA")?;
    let db = resolve_entity_direction(solid, evaluated, key_b, "keyB")?;
    Ok(angle_between_deg(da, db))
}

fn measure_edge_dihedral_angle_deg(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
) -> Result<f64, DomainError> {
    let (owner, inc) = resolve_edge_body_and_incident_faces(solid, evaluated, key_a)?;
    if inc.len() != 2 {
        let msg = format!(
            "keyA {key_a:?} has {} incident face(s): expected a manifold edge with exactly 2 incident faces, or provide keyB",
            inc.len()
        );
        return Err(wire_err(METHOD_ANALYSIS_MEASURE, msg));
    }
    let pt = edge_midpoint_cm(owner, evaluated, key_a)?;
    let n0 = face_normal_at_point(owner, evaluated, &inc[0], pt)?;
    let n1 = face_normal_at_point(owner, evaluated, &inc[1], pt)?;
    Ok(angle_between_deg(n0, n1))
}

fn resolve_edge_body_and_incident_faces<'a>(
    primary: &'a NamedSolid,
    evaluated: &'a EvaluatedPart,
    key_a: &str,
) -> Result<(&'a NamedSolid, Vec<String>), DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let primary_err = match primary.incident_face_keys_for_edge(scope, guid, key_a) {
        Ok(inc) => return Ok((primary, inc)),
        Err(err) => err,
    };
    for (_, candidate) in evaluated.evaluation().ordered_body_slots() {
        if let Ok(inc) = candidate.incident_face_keys_for_edge(scope, guid, key_a) {
            return Ok((candidate, inc));
        }
    }
    let msg = format!("keyA {key_a:?}: {primary_err}");
    Err(wire_err(METHOD_ANALYSIS_MEASURE, msg))
}

fn edge_midpoint_cm(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    edge_key: &str,
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let out = solid
        .body_edge_evaluate(scope, guid, edge_key, EDGE_EVAL_POINT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    first_xyz(out.points.as_deref())
}

fn face_normal_at_point(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    point: [f64; 3],
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let proj = solid
        .body_face_evaluate(scope, guid, face_key, FACE_EVAL_CLOSEST_POINT, &point)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    let uv = extract_closest_uv(face_key, proj.u_vs.as_deref())?;
    let ev = solid
        .body_face_evaluate(scope, guid, face_key, FACE_EVAL_NORMAL_AT_PARAM, &uv)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    unit_normal(face_key, first_xyz(ev.normals.as_deref())?)
}

pub(super) fn extract_closest_uv(
    face_key: &str,
    u_vs: Option<&[f64]>,
) -> Result<[f64; 2], DomainError> {
    match u_vs {
        Some([u, v, ..]) if u.is_finite() && v.is_finite() => Ok([*u, *v]),
        other => Err(wire_err(
            METHOD_ANALYSIS_MEASURE,
            format!("face {face_key:?} closest-point UV {other:?}: expected finite [u, v]"),
        )),
    }
}

pub(super) fn unit_normal(face_key: &str, n: [f64; 3]) -> Result<[f64; 3], DomainError> {
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if !len.is_finite() || len <= CONFUSION_TOL {
        let msg = format!("face {face_key:?} normal {n:?}: expected a non-degenerate unit normal");
        return Err(wire_err(METHOD_ANALYSIS_MEASURE, msg));
    }
    Ok([n[0] / len, n[1] / len, n[2] / len])
}

fn measure_three_vertex_angle_deg(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
    raw_b: &str,
    raw_c: &str,
) -> Result<f64, DomainError> {
    let key_b =
        require_non_empty_key(METHOD_ANALYSIS_MEASURE, raw_b, "keyB", "an apex vertex key")?;
    let key_c =
        require_non_empty_key(METHOD_ANALYSIS_MEASURE, raw_c, "keyC", "a third vertex key")?;
    let a = resolve_vertex_point(solid, evaluated, key_a)?;
    let b = resolve_vertex_point(solid, evaluated, key_b)?;
    let c = resolve_vertex_point(solid, evaluated, key_c)?;
    let u = ray_unit_vector(b, a, (key_b, key_a))?;
    let v = ray_unit_vector(b, c, (key_b, key_c))?;
    Ok(angle_between_deg(u, v))
}

fn resolve_vertex_point(
    primary: &NamedSolid,
    evaluated: &EvaluatedPart,
    key: &str,
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if let Ok(pt) = primary.resolve_vertex_point_cm(scope, guid, key) {
        return Ok(pt);
    }
    evaluated
        .evaluation()
        .ordered_body_slots()
        .find_map(|(_, s)| s.resolve_vertex_point_cm(scope, guid, key).ok())
        .ok_or_else(|| {
            wire_err(
                METHOD_ANALYSIS_MEASURE,
                format!("vertex key {key:?}: expected a valid vertex reference key"),
            )
        })
}

fn ray_unit_vector(
    apex: [f64; 3],
    target: [f64; 3],
    keys: (&str, &str),
) -> Result<[f64; 3], DomainError> {
    let d = [
        target[0] - apex[0],
        target[1] - apex[1],
        target[2] - apex[2],
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !len.is_finite() || len <= CONFUSION_TOL {
        let msg = format!(
            "coincident vertices {:?} and {:?}: expected distinct points",
            keys.0, keys.1
        );
        return Err(wire_err(METHOD_ANALYSIS_MEASURE, msg));
    }
    Ok([d[0] / len, d[1] / len, d[2] / len])
}

fn resolve_entity_direction(
    primary: &NamedSolid,
    evaluated: &EvaluatedPart,
    key: &str,
    field: &str,
) -> Result<[f64; 3], DomainError> {
    let trimmed = require_non_empty_key(
        METHOD_ANALYSIS_MEASURE,
        key,
        field,
        "a non-empty face or edge reference key",
    )?;
    try_entity_direction_on(primary, evaluated, trimmed)
        .or_else(|_| find_direction_in_other_bodies(evaluated, trimmed))
}

fn find_direction_in_other_bodies(
    evaluated: &EvaluatedPart,
    key: &str,
) -> Result<[f64; 3], DomainError> {
    evaluated
        .evaluation()
        .ordered_body_slots()
        .find_map(|(_, s)| try_entity_direction_on(s, evaluated, key).ok())
        .ok_or_else(|| {
            wire_err(
                METHOD_ANALYSIS_MEASURE,
                format!("angle entity {key:?}: expected a face or edge reference key"),
            )
        })
}

fn try_entity_direction_on(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key: &str,
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if let Ok(ev) = solid.body_face_evaluate(scope, guid, key, FACE_EVAL_NORMAL_AT_PARAM, &[])
        && let Ok(n) = first_xyz(ev.normals.as_deref())
    {
        return Ok(unit_or_x(n));
    }
    let ev = solid
        .body_edge_evaluate(scope, guid, key, EDGE_EVAL_TANGENT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    first_xyz(ev.tangents.as_deref()).map(unit_or_x)
}
