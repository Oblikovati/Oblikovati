// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `analysis.measure` (`area`, `length`, `loopLength`, `distance`,
//! `minDistance`, and `angle`) across live evaluated `PartDocument` bodies (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_continuity::incident_face_keys,
        wire_continuity_curve::{angle_between_deg, first_xyz, unit_or_x},
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{
        NamedSolid,
        body_queries::{EDGE_EVAL_TANGENT, hex_key, shape_distance_cm},
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::wire::{
    FACE_EVAL_NORMAL_AT_PARAM, METHOD_ANALYSIS_MEASURE, MeasureArgs, MeasureResult,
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
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if !key_a.trim().is_empty()
        && let Ok(area_cm2) = solid.face_area_cm2(scope, guid, key_a.trim())
    {
        return Ok(area_cm2 * 100.0);
    }
    if !solid.is_surface()
        && let Ok(key) = solid.body_reference_key(scope, guid)
        && let Ok(props) = solid.physical_properties(scope, guid, key)
    {
        return Ok(props.area * 100.0);
    }
    sum_all_faces_area_mm2(solid, evaluated)
}

fn sum_all_faces_area_mm2(solid: &NamedSolid, ev: &EvaluatedPart) -> Result<f64, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let keys = solid
        .face_reference_keys(scope, guid)
        .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    let mut total_cm2 = 0.0;
    for raw in keys {
        total_cm2 += solid
            .face_area_cm2(scope, guid, &hex_key(&raw))
            .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
    }
    Ok(total_cm2 * 100.0)
}

fn require_measure_key<'a>(
    raw: &'a str,
    field: &str,
    expected: &str,
) -> Result<&'a str, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            METHOD_ANALYSIS_MEASURE,
            format!("{field} {raw:?}: expected {expected}"),
        ));
    }
    Ok(trimmed)
}

fn measure_length_mm(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    key_a: &str,
) -> Result<f64, DomainError> {
    let edge_key = require_measure_key(key_a, "keyA", "a non-empty edge reference key")?;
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
    let entity_key = require_measure_key(key_a, "keyA", "a non-empty face or edge reference key")?;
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
    let key_a = require_measure_key(&args.key_a, "keyA", "a first reference key")?;
    let key_b = require_measure_key(&args.key_b, "keyB", "a second reference key")?;
    let shape_a = resolve_measure_shape(solid, evaluated, key_a)?;
    let shape_b = resolve_measure_shape(solid, evaluated, key_b)?;
    let cm =
        shape_distance_cm(&shape_a, &shape_b).map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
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
    if !args.key_b.trim().is_empty() {
        let da = resolve_entity_direction(solid, evaluated, &args.key_a, 0)?;
        let db = resolve_entity_direction(solid, evaluated, &args.key_b, 1)?;
        return Ok(angle_between_deg(da, db));
    }
    let inc = incident_face_keys(solid, evaluated, args.key_a.trim());
    let (k0, k1) = if inc.len() >= 2 {
        (&*inc[0], &*inc[1])
    } else {
        ("", "")
    };
    let d0 = resolve_entity_direction(solid, evaluated, k0, 0)?;
    let d1 = resolve_entity_direction(solid, evaluated, k1, 1)?;
    Ok(angle_between_deg(d0, d1))
}

fn resolve_entity_direction(
    primary: &NamedSolid,
    evaluated: &EvaluatedPart,
    key: &str,
    fallback_idx: usize,
) -> Result<[f64; 3], DomainError> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        let fk = primary
            .face_wire_key_at(evaluated.scope(), evaluated.document_guid(), fallback_idx)
            .map_err(|e| wire_err(METHOD_ANALYSIS_MEASURE, e))?;
        return try_entity_direction_on(primary, evaluated, &fk);
    }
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
