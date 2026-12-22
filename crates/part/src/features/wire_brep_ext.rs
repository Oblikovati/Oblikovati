// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-7 extended transient B-Rep (`brep.*`) and planar wire offset wire handlers.

use crate::{
    document::PartDocument,
    eval::{PartEvaluationService, body_wire::body_to_wire},
    features::{
        wire_ext::{decode_json, encode_json, wire_body_queries::body_at},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::Deserialize;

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
        METHOD_BREP_OFFSET_FACES => handle_offset_faces(doc, eval, json),
        METHOD_BREP_RULED_SURFACE => handle_ruled_surface(doc, eval, json),
        METHOD_BREP_IMPRINT => handle_imprint(doc, eval, json),
        METHOD_BREP_IDENTICAL_BODIES => handle_identical(doc, eval, json),
        METHOD_BREP_TO_DEFINITION => handle_to_definition(doc, eval, json),
        METHOD_WIRE_OFFSET_PLANAR => handle_wire_offset_planar(eval, json),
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

fn resolve_handle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    r: &BrepBodyRef,
) -> Result<i64, DomainError> {
    match parse_ref(r)? {
        SourceRef::Handle(h) => {
            eval.transient_brep()
                .describe(h)
                .map_err(|e| wire_err("brep", e))?;
            Ok(h)
        }
        SourceRef::BodyIndex(idx) => {
            let evaluated = eval.evaluate(doc)?;
            let solid = body_at(&evaluated, idx, "")?;
            let adopted = eval
                .transient_brep_mut()
                .copy_named_solid(solid, evaluated.scope(), evaluated.document_guid())
                .map_err(|e| wire_err("brep", e))?;
            Ok(adopted.handle)
        }
    }
}

fn handle_copy(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepCopyArgs = decode_json(METHOD_BREP_COPY, json)?;
    let reply = match parse_ref(&args.source)? {
        SourceRef::Handle(h) => eval
            .transient_brep_mut()
            .copy_handle(h)
            .map_err(|e| wire_err(METHOD_BREP_COPY, e))?,
        SourceRef::BodyIndex(idx) => {
            let evaluated = eval.evaluate(doc)?;
            let solid = body_at(&evaluated, idx, "")?;
            eval.transient_brep_mut()
                .copy_named_solid(solid, evaluated.scope(), evaluated.document_guid())
                .map_err(|e| wire_err(METHOD_BREP_COPY, e))?
        }
    };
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
    let reply = match parse_ref(&args.tool)? {
        SourceRef::Handle(tool) => eval
            .transient_brep_mut()
            .boolean_with_handle(args.blank_handle, tool, &args.operation)
            .map_err(|e| wire_err(METHOD_BREP_BOOLEAN, e))?,
        SourceRef::BodyIndex(idx) => {
            let evaluated = eval.evaluate(doc)?;
            let solid = body_at(&evaluated, idx, "")?;
            eval.transient_brep_mut()
                .boolean_with_named_solid(
                    args.blank_handle,
                    solid,
                    evaluated.scope(),
                    evaluated.document_guid(),
                    &args.operation,
                )
                .map_err(|e| wire_err(METHOD_BREP_BOOLEAN, e))?
        }
    };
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
    let h = resolve_handle(doc, eval, &args.source)?;
    let reply = eval
        .transient_brep_mut()
        .section_with_plane(
            h,
            args.plane_origin.as_deref(),
            args.plane_normal.as_deref(),
        )
        .map_err(|e| wire_err(METHOD_BREP_SECTION_WITH_PLANE, e))?;
    encode_json(&reply)
}

fn handle_silhouette(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepSilhouetteArgs = decode_json(METHOD_BREP_SILHOUETTE, json)?;
    let h = resolve_handle(doc, eval, &args.source)?;
    let reply = eval
        .transient_brep_mut()
        .silhouette(
            h,
            &args.face_key,
            args.view_direction.as_deref(),
            args.include_boundary,
        )
        .map_err(|e| wire_err(METHOD_BREP_SILHOUETTE, e))?;
    encode_json(&reply)
}

fn handle_offset_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepOffsetFacesArgs = decode_json(METHOD_BREP_OFFSET_FACES, json)?;
    let h = resolve_handle(doc, eval, &args.source)?;
    let keys = args.face_keys.unwrap_or_default();
    let reply = eval
        .transient_brep_mut()
        .offset_faces(h, &keys, args.distance, args.reverse)
        .map_err(|e| wire_err(METHOD_BREP_OFFSET_FACES, e))?;
    encode_json(&reply)
}

