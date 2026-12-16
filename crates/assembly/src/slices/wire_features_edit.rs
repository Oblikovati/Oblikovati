// SPDX-License-Identifier: GPL-2.0-only
//! Edit, participant, suppression, rollback, and topology-ref validation handlers
//! for assembly-level features (`assemblyFeatures.*`) (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::{AssemblyWireState, StoredAssemblyFeatureOp},
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_features::{build_features_result, require_positive, validate_revolve_angle},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

pub(super) const MAX_REVOLVE_DEG: f64 = 360.0;

pub(super) fn try_edit_feature(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_FEATURES_EDIT => handle_edit(doc, json),
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS => handle_set_participants(doc, json),
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS => handle_set_participant_paths(doc, json),
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED => handle_set_suppressed(doc, json),
        METHOD_ASSEMBLY_SET_END_OF_FEATURES => handle_set_eof(doc, json),
        _ => return None,
    })
}

fn handle_edit(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: EditAssemblyFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_EDIT, json)?;
    let edits = parse_scalar_edits(args.scalars.as_deref().unwrap_or_default())?;
    let outcome = doc.mutate_wire_state(|st| edit_stored_feature(st, args.id, &edits));
    let feature = outcome.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_FEATURES_EDIT,
            format!("existing assembly feature id, got {}", args.id),
        )
    })??;
    encode_json(&AssemblyFeatureResult { feature })
}

fn edit_stored_feature(
    st: &mut AssemblyWireState,
    id: u64,
    edits: &[(i64, f64, String)],
) -> Option<Result<AssemblyFeatureInfo, DomainError>> {
    let feat = st.features.iter_mut().find(|f| f.id == id)?;
    if let Err(err) = validate_and_apply_scalars(feat, edits) {
        return Some(Err(err));
    }
    if let Some(op) = st.feature_ops.get_mut(&id) {
        sync_op_from_scalars(op, feat.scalars.as_deref().unwrap_or_default());
    }
    Some(Ok(feat.clone()))
}

fn parse_scalar_edits(edits: &[ScalarEdit]) -> Result<Vec<(i64, f64, String)>, DomainError> {
    edits
        .iter()
        .map(|e| {
            let v: f64 = e
                .value
                .trim()
                .parse()
                .ok()
                .filter(|n: &f64| n.is_finite())
                .ok_or_else(|| {
                    wire_err(
                        METHOD_ASSEMBLY_FEATURES_EDIT,
                        format!("finite numeric scalar value, got {:?}", e.value),
                    )
                })?;
            Ok((e.index, v, e.value.clone()))
        })
        .collect()
}

fn validate_and_apply_scalars(
    feat: &mut AssemblyFeatureInfo,
    edits: &[(i64, f64, String)],
) -> Result<(), DomainError> {
    let scalars = feat.scalars.as_mut().ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_FEATURES_EDIT,
            format!("editable scalars on feature {}, got 0 scalars", feat.id),
        )
    })?;
    for &(idx, val, _) in edits {
        let pos = find_scalar_pos(scalars, idx)?;
        validate_scalar_range(&scalars[pos].label, val)?;
    }
    for &(idx, val, ref expr) in edits {
        let pos = find_scalar_pos(scalars, idx)?;
        scalars[pos].value = val;
        scalars[pos].expression = expr.clone();
    }
    Ok(())
}

fn find_scalar_pos(scalars: &[FeatureScalar], index: i64) -> Result<usize, DomainError> {
    scalars
        .iter()
        .position(|s| s.index == index)
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_FEATURES_EDIT,
                format!("scalar index in 0..{}, got {index}", scalars.len()),
            )
        })
}

fn validate_scalar_range(label: &str, val: f64) -> Result<(), DomainError> {
    match label {
        "Distance" | "Radius" | "Diameter" | "Depth" | "Width" | "Height" => {
            require_positive(METHOD_ASSEMBLY_FEATURES_EDIT, label, val)
        }
        "Angle" => validate_revolve_angle(METHOD_ASSEMBLY_FEATURES_EDIT, val),
        _ => Ok(()),
    }
}

fn sync_op_from_scalars(op: &mut StoredAssemblyFeatureOp, scalars: &[FeatureScalar]) {
    let v = |i: usize, def: f64| scalars.get(i).map_or(def, |s| s.value);
    match op {
        StoredAssemblyFeatureOp::Extrude { distance, .. } => *distance = v(0, *distance),
        StoredAssemblyFeatureOp::Revolve { angle, .. } => *angle = v(0, *angle),
        StoredAssemblyFeatureOp::Sweep { twist, .. } => *twist = v(0, *twist),
        StoredAssemblyFeatureOp::Hole {
            diameter, depth, ..
        } => {
            (*diameter, *depth) = (v(0, *diameter), v(1, *depth));
        }
        StoredAssemblyFeatureOp::Fillet { radius, .. } => *radius = v(0, *radius),
        StoredAssemblyFeatureOp::Chamfer { distance, .. } => *distance = v(0, *distance),
        StoredAssemblyFeatureOp::MoveFace { translation, .. } => {
            *translation = [
                v(0, translation[0]),
                v(1, translation[1]),
                v(2, translation[2]),
            ];
        }
        StoredAssemblyFeatureOp::BoxCut {
            tool_min, tool_max, ..
        } => {
            *tool_max = [
                tool_min[0] + v(0, 1.0),
                tool_min[1] + v(1, 1.0),
                tool_min[2] + v(2, 1.0),
            ];
        }
        StoredAssemblyFeatureOp::ProxyCut { .. } => {}
    }
}

