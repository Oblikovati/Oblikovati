// SPDX-License-Identifier: GPL-2.0-only
//! Facet and stroke queries of bodies, with the results of each requested tolerance kept until
//! the part changes (`body.calculate*`, `body.existing*`, `body.*Tolerances`).

use crate::features::{
    wire_body_queries::body_at,
    wire_ext::{decode_json, encode_json},
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

pub(in crate::features) fn try_dispatch(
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
        _ => return None,
    })
}

/// The cache key of a body that the evaluated part contains.
fn cache_slot(evaluated: &EvaluatedPart, index: i64) -> Result<usize, DomainError> {
    body_at(evaluated, index, "")?;
    usize::try_from(index).map_err(|e| {
        wire_err(
            format!("body index {index}"),
            format!("non-negative index: {e}"),
        )
    })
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
    let solid = body_at(&evaluated, args.body_index, "")?;
    let idx = cache_slot(&evaluated, args.body_index)?;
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
    let idx = cache_slot(&evaluated, args.body_index)?;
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
    let idx = cache_slot(&evaluated, args.body_index)?;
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
    let solid = body_at(&evaluated, args.body_index, "")?;
    let idx = cache_slot(&evaluated, args.body_index)?;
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
    let idx = cache_slot(&evaluated, args.body_index)?;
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
    let idx = cache_slot(&evaluated, args.body_index)?;
    let tols = eval.stroke_tolerances(idx);
    encode_json(&FacetTolerancesResult {
        tolerances: (!tols.is_empty()).then_some(tols),
    })
}
