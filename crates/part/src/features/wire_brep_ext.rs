// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-7 extended transient B-Rep (`brep.*`) wire handlers.

use crate::{
    document::PartDocument,
    eval::{PartEvaluationService, body_wire::body_to_wire},
    features::{
        wire_ext::{decode_json, encode_json, wire_body_queries::body_at},
        wire_helpers::wire_err,
    },
    kernel::TransientBrepRegistry,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

pub(super) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BREP_COPY => handle_copy(doc, eval, json),
        METHOD_BREP_TRANSFORM => handle_transform(eval, json),
        METHOD_BREP_BOOLEAN => handle_boolean(doc, eval, json),
        METHOD_BREP_DELETE_FACES => handle_delete_faces(eval, json),
        METHOD_BREP_SECTION_WITH_PLANE => handle_section(doc, eval, json),
        METHOD_BREP_SILHOUETTE => handle_silhouette(doc, eval, json),
        _ => return try_dispatch_more(doc, eval, method, json),
    })
}

fn try_dispatch_more(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BREP_OFFSET_FACES => handle_offset_faces(doc, eval, json),
        METHOD_BREP_RULED_SURFACE => handle_ruled_surface(doc, eval, json),
        METHOD_BREP_IMPRINT => handle_imprint(doc, eval, json),
        METHOD_BREP_IDENTICAL_BODIES => handle_identical(doc, eval, json),
        METHOD_BREP_TO_DEFINITION => handle_to_definition(doc, eval, json),
        _ => return None,
    })
}

enum SourceRef {
    Handle(i64),
    BodyIndex(i64),
}

fn parse_ref(r: &BrepBodyRef) -> Result<SourceRef, DomainError> {
    if r.handle > 0 && r.body_index.is_some() {
        return Err(wire_err("bodyRef", "set handle OR bodyIndex, not both"));
    }
    if r.handle > 0 {
        return Ok(SourceRef::Handle(r.handle));
    }
    if let Some(idx) = r.body_index.as_deref() {
        return Ok(SourceRef::BodyIndex(*idx));
    }
    Err(wire_err("bodyRef", "expected handle or bodyIndex"))
}

/// Handles of the operands of one operation. A document body has a temporary copy, which
/// [`with_operands`] deletes, because the caller never sees its handle and cannot delete it.
#[derive(Default)]
struct Operands {
    handles: Vec<i64>,
    temporary: Vec<i64>,
}

fn with_operands<R: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    sources: &[&BrepBodyRef],
    run: impl FnOnce(&mut TransientBrepRegistry, &[i64]) -> Result<R, String>,
) -> Result<String, DomainError> {
    let mut operands = Operands::default();
    let resolved = sources
        .iter()
        .try_for_each(|source| resolve_operand(doc, eval, source, &mut operands));
    let registry = eval.transient_brep_mut();
    let outcome = resolved
        .and_then(|()| run(registry, &operands.handles).map_err(|cause| wire_err(method, cause)));
    cleanup_temporary_handles(registry, method, operands.temporary)?;
    encode_json(&outcome?)
}

fn cleanup_temporary_handles(
    registry: &mut TransientBrepRegistry,
    method: &str,
    handles: Vec<i64>,
) -> Result<(), DomainError> {
    for handle in handles {
        registry
            .delete(handle)
            .map_err(|cause| wire_err(method, cause))?;
    }
    Ok(())
}

fn resolve_operand(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: &BrepBodyRef,
    operands: &mut Operands,
) -> Result<(), DomainError> {
    let handle = match parse_ref(source)? {
        SourceRef::Handle(handle) => handle,
        SourceRef::BodyIndex(index) => {
            let handle = copy_doc_body_handle(doc, eval, index, "brep")?;
            operands.temporary.push(handle);
            handle
        }
    };
    operands.handles.push(handle);
    Ok(())
}

fn copy_doc_body_handle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    index: i64,
    method: &str,
) -> Result<i64, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let solid = body_at(&evaluated, index, "")?;
    eval.transient_brep_mut()
        .copy_named_solid(solid, evaluated.scope(), evaluated.document_guid())
        .map(|copy| copy.handle)
        .map_err(|cause| wire_err(method, cause))
}

fn handle_copy(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepCopyArgs = decode_json(METHOD_BREP_COPY, json)?;
    let reply = match parse_ref(&args.source)? {
        SourceRef::Handle(h) => eval.transient_brep_mut().copy_handle(h),
        SourceRef::BodyIndex(idx) => {
            let ev = eval.evaluate(doc)?;
            let solid = body_at(&ev, idx, "")?;
            eval.transient_brep_mut()
                .copy_named_solid(solid, ev.scope(), ev.document_guid())
        }
    }
    .map_err(|e| wire_err(METHOD_BREP_COPY, e))?;
    encode_json(&reply)
}

