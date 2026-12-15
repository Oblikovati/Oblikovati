// SPDX-License-Identifier: GPL-2.0-only
//! Body display mutations and geometric/topological query wire handlers (`body.rename`,
//! `body.setVisible`, `body.rangeBox`, `body.isPointInside`, `body.validate`, `body.shells`,
//! `body.wires`, `body.convexityEdges`, `body.edgeGeometry`, `body.findUsingRay`,
//! `body.calculateFacets`, `body.calculateStrokes`, `body.bindTransientKey`,
//! `face.calculateFacets`, `face.calculateStrokes`).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::non_parametric_base::BrepCurveModel,
    features::{
        wire_ext::{body_key_and_topo, decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::{
    BindTransientKeyArgs, BodyEdgeGeometryArgs, BodyIndexArgs, BodyInfo, BodyRangeBoxArgs,
    BodyRenameArgs, BodySetVisibleArgs, CalculateFacetsArgs, CalculateStrokesArgs,
    ConvexityEdgesArgs, FaceFacetsArgs, FindUsingRayArgs, IsPointInsideArgs, IsPointInsideResult,
    METHOD_BODY_BIND_TRANSIENT_KEY, METHOD_BODY_CALCULATE_FACETS, METHOD_BODY_CALCULATE_STROKES,
    METHOD_BODY_CONVEXITY_EDGES, METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_IS_POINT_INSIDE, METHOD_BODY_RANGE_BOX, METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE, METHOD_BODY_SHELLS, METHOD_BODY_VALIDATE, METHOD_BODY_WIRES,
    METHOD_FACE_CALCULATE_FACETS, METHOD_FACE_CALCULATE_STROKES, ValidateBodyArgs,
};
use oblikovati_foundation::DomainError;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EdgeGeometryReply<'a> {
    curve: &'a BrepCurveModel,
    param_range: [f64; 2],
    reversed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    form: Option<&'a str>,
}

/// Dispatch extended body display and geometry/topology query wire methods when matched.
pub(crate) fn try_dispatch_body_queries(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if let Some(reply) = try_dispatch_body_display(doc, eval, method, json) {
        return Some(reply);
    }
    if let Some(reply) = try_dispatch_body_spatial(doc, eval, method, json) {
        return Some(reply);
    }
    try_dispatch_body_tessellation(doc, eval, method, json)
}

fn try_dispatch_body_display(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BODY_RENAME => handle_body_rename(doc, eval, json),
        METHOD_BODY_SET_VISIBLE => handle_body_set_visible(doc, eval, json),
        METHOD_BODY_SHELLS => handle_body_shells(doc, eval, json),
        METHOD_BODY_WIRES => handle_body_wires(doc, eval, json),
        METHOD_BODY_CONVEXITY_EDGES => handle_convexity_edges(doc, eval, json),
        METHOD_BODY_BIND_TRANSIENT_KEY => handle_bind_transient_key(doc, eval, json),
        _ => return None,
    })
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
        METHOD_BODY_EDGE_GEOMETRY => handle_edge_geometry(doc, eval, json),
        METHOD_BODY_FIND_USING_RAY => handle_find_using_ray(doc, eval, json),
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
        METHOD_BODY_CALCULATE_FACETS => handle_body_facets(doc, eval, json),
        METHOD_BODY_CALCULATE_STROKES => handle_body_strokes(doc, eval, json),
        METHOD_FACE_CALCULATE_FACETS => handle_face_facets(doc, eval, json),
        METHOD_FACE_CALCULATE_STROKES => handle_face_strokes(doc, eval, json),
        _ => return None,
    })
}

fn body_at<'a>(
    evaluated: &'a EvaluatedPart,
    index: i64,
    key: &str,
) -> Result<&'a NamedSolid, DomainError> {
    let trimmed = key.trim();
    resolve_body(evaluated, index, (!trimmed.is_empty()).then_some(trimmed))
}

fn handle_body_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRenameArgs = decode_json(METHOD_BODY_RENAME, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let (raw_key, topo) = body_key_and_topo(solid, &evaluated, METHOD_BODY_RENAME)?;
    let key = hex_key(raw_key);
    if args.name.is_empty() {
        doc.clear_body_name(&key);
    } else {
        doc.set_body_name(key.clone(), args.name.clone());
    }
    encode_json(&body_info_from_doc(doc, args.body_index, &key, &topo))
}

fn handle_body_set_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodySetVisibleArgs = decode_json(METHOD_BODY_SET_VISIBLE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let (raw_key, topo) = body_key_and_topo(solid, &evaluated, METHOD_BODY_SET_VISIBLE)?;
    let key = hex_key(raw_key);
    doc.set_body_visible(key.clone(), args.visible);
    encode_json(&body_info_from_doc(doc, args.body_index, &key, &topo))
}

