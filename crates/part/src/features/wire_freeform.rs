// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `freeform.*` (`setLevel`, `moveVertices`, `creaseEdges`, `getCage`,
//! `convertToNurbs`) served by `PartFeatureSlice` and `WorkspaceHost` (#4304).

use crate::{
    document::{FreeformCageEdits, PartDocument},
    eval::PartEvaluationService,
    feature::{
        AuthoredFeature, FeatureId,
        freeform::FreeformDefinition,
        non_parametric_base::{
            BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
        surfacing_feature::{SubdEdgeCrease, SurfacingOperation, freeform_to_subd_cage},
    },
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing::build_feature_outputs,
    },
    kernel::body_queries::hex_key,
    surfacing::subd::SubdCage,
};
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FeatureDetail, FeatureDetailResult, FeatureInfo, FreeformCageEdge,
    FreeformCageFace, FreeformConvertToNurbsArgs, FreeformConvertToNurbsResult,
    FreeformGetCageArgs, FreeformGetCageResult, METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_FREEFORM_CREASE_EDGES, METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_SET_LEVEL, MoveFreeformVerticesArgs, SetFreeformLevelArgs,
};
use oblikovati_foundation::{DatumFeatureId, DomainError};

/// The health of a feature with a body.
const HEALTHY: &str = "healthy";

/// Dispatch `freeform.*` wire methods on a live [`PartDocument`].
pub(super) fn try_dispatch_freeform(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_FREEFORM_SET_LEVEL => handle_set_level(doc, eval, json),
        METHOD_FREEFORM_MOVE_VERTICES => handle_move_vertices(doc, eval, json),
        METHOD_FREEFORM_CREASE_EDGES => handle_crease_edges(doc, eval, json),
        METHOD_FREEFORM_GET_CAGE => handle_get_cage(doc, json),
        METHOD_FREEFORM_CONVERT_TO_NURBS => handle_convert_to_nurbs(doc, eval, json),
        _ => return None,
    })
}

/// The reply to a changed cage. Its health names the cause when the cage gives no body, for example
/// after a move of vertices onto other vertices (#4405).
fn edited_cage_reply(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    mut feature: FeatureDetail,
) -> Result<String, DomainError> {
    feature.feature_info.health = cage_health(doc, eval, feature.feature_info.id)?;
    encode_json(&FeatureDetailResult { feature })
}

fn cage_health(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: u64,
) -> Result<String, DomainError> {
    let cause = eval
        .evaluate(doc)?
        .feature_health_summary(DatumFeatureId(id));
    Ok(match cause.is_empty() {
        true => HEALTHY.to_owned(),
        false => cause,
    })
}

fn handle_set_level(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetFreeformLevelArgs = decode_json(METHOD_FREEFORM_SET_LEVEL, json)?;
    let (detail, _) = resolve_freeform(doc, args.id, METHOD_FREEFORM_SET_LEVEL)?;
    if !(0..=6).contains(&args.level) {
        return Err(wire_err(
            METHOD_FREEFORM_SET_LEVEL,
            format!("level {} out of range (expected 0..=6)", args.level),
        ));
    }
    doc.mutate_freeform_cage(args.id, |st| st.level = args.level);
    edited_cage_reply(doc, eval, detail)
}

fn handle_move_vertices(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: MoveFreeformVerticesArgs = decode_json(METHOD_FREEFORM_MOVE_VERTICES, json)?;
    validate_translation(&args.translation, METHOD_FREEFORM_MOVE_VERTICES)?;
    let (detail, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_MOVE_VERTICES)?;
    let cage = build_base_cage(doc, &def, METHOD_FREEFORM_MOVE_VERTICES)?;
    let raw_verts = args.vertices.unwrap_or_default();
    let indices = parse_cage_indices(
        cage.vertices.len(),
        &raw_verts,
        METHOD_FREEFORM_MOVE_VERTICES,
    )?;
    doc.mutate_freeform_cage(args.id, |st| {
        apply_vertex_offsets(st, &indices, args.translation);
    });
    edited_cage_reply(doc, eval, detail)
}

