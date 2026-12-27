// SPDX-License-Identifier: GPL-2.0-only
//! Transient B-Rep wire handlers: handles, primitives, stitch, and face split.
use super::{decode_json, encode_json};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::non_parametric_base::BrepBodyModel,
    features::wire_helpers::wire_err,
    kernel::transient_brep::{BrepOperand, FaceSplitSpec, UvSplitCurve},
};
use oblikovati_api::wire::{
    BrepBodyRef, BrepCreateFromDefinitionArgs, BrepHandleArgs, BrepListResult, BrepSplitFacesArgs,
    BrepStitchArgs, CreatePrimitiveArgs, METHOD_BREP_CREATE_FROM_DEFINITION,
    METHOD_BREP_CREATE_PRIMITIVE, METHOD_BREP_DELETE, METHOD_BREP_DESCRIBE, METHOD_BREP_LIST,
    METHOD_BREP_SPLIT_FACES, METHOD_BREP_STITCH,
};
use oblikovati_foundation::DomainError;

/// Sewing tolerance when a request gives none; the Stitch feature uses the same 0.1 mm default.
const DEFAULT_STITCH_TOLERANCE_CM: f64 = 0.01; // tol:stitch-default — 1e-2 cm independent-source sew gap

/// Dispatch the transient B-Rep (`brep.*`) methods that the live host serves.
pub(crate) fn try_dispatch_brep(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BREP_LIST => handle_brep_list(eval),
        METHOD_BREP_CREATE_PRIMITIVE => handle_brep_primitive(eval, json),
        METHOD_BREP_CREATE_FROM_DEFINITION => handle_brep_from_def(eval, json),
        METHOD_BREP_DESCRIBE => handle_brep_describe(eval, json),
        METHOD_BREP_DELETE => handle_brep_delete(eval, method, json),
        METHOD_BREP_STITCH => handle_brep_stitch(doc, eval, json),
        METHOD_BREP_SPLIT_FACES => handle_brep_split_faces(doc, eval, json),
        _ => return None,
    })
}

fn handle_brep_list(eval: &PartEvaluationService) -> Result<String, DomainError> {
    let handles = eval.transient_brep().list_handles();
    encode_json(&BrepListResult {
        handles: (!handles.is_empty()).then_some(handles),
    })
}

fn handle_brep_primitive(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CreatePrimitiveArgs = decode_json(METHOD_BREP_CREATE_PRIMITIVE, json)?;
    let res = eval
        .transient_brep_mut()
        .create_primitive(&args)
        .map_err(|e| wire_err(METHOD_BREP_CREATE_PRIMITIVE, e))?;
    encode_json(&res)
}

fn handle_brep_describe(eval: &PartEvaluationService, json: &str) -> Result<String, DomainError> {
    let args: BrepHandleArgs = decode_json(METHOD_BREP_DESCRIBE, json)?;
    let res = eval
        .transient_brep()
        .describe(args.handle)
        .map_err(|e| wire_err(METHOD_BREP_DESCRIBE, e))?;
    encode_json(&res)
}

fn handle_brep_delete(
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepHandleArgs = decode_json(method, json)?;
    eval.transient_brep_mut()
        .delete(args.handle)
        .map_err(|e| wire_err(method, e))?;
    encode_json(&oblikovati_api::wire::OKResult { ok: true })
}

fn handle_brep_from_def(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepCreateFromDefinitionArgs = decode_json(METHOD_BREP_CREATE_FROM_DEFINITION, json)?;
    let model = BrepBodyModel::from(&args.definition);
    let res = eval
        .transient_brep_mut()
        .create_from_model_definition(&model)
        .map_err(|e| wire_err(METHOD_BREP_CREATE_FROM_DEFINITION, e))?;
    encode_json(&res)
}

fn handle_brep_stitch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepStitchArgs = decode_json(METHOD_BREP_STITCH, json)?;
    let sources = args.sources.unwrap_or_default();
    let operands = resolve_operands(doc, eval, METHOD_BREP_STITCH, "sources", &sources)?;
    let tolerance = match args.tolerance {
        0.0 => DEFAULT_STITCH_TOLERANCE_CM,
        given => given,
    };
    let reply = eval
        .transient_brep_mut()
        .stitch(&operands, tolerance, args.maintain_as_surface)
        .map_err(|e| wire_err(METHOD_BREP_STITCH, e))?;
    encode_json(&reply)
}

fn to_uv_split_curves(args: &mut BrepSplitFacesArgs) -> Vec<UvSplitCurve> {
    args.uv_curves
        .take()
        .unwrap_or_default()
        .into_iter()
        .map(|curve| UvSplitCurve {
            points: curve.points.unwrap_or_default(),
            associative_id: curve.associative_id,
        })
        .collect()
}

fn handle_brep_split_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let mut args: BrepSplitFacesArgs = decode_json(METHOD_BREP_SPLIT_FACES, json)?;
    let target = resolve_operand(doc, eval, &args.target)
        .map_err(|e| wire_err(METHOD_BREP_SPLIT_FACES, format!("target: {e}")))?;
    let tool_refs = args.tool_bodies.take().unwrap_or_default();
    let tools = resolve_operands(doc, eval, METHOD_BREP_SPLIT_FACES, "toolBodies", &tool_refs)?;
    let spec = FaceSplitSpec {
        face_keys: args.face_keys.take().unwrap_or_default(),
        uv_curves: to_uv_split_curves(&mut args),
        tools,
        keep_parent_keys: args.preserve_associative_i_ds,
    };
    let reply = eval
        .transient_brep_mut()
        .split_faces(&target, &spec)
        .map_err(|e| wire_err(METHOD_BREP_SPLIT_FACES, e))?;
    encode_json(&reply)
}

fn resolve_operands(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    field: &str,
    refs: &[BrepBodyRef],
) -> Result<Vec<BrepOperand>, DomainError> {
    refs.iter()
        .enumerate()
        .map(|(index, body)| {
            resolve_operand(doc, eval, body)
                .map_err(|e| wire_err(method, format!("{field}[{index}]: {e}")))
        })
        .collect()
}

/// Copy the body that `reference` names: a transient handle or a document body, never both.
fn resolve_operand(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    reference: &BrepBodyRef,
) -> Result<BrepOperand, String> {
    match (reference.handle, reference.body_index.as_deref()) {
        (0, Some(&index)) => document_operand(doc, eval, index),
        (handle, None) if handle > 0 => eval.transient_brep().operand_from_handle(handle),
        (handle, index) => Err(format!(
            "handle {handle} with bodyIndex {index:?}: expected exactly one of a 1-based handle or a bodyIndex"
        )),
    }
}

fn document_operand(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    index: i64,
) -> Result<BrepOperand, String> {
    let evaluated = eval.evaluate(doc).map_err(|e| e.to_string())?;
    let slot = usize::try_from(index)
        .ok()
        .and_then(|slot| evaluated.evaluation().ordered_body_slots().nth(slot));
    let (_, body) =
        slot.ok_or_else(|| format!("bodyIndex {index}: expected an existing body index"))?;
    BrepOperand::from_named_solid(body, evaluated.scope(), evaluated.document_guid())
}

#[cfg(test)]
#[path = "brep_ops_tests.rs"]
mod tests;