fn body_info_from_doc(
    doc: &PartDocument,
    index: i64,
    key: &str,
    topo: &crate::kernel::TopologySummary,
) -> BodyInfo {
    let name = doc
        .body_name(key)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Solid{}", index + 1));
    BodyInfo {
        index,
        name,
        solid: topo.solid,
        visible: doc.body_visible(key),
        shells: topo.shells as i64,
        faces: topo.faces as i64,
        edges: topo.edges as i64,
        vertices: topo.vertices as i64,
        key: key.to_owned(),
        ..BodyInfo::default()
    }
}

fn handle_range_box(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyRangeBoxArgs = decode_json(METHOD_BODY_RANGE_BOX, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, &args.body_key)?;
    let res = solid
        .body_range_box(
            evaluated.scope(),
            evaluated.document_guid(),
            args.precise,
            args.oriented,
        )
        .map_err(|e| wire_err(METHOD_BODY_RANGE_BOX, e))?;
    encode_json(&res)
}

fn handle_is_point_inside(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: IsPointInsideArgs = decode_json(METHOD_BODY_IS_POINT_INSIDE, json)?;
    let point = xyz_slice(args.point.as_deref(), "point")?;
    let shell = args.shell_index.as_deref().copied();
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let containment = solid
        .body_is_point_inside(
            evaluated.scope(),
            evaluated.document_guid(),
            shell,
            point,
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
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_validate(
            evaluated.scope(),
            evaluated.document_guid(),
            args.check_level,
        )
        .map_err(|e| wire_err(METHOD_BODY_VALIDATE, e))?;
    encode_json(&res)
}

fn handle_body_shells(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_SHELLS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_shells(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(METHOD_BODY_SHELLS, e))?;
    encode_json(&res)
}

fn handle_body_wires(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_WIRES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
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
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_convexity_edges(
            evaluated.scope(),
            evaluated.document_guid(),
            &args.collection,
        )
        .map_err(|e| wire_err(METHOD_BODY_CONVEXITY_EDGES, e))?;
    encode_json(&res)
}

fn handle_edge_geometry(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyEdgeGeometryArgs = decode_json(METHOD_BODY_EDGE_GEOMETRY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, &args.body_key)?;
    let res = solid
        .body_edge_geometry(
            evaluated.scope(),
            evaluated.document_guid(),
            &args.edge_key,
            args.as_nurbs,
        )
        .map_err(|e| wire_err(METHOD_BODY_EDGE_GEOMETRY, e))?;
    encode_json(&EdgeGeometryReply {
        curve: &res.curve,
        param_range: res.param_range,
        reversed: res.reversed,
        form: res.form.as_deref(),
    })
}

fn handle_find_using_ray(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FindUsingRayArgs = decode_json(METHOD_BODY_FIND_USING_RAY, json)?;
    let origin = xyz_slice(args.origin.as_deref(), "origin")?;
    let direction = xyz_slice(args.direction.as_deref(), "direction")?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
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

fn handle_body_facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateFacetsArgs = decode_json(METHOD_BODY_CALCULATE_FACETS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_calculate_facets(
            evaluated.scope(),
            evaluated.document_guid(),
            args.tolerance,
            args.include_texture_map,
        )
        .map_err(|e| wire_err(METHOD_BODY_CALCULATE_FACETS, e))?;
    encode_json(&res)
}

fn handle_body_strokes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CalculateStrokesArgs = decode_json(METHOD_BODY_CALCULATE_STROKES, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_calculate_strokes(evaluated.scope(), evaluated.document_guid(), args.tolerance)
        .map_err(|e| wire_err(METHOD_BODY_CALCULATE_STROKES, e))?;
    encode_json(&res)
}

fn handle_face_facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FaceFacetsArgs = decode_json(METHOD_FACE_CALCULATE_FACETS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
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
    let solid = body_at(&evaluated, args.body_index, "")?;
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

fn handle_bind_transient_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BindTransientKeyArgs = decode_json(METHOD_BODY_BIND_TRANSIENT_KEY, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, args.body_index, "")?;
    let res = solid
        .body_bind_transient_key(
            evaluated.scope(),
            evaluated.document_guid(),
            args.transient_key,
        )
        .map_err(|e| wire_err(METHOD_BODY_BIND_TRANSIENT_KEY, e))?;
    encode_json(&res)
}

fn xyz_slice(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], DomainError> {
    let Some(v) = raw else {
        return Err(wire_err(label, "3-element [x, y, z] array"));
    };
    if v.len() != 3 || !v.iter().all(|c| c.is_finite()) {
        return Err(wire_err(
            format!("{label} {v:?}"),
            "3 finite [x, y, z] coordinates",
        ));
    }
    Ok([v[0], v[1], v[2]])
}