fn validate_translation(delta: &[f64; 3], method: &str) -> Result<(), DomainError> {
    if delta.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            method,
            format!("translation {delta:?}: expected 3 finite coordinates"),
        ));
    }
    Ok(())
}

fn apply_vertex_offsets(st: &mut FreeformCageEdits, indices: &[usize], delta: [f64; 3]) {
    for &idx in indices {
        let entry = st.vertex_offsets.entry(idx).or_insert([0.0; 3]);
        entry[0] += delta[0];
        entry[1] += delta[1];
        entry[2] += delta[2];
    }
}

fn handle_crease_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CreaseFreeformEdgesArgs = decode_json(METHOD_FREEFORM_CREASE_EDGES, json)?;
    validate_crease_sharpness(args.sharpness)?;
    let (detail, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_CREASE_EDGES)?;
    let cage = build_base_cage(doc, &def, METHOD_FREEFORM_CREASE_EDGES)?;
    let edges = args.edges.unwrap_or_default();
    let parsed = parse_crease_edges(cage.vertices.len(), &edges)?;
    doc.mutate_freeform_cage(args.id, |st| {
        for pair in parsed {
            st.edge_creases.insert(pair, args.sharpness);
        }
    });
    edited_cage_reply(doc, eval, detail)
}

fn validate_crease_sharpness(sharpness: f64) -> Result<(), DomainError> {
    if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
        return Err(wire_err(
            METHOD_FREEFORM_CREASE_EDGES,
            format!("sharpness {sharpness} out of range (expected 0.0..=1.0)"),
        ));
    }
    Ok(())
}

fn parse_crease_edges(limit: usize, edges: &[[i64; 2]]) -> Result<Vec<[usize; 2]>, DomainError> {
    if edges.is_empty() {
        return Err(wire_err(
            METHOD_FREEFORM_CREASE_EDGES,
            format!("edges {edges:?}: expected at least one cage edge [v0, v1]"),
        ));
    }
    let mut out = Vec::with_capacity(edges.len());
    for edge in edges {
        let pair = parse_cage_indices(limit, edge, METHOD_FREEFORM_CREASE_EDGES)?;
        if pair[0] == pair[1] {
            return Err(wire_err(
                METHOD_FREEFORM_CREASE_EDGES,
                format!("edge {edge:?}: expected two distinct vertex indices"),
            ));
        }
        out.push([pair[0].min(pair[1]), pair[0].max(pair[1])]);
    }
    Ok(out)
}

fn handle_get_cage(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: FreeformGetCageArgs = decode_json(METHOD_FREEFORM_GET_CAGE, json)?;
    if let Some(cage) = surfacing_cage(doc, args.id)? {
        return encode_json(&cage);
    }
    let (_, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_GET_CAGE)?;
    let mut cage = build_base_cage(doc, &def, METHOD_FREEFORM_GET_CAGE)?;
    let edits = doc.freeform_cage(args.id);
    apply_cage_edits_to_vertices(&mut cage.vertices, edits);
    let faces = cage_faces_to_wire(&cage.faces);
    let creased = cage_creases_to_wire(edits);
    encode_json(&FreeformGetCageResult {
        id: args.id,
        level: edits.map_or(0, |st| st.level),
        vertices: Some(cage.vertices),
        faces: Some(faces),
        creased_edges: (!creased.is_empty()).then_some(creased),
    })
}

/// The cage of a subdivision body that a surface tool made, as its sources make it now. Other
/// features have none here (#4405).
fn surfacing_cage(
    doc: &PartDocument,
    id: u64,
) -> Result<Option<FreeformGetCageResult>, DomainError> {
    let (_, feature) = find_authored_feature(doc, id, METHOD_FREEFORM_GET_CAGE)?;
    let PartFeatureDefinition::Surfacing(definition) = feature.definition() else {
        return Ok(None);
    };
    let made = definition.resolve_with_snapshot(&doc.to_eval_snapshot(), Some(FeatureId(id)));
    let made = made.map_err(|cause| wire_err(METHOD_FREEFORM_GET_CAGE, cause))?;
    Ok(cage_to_wire(id, made))
}

