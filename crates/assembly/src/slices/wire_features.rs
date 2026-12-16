// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly-level features (`assemblyFeatures.*`) and
//! end-of-features rollback (`assembly.getEndOfFeatures` / `setEndOfFeatures`) (#4302).

use crate::{
    document::AssemblyDocument,
    slices::wire::{decode_json, encode_json, wire_err},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch read-only assembly feature queries (`list`, `getEndOfFeatures`).
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_FEATURES_LIST => encode_json(&build_features_result(doc)),
        METHOD_ASSEMBLY_GET_END_OF_FEATURES => encode_json(&build_eof_result(doc)),
        _ => return None,
    })
}

/// Dispatch mutating assembly feature and end-of-features commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if let Some(res) = try_add_feature(doc, method, json) {
        return Some(res);
    }
    try_edit_feature(doc, method, json)
}

fn try_add_feature(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_FEATURES_ADD => handle_add_box(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE => handle_add_extrude(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE => handle_add_revolve(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP => handle_add_sweep(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE => handle_add_hole(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET => handle_add_fillet(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER => handle_add_chamfer(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE => handle_add_move_face(doc, json),
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT => handle_add_proxy_cut(doc, json),
        _ => return None,
    })
}

fn try_edit_feature(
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

fn handle_add_box(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD, json)?;
    for i in 0..3 {
        if args.tool_max[i] <= args.tool_min[i] {
            return Err(wire_err(
                METHOD_ASSEMBLY_FEATURES_ADD,
                format!("toolMax[{i}] > toolMin[{i}]"),
            ));
        }
    }
    push_feature(doc, "boxCut", "BoxCut", Vec::new())
}

fn handle_add_extrude(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyExtrudeArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, json)?;
    require_positive(
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        "distance",
        args.distance,
    )?;
    let scalars = vec![make_scalar(0, "Distance", "mm", args.distance)];
    push_feature(doc, "extrude", "Extrusion", scalars)
}

fn handle_add_revolve(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyRevolveArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, json)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, "angle", args.angle)?;
    let scalars = vec![make_scalar(0, "Angle", "deg", args.angle)];
    push_feature(doc, "revolve", "Revolution", scalars)
}

fn handle_add_sweep(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblySweepArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_SWEEP, json)?;
    if args.path.as_deref().is_none_or(|p| p.len() < 2) {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
            "sweep path with at least 2 points",
        ));
    }
    push_feature(doc, "sweep", "Sweep", Vec::new())
}

fn handle_add_hole(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyHoleArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, json)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "diameter", args.diameter)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "depth", args.depth)?;
    let scalars = vec![
        make_scalar(0, "Diameter", "mm", args.diameter),
        make_scalar(1, "Depth", "mm", args.depth),
    ];
    push_feature(doc, "hole", "Hole", scalars)
}

fn handle_add_fillet(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyFilletArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_FILLET, json)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_FILLET, "radius", args.radius)?;
    let scalars = vec![make_scalar(0, "Radius", "mm", args.radius)];
    push_feature(doc, "fillet", "Fillet", scalars)
}

fn handle_add_chamfer(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyChamferArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, json)?;
    require_positive(
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        "distance",
        args.distance,
    )?;
    let scalars = vec![make_scalar(0, "Distance", "mm", args.distance)];
    push_feature(doc, "chamfer", "Chamfer", scalars)
}

fn handle_add_move_face(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyMoveFaceArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE, json)?;
    if args.faces.as_deref().is_none_or(<[_]>::is_empty) {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            "non-empty faces list",
        ));
    }
    push_feature(doc, "moveFace", "MoveFace", Vec::new())
}

fn handle_add_proxy_cut(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddProxyCutFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, json)?;
    if args.source == 0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
            "non-zero source occurrence id",
        ));
    }
    push_feature(doc, "proxyCut", "ProxyCut", Vec::new())
}

fn handle_edit(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: EditAssemblyFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_EDIT, json)?;
    let edits = parse_scalar_edits(args.scalars.as_deref().unwrap_or_default())?;
    let updated = doc.mutate_wire_state(|st| {
        let feat = st.features.iter_mut().find(|f| f.id == args.id)?;
        apply_scalar_edits(feat, &edits);
        Some(feat.clone())
    });
    let feature = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_FEATURES_EDIT,
            format!("existing assembly feature id, got {}", args.id),
        )
    })?;
    encode_json(&AssemblyFeatureResult { feature })
}

fn parse_scalar_edits(edits: &[ScalarEdit]) -> Result<Vec<(i64, f64, String)>, DomainError> {
    edits
        .iter()
        .map(|e| {
            let v: f64 = e.value.trim().parse().map_err(|_| {
                wire_err(
                    METHOD_ASSEMBLY_FEATURES_EDIT,
                    format!("finite numeric scalar value, got {:?}", e.value),
                )
            })?;
            Ok((e.index, v, e.value.clone()))
        })
        .collect()
}

fn apply_scalar_edits(feat: &mut AssemblyFeatureInfo, edits: &[(i64, f64, String)]) {
    let Some(scalars) = feat.scalars.as_mut() else {
        return;
    };
    for &(idx, val, ref expr) in edits {
        if let Some(s) = scalars.iter_mut().find(|s| s.index == idx) {
            s.value = val;
            s.expression = expr.clone();
        }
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

fn push_feature(
    doc: &mut AssemblyDocument,
    kind: &str,
    prefix: &str,
    scalars: Vec<FeatureScalar>,
) -> Result<String, DomainError> {
    let participants: Vec<u64> = doc.occurrences().iter().map(|o| o.session_id).collect();
    let feature = doc.mutate_wire_state(|st| {
        let id = st.next_feature_id;
        st.next_feature_id = id.saturating_add(1);
        let ordinal = st.features.iter().filter(|f| f.kind == kind).count() + 1;
        let info = AssemblyFeatureInfo {
            id,
            kind: kind.into(),
            name: format!("{prefix}{ordinal}"),
            suppressed: false,
            health: "healthy".into(),
            participants: (!participants.is_empty()).then_some(participants),
            participant_paths: None,
            scalars: (!scalars.is_empty()).then_some(scalars),
        };
        st.features.push(info.clone());
        info
    });
    encode_json(&AssemblyFeatureResult { feature })
}

fn build_features_result(doc: &AssemblyDocument) -> AssemblyFeaturesResult {
    let eof = build_eof_result(doc);
    AssemblyFeaturesResult {
        features: Some(doc.wire_state().features.clone()),
        end_of_features: eof.position,
        rolled_back: eof.rolled_back,
    }
}

fn build_eof_result(doc: &AssemblyDocument) -> EndOfFeaturesResult {
    let st = doc.wire_state();
    let len = st.features.len();
    let pos = st.end_of_features.unwrap_or(len).min(len);
    EndOfFeaturesResult {
        position: pos as i64,
        rolled_back: pos < len,
    }
}

fn make_scalar(index: i64, label: &str, unit: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        index,
        label: label.into(),
        unit: unit.into(),
        value,
        integer: false,
        expression: format!("{value} {unit}"),
        parameter_id: 0,
    }
}

fn require_positive(method: &str, name: &str, value: f64) -> Result<(), DomainError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(wire_err(
            method,
            format!("positive finite {name}, got {value}"),
        ));
    }
    Ok(())
}
