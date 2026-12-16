// SPDX-License-Identifier: GPL-2.0-only
//! Body display mutations and geometric/topological query wire handlers (`body.*`, `face.*`).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService, face_wire::curve_to_wire},
    features::{
        wire_ext::{build_body_info, decode_json, encode_json},
        wire_helpers::wire_err,
    },
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::Deserialize;

/// Dispatch extended body display and geometry/topology query wire methods when matched.
pub(crate) fn try_dispatch_body_queries(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    try_dispatch_body_spatial(doc, eval, method, json)
        .or_else(|| try_dispatch_body_tessellation(doc, eval, method, json))
        .or_else(|| try_dispatch_body_display(doc, eval, method, json))
}

fn try_dispatch_body_spatial(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BODY_RANGE_BOX => handle_range_box(doc, eval, json),
        METHOD_BODY_IS_POINT_INSIDE => handle_is_point_inside(doc, eval, json),
        METHOD_BODY_VALIDATE => handle_validate(doc, eval, json),
        METHOD_BODY_SHELLS => handle_shells(doc, eval, json),
        METHOD_BODY_WIRES => handle_wires(doc, eval, json),
        METHOD_BODY_CONVEXITY_EDGES => handle_convexity_edges(doc, eval, json),
        METHOD_BODY_BIND_TRANSIENT_KEY => handle_bind_transient_key(doc, eval, json),
        METHOD_BODY_FIND_USING_RAY => handle_find_using_ray(doc, eval, json),
        METHOD_BODY_EDGE_GEOMETRY => handle_edge_geometry(doc, eval, json),
        _ => return None,
    })
}

fn try_dispatch_body_tessellation(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BODY_CALCULATE_FACETS => handle_calc_facets(doc, eval, json),
        METHOD_BODY_EXISTING_FACETS => handle_existing_facets(doc, eval, json),
        METHOD_BODY_FACET_TOLERANCES => handle_facet_tolerances(doc, eval, json),
        METHOD_BODY_CALCULATE_STROKES => handle_calc_strokes(doc, eval, json),
        METHOD_BODY_EXISTING_STROKES => handle_existing_strokes(doc, eval, json),
        METHOD_BODY_STROKE_TOLERANCES => handle_stroke_tolerances(doc, eval, json),
        METHOD_FACE_CALCULATE_FACETS => handle_face_facets(doc, eval, json),
        METHOD_FACE_CALCULATE_STROKES => handle_face_strokes(doc, eval, json),
        _ => return None,
    })
}

fn try_dispatch_body_display(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BODY_RENAME => handle_rename(doc, eval, json),
        METHOD_BODY_SET_VISIBLE => handle_set_visible(doc, eval, json),
        _ => return None,
    })
}

pub(crate) fn body_at<'a>(
    evaluated: &'a EvaluatedPart,
    body_index: i64,
    body_key: Option<&str>,
) -> Result<(usize, crate::feature::FeatureId, &'a NamedSolid), DomainError> {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    let slots: Vec<_> = evaluated.evaluation().ordered_body_slots().collect();
    if let Some(key) = body_key.map(str::trim).filter(|k| !k.is_empty()) {
        for (idx, ((fid, _), solid)) in slots.iter().enumerate() {
            if let Ok(raw) = solid.body_reference_key(scope, guid)
                && hex_key(raw) == key
            {
                return Ok((idx, *fid, solid));
            }
        }
        return Err(wire_err("bodyKey", format!("body {key:?} not found")));
    }
    let idx = usize::try_from(body_index)
        .ok()
        .filter(|&i| i < slots.len())
        .ok_or_else(|| {
            wire_err(
                "bodyIndex",
                format!("{body_index} out of range 0..{}", slots.len()),
            )
        })?;
    let ((fid, _), solid) = slots[idx];
    Ok((idx, fid, solid))
}

fn xyz(raw: Option<&[f64]>, label: &'static str) -> Result<[f64; 3], DomainError> {
    let s = raw.ok_or_else(|| wire_err(label, "expected [x, y, z]"))?;
    if s.len() != 3 || !s.iter().all(|v| v.is_finite()) {
        return Err(wire_err(
            label,
            format!("expected 3 finite values, got {s:?}"),
        ));
    }
    Ok([s[0], s[1], s[2]])
}