fn cage_to_wire(id: u64, made: SurfacingOperation) -> Option<FreeformGetCageResult> {
    let SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases,
        ..
    } = made
    else {
        return None;
    };
    Some(FreeformGetCageResult {
        id,
        level: subdiv_levels as i64,
        vertices: Some(vertices),
        faces: Some(cage_faces_to_wire(&faces)),
        creased_edges: creases_to_wire(&edge_creases),
    })
}

fn creases_to_wire(creases: &[SubdEdgeCrease]) -> Option<Vec<FreeformCageEdge>> {
    let edges = creases.iter().map(|crease| FreeformCageEdge {
        a: crease.v0 as i64,
        b: crease.v1 as i64,
        sharpness: crease.sharpness,
    });
    (!creases.is_empty()).then(|| edges.collect())
}

fn apply_cage_edits_to_vertices(vertices: &mut [[f64; 3]], edits: Option<&FreeformCageEdits>) {
    let Some(st) = edits else {
        return;
    };
    for (&idx, &delta) in &st.vertex_offsets {
        if let Some(v) = vertices.get_mut(idx) {
            v[0] += delta[0];
            v[1] += delta[1];
            v[2] += delta[2];
        }
    }
}

fn cage_faces_to_wire(faces: &[Vec<usize>]) -> Vec<FreeformCageFace> {
    faces
        .iter()
        .map(|f| FreeformCageFace {
            vertices: Some(f.iter().map(|&idx| idx as i64).collect()),
        })
        .collect()
}

fn cage_creases_to_wire(edits: Option<&FreeformCageEdits>) -> Vec<FreeformCageEdge> {
    let Some(st) = edits else {
        return Vec::new();
    };
    st.edge_creases
        .iter()
        .map(|(&[a, b], &sharpness)| FreeformCageEdge {
            a: a as i64,
            b: b as i64,
            sharpness,
        })
        .collect()
}

fn handle_convert_to_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FreeformConvertToNurbsArgs = decode_json(METHOD_FREEFORM_CONVERT_TO_NURBS, json)?;
    let (src_detail, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_CONVERT_TO_NURBS)?;
    let superseded = args
        .replace
        .then(|| find_feature_body_key(doc, eval, FeatureId(args.id)))
        .flatten();
    let converted = build_converted_nurbs_def(doc, &def, args.id)?;
    let npb = PartFeatureDefinition::NonParametricBase(Box::new(converted));
    let name = converted_feature_name(doc, &src_detail.feature_info.name, &args.name);
    let new_fid = doc.append_feature(&name, npb)?;
    if args.replace {
        doc.set_suppressed(FeatureId(args.id), true)?;
    }
    build_convert_reply(doc, eval, new_fid, superseded)
}

fn build_converted_nurbs_def(
    doc: &PartDocument,
    def: &FreeformDefinition,
    feature_id: u64,
) -> Result<NonParametricBaseDefinition, DomainError> {
    let mut cage = build_base_cage(doc, def, METHOD_FREEFORM_CONVERT_TO_NURBS)?;
    let edits = doc.freeform_cage(feature_id);
    apply_cage_edits_to_vertices(&mut cage.vertices, edits);
    let mut model = subd_cage_to_nurbs_body(cage, edits)?;
    model.solid = false;
    NonParametricBaseDefinition::new(model, NonParametricBaseOutputType::Surface)
        .map_err(|e| wire_err(METHOD_FREEFORM_CONVERT_TO_NURBS, e))
}

fn subd_cage_to_nurbs_body(
    cage: SubdCage,
    edits: Option<&FreeformCageEdits>,
) -> Result<BrepBodyModel, DomainError> {
    let subdiv_levels = edits.map_or(1, |st| st.level.clamp(1, 3) as usize);
    let edge_creases = edits
        .into_iter()
        .flat_map(|st| st.edge_creases.iter())
        .map(|(&[v0, v1], &sharpness)| SubdEdgeCrease { v0, v1, sharpness })
        .collect();
    let op = SurfacingOperation::SubdSurface {
        vertices: cage.vertices,
        faces: cage.faces,
        subdiv_levels,
        edge_creases,
        vertex_creases: Default::default(),
    };
    op.build_body_model()
        .map_err(|e| wire_err(METHOD_FREEFORM_CONVERT_TO_NURBS, e))
}