fn handle_ruled_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepRuledSurfaceArgs = decode_json(METHOD_BREP_RULED_SURFACE, json)?;
    let h1 = resolve_handle(doc, eval, &args.section_one.body)?;
    let h2 = resolve_handle(doc, eval, &args.section_two.body)?;
    let reply = eval
        .transient_brep_mut()
        .ruled_surface(
            h1,
            args.section_one.wire_index,
            h2,
            args.section_two.wire_index,
        )
        .map_err(|e| wire_err(METHOD_BREP_RULED_SURFACE, e))?;
    encode_json(&reply)
}

fn handle_imprint(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepImprintArgs = decode_json(METHOD_BREP_IMPRINT, json)?;
    let h1 = resolve_handle(doc, eval, &args.body_one)?;
    let h2 = resolve_handle(doc, eval, &args.body_two)?;
    let reply = eval
        .transient_brep_mut()
        .imprint(h1, h2)
        .map_err(|e| wire_err(METHOD_BREP_IMPRINT, e))?;
    encode_json(&reply)
}

fn handle_identical(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepIdenticalBodiesArgs = decode_json(METHOD_BREP_IDENTICAL_BODIES, json)?;
    let sources = args.sources.unwrap_or_default();
    let mut handles = Vec::with_capacity(sources.len());
    for src in &sources {
        handles.push(resolve_handle(doc, eval, src)?);
    }
    let reflect = args.match_reflection.as_deref().copied().unwrap_or(true);
    let reply = eval
        .transient_brep()
        .identical_bodies(&handles, args.tolerance, args.match_topology, reflect)
        .map_err(|e| wire_err(METHOD_BREP_IDENTICAL_BODIES, e))?;
    encode_json(&reply)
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

fn handle_wire_offset_planar(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: OffsetPlanarWireArgs = decode_json(METHOD_WIRE_OFFSET_PLANAR, json)?;
    if args.wire_index < 0 || !args.distance.is_finite() || args.distance == 0.0 {
        return Err(wire_err(
            METHOD_WIRE_OFFSET_PLANAR,
            "invalid wireIndex or distance",
        ));
    }
    let normal = args
        .normal
        .as_deref()
        .filter(|n| n.len() == 3 && n.iter().all(|v| v.is_finite()))
        .ok_or_else(|| {
            wire_err(
                METHOD_WIRE_OFFSET_PLANAR,
                "expected finite 3-element normal",
            )
        })?;
    let n2 = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
    if n2 <= crate::tolerances::SINGULARITY_TOL * crate::tolerances::SINGULARITY_TOL {
        return Err(wire_err(
            METHOD_WIRE_OFFSET_PLANAR,
            "normal must be non-zero",
        ));
    }
    if !matches!(
        args.corner_closure.as_str(),
        "" | "arc" | "round" | "miter" | "intersection"
    ) {
        return Err(wire_err(
            METHOD_WIRE_OFFSET_PLANAR,
            format!("unknown cornerClosure {:?}", args.corner_closure),
        ));
    }
    if args.handle <= 0 {
        return Err(wire_err(
            METHOD_WIRE_OFFSET_PLANAR,
            format!(
                "no planar wire {} on body {}",
                args.wire_index, args.body_index
            ),
        ));
    }
    let copied = eval
        .transient_brep_mut()
        .copy_handle(args.handle)
        .map_err(|e| wire_err(METHOD_WIRE_OFFSET_PLANAR, e))?;
    encode_json(&OffsetPlanarWireResult {
        handle: copied.handle,
        wires: None,
    })
}
