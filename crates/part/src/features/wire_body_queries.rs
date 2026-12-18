// SPDX-License-Identifier: GPL-2.0-only
//! Body display mutations and geometric/topological query wire handlers (`body.rename`,
//! `body.setVisible`, `body.isPointInside`, `body.validate`, `body.shells`, `body.wires`,
//! `body.convexityEdges`, `body.calculateFacets`, `body.bindTransientKey`,
//! `face.calculateFacets`, `face.calculateStrokes`).
//!
//! `body.rangeBox`, `body.edgeGeometry`, `body.findUsingRay`, and `body.calculateStrokes`
//! are owned by [`crate::features::wire_body_analysis`].

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{body_key_and_topo, build_body_info_entry, decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::{
    BindTransientKeyArgs, BodyIndexArgs, BodyRenameArgs, BodySetVisibleArgs, CalculateFacetsArgs,
    ConvexityEdgesArgs, FaceFacetsArgs, IsPointInsideArgs, IsPointInsideResult,
    METHOD_BODY_BIND_TRANSIENT_KEY, METHOD_BODY_CALCULATE_FACETS, METHOD_BODY_CONVEXITY_EDGES,
    METHOD_BODY_IS_POINT_INSIDE, METHOD_BODY_RENAME, METHOD_BODY_SET_VISIBLE, METHOD_BODY_SHELLS,
    METHOD_BODY_VALIDATE, METHOD_BODY_WIRES, METHOD_FACE_CALCULATE_FACETS,
    METHOD_FACE_CALCULATE_STROKES, ValidateBodyArgs,
};
use oblikovati_foundation::DomainError;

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
        METHOD_BODY_IS_POINT_INSIDE => handle_is_point_inside(doc, eval, json),
        METHOD_BODY_VALIDATE => handle_validate(doc, eval, json),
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
    let (key, topo) = resolve_body_key_and_topo(doc, eval, args.body_index, METHOD_BODY_RENAME)?;
    apply_body_name(doc, &key, args.name);
    let default_name = format!("Solid{}", args.body_index + 1);
    let info = build_body_info_entry(doc, args.body_index, default_name, key, &topo);
    encode_json(&info)
}

fn apply_body_name(doc: &mut PartDocument, key: &str, name: String) {
    if name.is_empty() {
        doc.clear_body_name(key);
    } else {
        doc.set_body_name(key.to_owned(), name);
    }
}

fn resolve_body_key_and_topo(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_index: i64,
    ctx: &'static str,
) -> Result<(String, crate::kernel::TopologySummary), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, body_index, "")?;
    let (raw_key, topo) = body_key_and_topo(solid, &evaluated, ctx)?;
    Ok((hex_key(raw_key), topo))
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
    let default_name = format!("Solid{}", args.body_index + 1);
    encode_json(&build_body_info_entry(
        doc,
        args.body_index,
        default_name,
        key,
        &topo,
    ))
}

fn handle_is_point_inside(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: IsPointInsideArgs = decode_json(METHOD_BODY_IS_POINT_INSIDE, json)?;
    let point = xyz_slice(args.point.as_deref(), "point")?;
    let evaluated = eval.evaluate(doc)?;
    let containment = eval_point_containment(&evaluated, &args, point)?;
    encode_json(&IsPointInsideResult { containment })
}

fn eval_point_containment(
    evaluated: &EvaluatedPart,
    args: &IsPointInsideArgs,
    point: [f64; 3],
) -> Result<String, DomainError> {
    let solid = body_at(evaluated, args.body_index, "")?;
    let shell = args.shell_index.as_deref().copied();
    solid
        .body_is_point_inside(
            evaluated.scope(),
            evaluated.document_guid(),
            shell,
            point,
            args.on_tolerance,
        )
        .map_err(|e| wire_err(METHOD_BODY_IS_POINT_INSIDE, e))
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
        return Err(wire_err(
            format!("{label} {raw:?}"),
            "3-element [x, y, z] array",
        ));
    };
    if v.len() != 3 || !v.iter().all(|c| c.is_finite()) {
        return Err(wire_err(
            format!("{label} {v:?}"),
            "3 finite [x, y, z] coordinates",
        ));
    }
    Ok([v[0], v[1], v[2]])
}