fn handle_transform(eval: &mut PartEvaluationService, json: &str) -> Result<String, DomainError> {
    let args: BrepTransformArgs = decode_json(METHOD_BREP_TRANSFORM, json)?;
    let matrix = args.matrix.unwrap_or_default();
    let reply = eval
        .transient_brep_mut()
        .transform(args.handle, &matrix)
        .map_err(|e| wire_err(METHOD_BREP_TRANSFORM, e))?;
    encode_json(&reply)
}

fn handle_boolean(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepBooleanArgs = decode_json(METHOD_BREP_BOOLEAN, json)?;
    match parse_ref(&args.tool)? {
        SourceRef::Handle(tool) => {
            let reply = eval
                .transient_brep_mut()
                .boolean_with_handle(args.blank_handle, tool, &args.operation)
                .map_err(|e| wire_err(METHOD_BREP_BOOLEAN, e))?;
            encode_json(&reply)
        }
        SourceRef::BodyIndex(idx) => boolean_with_doc_body(doc, eval, &args, idx),
    }
}

fn boolean_with_doc_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &BrepBooleanArgs,
    idx: i64,
) -> Result<String, DomainError> {
    let ev = eval.evaluate(doc)?;
    let solid = body_at(&ev, idx, "")?;
    let reply = eval
        .transient_brep_mut()
        .boolean_with_named_solid(
            args.blank_handle,
            solid,
            ev.scope(),
            ev.document_guid(),
            &args.operation,
        )
        .map_err(|e| wire_err(METHOD_BREP_BOOLEAN, e))?;
    encode_json(&reply)
}

fn handle_delete_faces(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepDeleteFacesArgs = decode_json(METHOD_BREP_DELETE_FACES, json)?;
    let keys = args.face_keys.unwrap_or_default();
    let reply = eval
        .transient_brep_mut()
        .delete_faces(args.handle, &keys, args.keep_instead)
        .map_err(|e| wire_err(METHOD_BREP_DELETE_FACES, e))?;
    encode_json(&reply)
}

fn handle_section(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepSectionArgs = decode_json(METHOD_BREP_SECTION_WITH_PLANE, json)?;
    let (origin, normal) = (args.plane_origin.as_deref(), args.plane_normal.as_deref());
    with_operands(
        doc,
        eval,
        METHOD_BREP_SECTION_WITH_PLANE,
        &[&args.source],
        |reg, on| reg.section_with_plane(on[0], origin, normal),
    )
}

fn handle_silhouette(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepSilhouetteArgs = decode_json(METHOD_BREP_SILHOUETTE, json)?;
    let view = args.view_direction.as_deref();
    with_operands(
        doc,
        eval,
        METHOD_BREP_SILHOUETTE,
        &[&args.source],
        |registry, on| registry.silhouette(on[0], &args.face_key, view, args.include_boundary),
    )
}

fn handle_offset_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepOffsetFacesArgs = decode_json(METHOD_BREP_OFFSET_FACES, json)?;
    let keys = args.face_keys.unwrap_or_default();
    with_operands(
        doc,
        eval,
        METHOD_BREP_OFFSET_FACES,
        &[&args.source],
        |registry, on| registry.offset_faces(on[0], &keys, args.distance, args.reverse),
    )
}

fn handle_ruled_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepRuledSurfaceArgs = decode_json(METHOD_BREP_RULED_SURFACE, json)?;
    let (one, two) = (&args.section_one, &args.section_two);
    with_operands(
        doc,
        eval,
        METHOD_BREP_RULED_SURFACE,
        &[&one.body, &two.body],
        |registry, on| registry.ruled_surface(on[0], one.wire_index, on[1], two.wire_index),
    )
}

fn handle_imprint(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepImprintArgs = decode_json(METHOD_BREP_IMPRINT, json)?;
    let sources = [&args.body_one, &args.body_two];
    with_operands(doc, eval, METHOD_BREP_IMPRINT, &sources, |registry, on| {
        registry.imprint(on[0], on[1])
    })
}

fn handle_identical(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepIdenticalBodiesArgs = decode_json(METHOD_BREP_IDENTICAL_BODIES, json)?;
    let sources = args.sources.unwrap_or_default();
    let sources: Vec<&BrepBodyRef> = sources.iter().collect();
    let reflect = args.match_reflection.as_deref().copied().unwrap_or(true);
    with_operands(
        doc,
        eval,
        METHOD_BREP_IDENTICAL_BODIES,
        &sources,
        |registry, on| registry.identical_bodies(on, args.tolerance, args.match_topology, reflect),
    )
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToDefReq {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    as_nurbs: bool,
}

fn handle_to_definition(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ToDefReq = decode_json(METHOD_BREP_TO_DEFINITION, json)?;
    let evaluated = eval.evaluate(doc)?;
    let key = args.body_key.as_deref().unwrap_or_default();
    let solid = body_at(&evaluated, args.body_index, key)?;
    let model = solid
        .body_to_definition(evaluated.scope(), evaluated.document_guid(), args.as_nurbs)
        .map_err(|e| wire_err(METHOD_BREP_TO_DEFINITION, e))?;
    encode_json(&BrepToDefinitionResult {
        definition: body_to_wire(&model),
    })
}
