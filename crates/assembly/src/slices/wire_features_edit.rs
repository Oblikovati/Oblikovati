// SPDX-License-Identifier: GPL-2.0-only
//! Edit, participant, suppression, rollback, and topology-ref validation handlers
//! for assembly-level features (`assemblyFeatures.*`) (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::{AssemblyWireState, StoredAssemblyFeatureOp},
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_features::{build_features_result, require_positive},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};
use oblikovati_parameters::Expression;

const MAX_REVOLVE_DEG: f64 = 360.0;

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
    let edits = args.scalars.unwrap_or_default();
    let units = doc.parameters().units().clone();
    let outcome = doc.mutate_wire_state(|st| edit_stored_feature(st, args.id, (&edits, &units)));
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
    edits: (&[ScalarEdit], &UnitsOfMeasure),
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

/// The value of an edit in the unit of the scalar. A number without a unit is in that unit.
fn scalar_value(
    scalar: &FeatureScalar,
    text: &str,
    units: &UnitsOfMeasure,
) -> Result<f64, DomainError> {
    // A plain number needs no conversion, thus the reply shows the same digits.
    if let Some(value) = text.trim().parse().ok().filter(|n: &f64| n.is_finite()) {
        return Ok(value);
    }
    eval_scalar_expression(scalar, text, units)
}

fn eval_scalar_expression(
    scalar: &FeatureScalar,
    text: &str,
    units: &UnitsOfMeasure,
) -> Result<f64, DomainError> {
    let (dim, ex) = scalar_dimension(&scalar.unit);
    let q = Expression::parse_with_bare_unit(text.trim(), units, &scalar.unit)
        .and_then(|e| e.evaluate())
        .map_err(|c| scalar_edit_err(&scalar.label, ex, text, c))?;
    if q.dimension != dim || !q.value.is_finite() {
        let msg = format!("it is {q:?}");
        return Err(scalar_edit_err(&scalar.label, ex, text, msg));
    }
    Ok(if dim == Dimension::Angle {
        q.value.to_degrees()
    } else {
        q.value
    })
}

fn scalar_dimension(unit: &str) -> (Dimension, &'static str) {
    if unit == "deg" {
        (Dimension::Angle, "\"30 deg\"")
    } else {
        (Dimension::Length, "\"5 mm\"")
    }
}

fn scalar_edit_err(
    label: &str,
    example: &str,
    text: &str,
    cause: impl std::fmt::Display,
) -> DomainError {
    wire_err(
        METHOD_ASSEMBLY_FEATURES_EDIT,
        format!("{label} as an expression such as {example}, got {text:?}: {cause}"),
    )
}

fn validate_and_apply_scalars(
    feat: &mut AssemblyFeatureInfo,
    (edits, units): (&[ScalarEdit], &UnitsOfMeasure),
) -> Result<(), DomainError> {
    let msg = format!("editable scalars on feature {}, got 0 scalars", feat.id);
    let Some(scalars) = feat.scalars.as_mut() else {
        return Err(wire_err(METHOD_ASSEMBLY_FEATURES_EDIT, msg));
    };
    let mut changes = Vec::with_capacity(edits.len());
    for edit in edits {
        let pos = find_scalar_pos(scalars, edit.index)?;
        let value = scalar_value(&scalars[pos], &edit.value, units)?;
        validate_scalar_range(&scalars[pos].label, value)?;
        changes.push((pos, value, edit.value.clone()));
    }
    for (pos, value, expr) in changes {
        (scalars[pos].value, scalars[pos].expression) = (value, expr);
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
        "Angle" if val <= 0.0 || val > MAX_REVOLVE_DEG => Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_EDIT,
            format!("Angle in degrees in (0, {MAX_REVOLVE_DEG}], got {val}"),
        )),
        _ => Ok(()),
    }
}

fn sync_op_from_scalars(op: &mut StoredAssemblyFeatureOp, scalars: &[FeatureScalar]) {
    use StoredAssemblyFeatureOp as Op;
    let v = |i: usize, def: f64| scalars.get(i).map_or(def, |s| s.value);
    match op {
        Op::Extrude { distance, .. } => *distance = v(0, *distance),
        Op::Revolve { angle, .. } => *angle = v(0, angle.to_degrees()).to_radians(),
        Op::Sweep { twist, .. } => *twist = v(0, *twist),
        Op::Fillet { radius, .. } => *radius = v(0, *radius),
        Op::Chamfer { distance, .. } => *distance = v(0, *distance),
        _ => sync_multi_scalar_op(op, scalars),
    }
}

fn sync_multi_scalar_op(op: &mut StoredAssemblyFeatureOp, scalars: &[FeatureScalar]) {
    use StoredAssemblyFeatureOp as Op;
    let v = |i: usize, def: f64| scalars.get(i).map_or(def, |s| s.value);
    match op {
        Op::Hole {
            diameter: d,
            depth: h,
            ..
        } => (*d, *h) = (v(0, *d), v(1, *h)),
        Op::MoveFace { translation: t, .. } => *t = std::array::from_fn(|i| v(i, t[i])),
        Op::BoxCut {
            tool_min: a,
            tool_max: b,
            ..
        } => *b = std::array::from_fn(|i| a[i] + v(i, 1.0)),
        _ => {}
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
        st.aux.end_of_features = (pos < st.features.len()).then_some(pos);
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