fn handle_range_box(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRangeBoxArgs = decode_json(METHOD_BODY_RANGE_BOX, json)?;
    let evaluated = eval.evaluate(doc)?;
    let key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let (_, _, solid) = body_at(&evaluated, args.body_index, key)?;
    let reply = solid
        .body_range_box(
            evaluated.scope(),
            evaluated.document_guid(),
            args.precise,
            args.oriented,
        )
        .map_err(|e| wire_err(METHOD_BODY_RANGE_BOX, e))?;
    encode_json(&reply)
}

fn handle_is_point_inside(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: IsPointInsideArgs = decode_json(METHOD_BODY_IS_POINT_INSIDE, json)?;
    let pt = xyz(args.point.as_deref(), "point")?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let containment = solid
        .body_is_point_inside(
            evaluated.scope(),
            evaluated.document_guid(),
            args.shell_index.as_deref().copied(),
            pt,
            args.on_tolerance,
        )
        .map_err(|e| wire_err(METHOD_BODY_IS_POINT_INSIDE, e))?;
    encode_json(&IsPointInsideResult { containment })
}

fn handle_validate(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ValidateBodyArgs = decode_json(METHOD_BODY_VALIDATE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_validate(
            evaluated.scope(),
            evaluated.document_guid(),
            args.check_level,
        )
        .map_err(|e| wire_err(METHOD_BODY_VALIDATE, e))?;
    encode_json(&res)
}

fn project_facets(src: &FacetSetResult, include_uv: bool) -> FacetSetResult {
    let mut out = src.clone();
    if !include_uv {
        out.texture_coordinates = None;
    }
    out
}

fn handle_calc_facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateFacetsArgs = decode_json(METHOD_BODY_CALCULATE_FACETS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, solid) = body_at(&evaluated, args.body_index, None)?;
    if let Some(hit) = eval.cached_facets(idx, args.tolerance) {
        return encode_json(&project_facets(hit, args.include_texture_map));
    }
    let computed = solid
        .body_calculate_facets(
            evaluated.scope(),
            evaluated.document_guid(),
            args.tolerance,
            true,
        )
        .map_err(|e| wire_err(METHOD_BODY_CALCULATE_FACETS, e))?;
    let reply = project_facets(&computed, args.include_texture_map);
    eval.store_facets(idx, args.tolerance, computed);
    encode_json(&reply)
}

fn handle_existing_facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateFacetsArgs = decode_json(METHOD_BODY_EXISTING_FACETS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, _) = body_at(&evaluated, args.body_index, None)?;
    let hit = eval.cached_facets(idx, args.tolerance).ok_or_else(|| {
        wire_err(
            METHOD_BODY_EXISTING_FACETS,
            format!("no cached facet set at tolerance {}", args.tolerance),
        )
    })?;
    encode_json(&project_facets(hit, args.include_texture_map))
}

fn handle_facet_tolerances(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_FACET_TOLERANCES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, _) = body_at(&evaluated, args.body_index, None)?;
    let tols = eval.facet_tolerances(idx);
    encode_json(&FacetTolerancesResult {
        tolerances: (!tols.is_empty()).then_some(tols),
    })
}

fn handle_calc_strokes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateStrokesArgs = decode_json(METHOD_BODY_CALCULATE_STROKES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, solid) = body_at(&evaluated, args.body_index, None)?;
    if let Some(hit) = eval.cached_strokes(idx, args.tolerance) {
        return encode_json(hit);
    }
    let computed = solid
        .body_calculate_strokes(evaluated.scope(), evaluated.document_guid(), args.tolerance)
        .map_err(|e| wire_err(METHOD_BODY_CALCULATE_STROKES, e))?;
    eval.store_strokes(idx, args.tolerance, computed.clone());
    encode_json(&computed)
}

fn handle_existing_strokes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateStrokesArgs = decode_json(METHOD_BODY_EXISTING_STROKES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, _) = body_at(&evaluated, args.body_index, None)?;
    let hit = eval.cached_strokes(idx, args.tolerance).ok_or_else(|| {
        wire_err(
            METHOD_BODY_EXISTING_STROKES,
            format!("no cached stroke set at tolerance {}", args.tolerance),
        )
    })?;
    encode_json(hit)
}

fn handle_stroke_tolerances(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_STROKE_TOLERANCES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, _, _) = body_at(&evaluated, args.body_index, None)?;
    let tols = eval.stroke_tolerances(idx);
    encode_json(&FacetTolerancesResult {
        tolerances: (!tols.is_empty()).then_some(tols),
    })
}

fn handle_shells(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_SHELLS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_shells(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(METHOD_BODY_SHELLS, e))?;
    encode_json(&res)
}