fn converted_feature_name(doc: &PartDocument, source_name: &str, requested: &str) -> String {
    let trimmed = requested.trim();
    if !trimmed.is_empty() {
        return trimmed.to_owned();
    }
    let base = format!("{source_name} NURBS");
    if doc.features().features().iter().all(|f| f.name() != base) {
        return base;
    }
    (2usize..)
        .map(|n| format!("{source_name} NURBS{n}"))
        .find(|cand| doc.features().features().iter().all(|f| f.name() != cand))
        .unwrap_or_else(|| "FreeformNurbs1".to_owned())
}

fn build_convert_reply(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    new_fid: FeatureId,
    superseded: Option<String>,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let (index, feat) = find_authored_feature(doc, new_fid.0, METHOD_FREEFORM_CONVERT_TO_NURBS)?;
    let mut outputs = build_feature_outputs(new_fid, &evaluated);
    outputs.superseded_body_keys = superseded.map(|k| vec![k]);
    let mut detail = build_feature_detail_entry(feat, index);
    detail.feature_info.health = cage_health(doc, eval, new_fid.0)?;
    detail.outputs = Some(Box::new(outputs.clone()));
    encode_json(&FreeformConvertToNurbsResult {
        feature: detail,
        outputs,
    })
}

fn find_feature_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> Option<String> {
    let evaluated = eval.evaluate(doc).ok()?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
        .and_then(|(_, solid)| solid.body_reference_key(scope, guid).ok().map(hex_key))
}

fn build_base_cage(
    doc: &PartDocument,
    def: &FreeformDefinition,
    method: &str,
) -> Result<SubdCage, DomainError> {
    freeform_to_subd_cage(&doc.to_eval_snapshot(), def).map_err(|e| wire_err(method, e))
}

fn resolve_freeform(
    doc: &PartDocument,
    id: u64,
    method: &str,
) -> Result<(FeatureDetail, FreeformDefinition), DomainError> {
    let (index, feature) = find_authored_feature(doc, id, method)?;
    let PartFeatureDefinition::Freeform(def) = feature.definition() else {
        return Err(wire_err(
            method,
            format!(
                "feature {id} has kind {:?}: expected a freeform body",
                feature.definition().kind()
            ),
        ));
    };
    Ok((
        build_feature_detail_entry(feature, index),
        def.as_ref().clone(),
    ))
}

fn find_authored_feature<'a>(
    doc: &'a PartDocument,
    id: u64,
    method: &str,
) -> Result<(usize, &'a AuthoredFeature<PartFeatureDefinition>), DomainError> {
    let fid = DatumFeatureId(id);
    doc.features()
        .features()
        .iter()
        .enumerate()
        .find(|(_, f)| f.id() == fid)
        .ok_or_else(|| {
            wire_err(
                method,
                format!("feature id {id}: expected existing feature id"),
            )
        })
}

fn build_feature_detail_entry(
    feature: &AuthoredFeature<PartFeatureDefinition>,
    index: usize,
) -> FeatureDetail {
    FeatureDetail {
        feature_info: FeatureInfo {
            id: feature.id().0,
            name: feature.name().to_owned(),
            kind: feature.definition().kind().to_owned(),
            suppressed: feature.suppressed(),
            health: HEALTHY.to_owned(),
        },
        index: index as i64,
        ..FeatureDetail::default()
    }
}

fn parse_cage_indices(
    cage_count: usize,
    indices: &[i64],
    method: &str,
) -> Result<Vec<usize>, DomainError> {
    if indices.is_empty() {
        return Err(wire_err(
            method,
            format!("indices {indices:?}: expected at least one cage vertex index"),
        ));
    }
    indices
        .iter()
        .map(|&i| check_one_cage_index(cage_count, i, method))
        .collect()
}

fn check_one_cage_index(cage_count: usize, i: i64, method: &str) -> Result<usize, DomainError> {
    usize::try_from(i)
        .ok()
        .filter(|&u| u < cage_count)
        .ok_or_else(|| {
            wire_err(
                method,
                format!("cage vertex {i} out of range (expected 0..{cage_count})"),
            )
        })
}