fn handle_set_participants(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetAssemblyParticipantsArgs =
        decode_json(METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS, json)?;
    let list = args.participants.unwrap_or_default();
    for &occ_id in &list {
        let _ = doc.find_occurrence(occ_id)?;
    }
    let updated = doc.mutate_wire_state(|st| {
        let feat = st.features.iter_mut().find(|f| f.id == args.id)?;
        feat.participants = Some(list);
        Some(feat.clone())
    });
    let feature = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
            format!("existing assembly feature id, got {}", args.id),
        )
    })?;
    encode_json(&AssemblyFeatureResult { feature })
}

fn handle_set_participant_paths(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetAssemblyParticipantPathsArgs =
        decode_json(METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS, json)?;
    let updated = doc.mutate_wire_state(|st| {
        let feat = st.features.iter_mut().find(|f| f.id == args.id)?;
        feat.participant_paths = args.paths;
        Some(feat.clone())
    });
    let feature = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
            format!("existing assembly feature id, got {}", args.id),
        )
    })?;
    encode_json(&AssemblyFeatureResult { feature })
}

fn handle_set_suppressed(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetAssemblyFeaturesSuppressedArgs =
        decode_json(METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, json)?;
    let ids = args.i_ds.unwrap_or_default();
    doc.mutate_wire_state(|st| {
        for feat in &mut st.features {
            if ids.contains(&feat.id) {
                feat.suppressed = args.suppressed;
            }
        }
    });
    encode_json(&build_features_result(doc))
}

fn handle_set_eof(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetEndOfFeaturesArgs = decode_json(METHOD_ASSEMBLY_SET_END_OF_FEATURES, json)?;
    let len = doc.wire_state().features.len();
    let pos = usize::try_from(args.position).ok().filter(|&p| p <= len);
    let Some(pos) = pos else {
        return Err(wire_err(
            METHOD_ASSEMBLY_SET_END_OF_FEATURES,
            format!("position in 0..={len}, got {}", args.position),
        ));
    };
    doc.mutate_wire_state(|st| {
        st.end_of_features = (pos < st.features.len()).then_some(pos);
    });
    encode_json(&build_features_result(doc))
}

pub(super) type ValidatedRefs = (Vec<u64>, Vec<(u64, String)>);

pub(super) fn validate_edge_refs(
    doc: &AssemblyDocument,
    method: &str,
    edges: Option<&[AssemblyEdgeRef]>,
) -> Result<ValidatedRefs, DomainError> {
    let list = edges.unwrap_or_default();
    if list.is_empty() {
        return Err(wire_err(method, "non-empty edges list, got 0 edges"));
    }
    let mut occs = Vec::new();
    let mut pairs = Vec::with_capacity(list.len());
    for edge in list {
        push_validated_edge(doc, method, edge, &mut occs, &mut pairs)?;
    }
    Ok((occs, pairs))
}

fn push_validated_edge(
    doc: &AssemblyDocument,
    method: &str,
    edge: &AssemblyEdgeRef,
    occs: &mut Vec<u64>,
    pairs: &mut Vec<(u64, String)>,
) -> Result<(), DomainError> {
    let _ = doc.find_occurrence(edge.occurrence)?;
    if edge.edge.trim().is_empty() {
        return Err(wire_err(
            method,
            format!("non-empty edge identifier, got {:?}", edge.edge),
        ));
    }
    if !occs.contains(&edge.occurrence) {
        occs.push(edge.occurrence);
    }
    pairs.push((edge.occurrence, edge.edge.clone()));
    Ok(())
}

pub(super) fn validate_face_refs(
    doc: &AssemblyDocument,
    faces: &[AssemblyFaceRef],
) -> Result<ValidatedRefs, DomainError> {
    let mut occs = Vec::new();
    let mut pairs = Vec::with_capacity(faces.len());
    for face in faces {
        push_validated_face(doc, face, &mut occs, &mut pairs)?;
    }
    Ok((occs, pairs))
}

fn push_validated_face(
    doc: &AssemblyDocument,
    face: &AssemblyFaceRef,
    occs: &mut Vec<u64>,
    pairs: &mut Vec<(u64, String)>,
) -> Result<(), DomainError> {
    let _ = doc.find_occurrence(face.occurrence)?;
    if face.face.trim().is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            format!("non-empty face identifier, got {:?}", face.face),
        ));
    }
    if !occs.contains(&face.occurrence) {
        occs.push(face.occurrence);
    }
    pairs.push((face.occurrence, face.face.clone()));
    Ok(())
}