fn handle_wires(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_WIRES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_wires(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(METHOD_BODY_WIRES, e))?;
    encode_json(&res)
}

fn handle_convexity_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ConvexityEdgesArgs = decode_json(METHOD_BODY_CONVEXITY_EDGES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_convexity_edges(
            evaluated.scope(),
            evaluated.document_guid(),
            &args.collection,
        )
        .map_err(|e| wire_err(METHOD_BODY_CONVEXITY_EDGES, e))?;
    encode_json(&res)
}

fn handle_bind_transient_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BindTransientKeyArgs = decode_json(METHOD_BODY_BIND_TRANSIENT_KEY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_bind_transient_key(
            evaluated.scope(),
            evaluated.document_guid(),
            args.transient_key,
        )
        .map_err(|e| wire_err(METHOD_BODY_BIND_TRANSIENT_KEY, e))?;
    encode_json(&res)
}

fn handle_find_using_ray(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FindUsingRayArgs = decode_json(METHOD_BODY_FIND_USING_RAY, json)?;
    let origin = xyz(args.origin.as_deref(), "origin")?;
    let direction = xyz(args.direction.as_deref(), "direction")?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .body_find_using_ray(
            evaluated.scope(),
            evaluated.document_guid(),
            origin,
            direction,
            args.radius,
            args.find_first_only,
        )
        .map_err(|e| wire_err(METHOD_BODY_FIND_USING_RAY, e))?;
    encode_json(&res)
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EdgeGeomReq {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    edge_key: String,
    #[serde(default)]
    edge_index: Option<usize>,
    #[serde(default)]
    as_nurbs: bool,
}

fn handle_edge_geometry(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: EdgeGeomReq = decode_json(METHOD_BODY_EDGE_GEOMETRY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, args.body_key.as_deref())?;
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    let edge_key = if !args.edge_key.trim().is_empty() {
        args.edge_key.trim().to_owned()
    } else if let Some(idx) = args.edge_index {
        solid
            .edge_wire_key_at(scope, guid, idx)
            .map_err(|e| wire_err(METHOD_BODY_EDGE_GEOMETRY, e))?
    } else {
        return Err(wire_err(
            METHOD_BODY_EDGE_GEOMETRY,
            "missing edgeKey or edgeIndex",
        ));
    };
    let out = solid
        .body_edge_geometry(scope, guid, &edge_key, args.as_nurbs)
        .map_err(|e| wire_err(METHOD_BODY_EDGE_GEOMETRY, e))?;
    encode_json(&BodyEdgeGeometryResult {
        curve: curve_to_wire(&out.curve),
        param_range: out.param_range,
        reversed: out.reversed,
        form: out.form.unwrap_or_default(),
    })
}

fn handle_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRenameArgs = decode_json(METHOD_BODY_RENAME, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, fid, solid) = body_at(&evaluated, args.body_index, None)?;
    let mut info = build_body_info(doc, idx, fid, solid, &evaluated)?;
    let trimmed = args.name.trim();
    if trimmed.is_empty() {
        doc.clear_body_name(&info.key);
    } else {
        doc.set_body_name(info.key.clone(), trimmed.to_owned());
        info.name = trimmed.to_owned();
    }
    encode_json(&info)
}

fn handle_set_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodySetVisibleArgs = decode_json(METHOD_BODY_SET_VISIBLE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (idx, fid, solid) = body_at(&evaluated, args.body_index, None)?;
    let mut info = build_body_info(doc, idx, fid, solid, &evaluated)?;
    doc.set_body_visible(info.key.clone(), args.visible);
    info.visible = args.visible;
    encode_json(&info)
}

fn handle_face_facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FaceFacetsArgs = decode_json(METHOD_FACE_CALCULATE_FACETS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .face_calculate_facets(
            evaluated.scope(),
            evaluated.document_guid(),
            &args.face_key,
            args.tolerance,
        )
        .map_err(|e| wire_err(METHOD_FACE_CALCULATE_FACETS, e))?;
    encode_json(&res)
}

fn handle_face_strokes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FaceFacetsArgs = decode_json(METHOD_FACE_CALCULATE_STROKES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let (_, _, solid) = body_at(&evaluated, args.body_index, None)?;
    let res = solid
        .face_calculate_strokes(
            evaluated.scope(),
            evaluated.document_guid(),
            &args.face_key,
            args.tolerance,
        )
        .map_err(|e| wire_err(METHOD_FACE_CALCULATE_STROKES, e))?;
    encode_json(&res)
}
