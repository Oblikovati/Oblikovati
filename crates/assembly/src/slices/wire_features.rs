// SPDX-License-Identifier: GPL-2.0-only
//! Creation and query wire handlers for assembly-level features (`assemblyFeatures.*`) (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_features_edit::{
            MAX_REVOLVE_DEG, try_edit_feature, validate_edge_refs, validate_face_refs,
        },
        wire_occurrences::normalize_vec3,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

pub(super) struct NewFeatureSpec<'a> {
    pub(super) kind: &'a str,
    pub(super) prefix: &'a str,
    pub(super) participants: Vec<u64>,
    pub(super) scalars: Vec<FeatureScalar>,
    pub(super) op: StoredAssemblyFeatureOp,
}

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

fn handle_add_box(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD, json)?;
    let operation = validate_boolean_op(METHOD_ASSEMBLY_FEATURES_ADD, &args.operation)?;
    validate_box_extents(&args.tool_min, &args.tool_max)?;
    let op = StoredAssemblyFeatureOp::BoxCut {
        operation,
        tool_min: args.tool_min,
        tool_max: args.tool_max,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "boxCut",
            prefix: "BoxCut",
            participants: active_participant_ids(doc, None),
            scalars: box_scalars(&args.tool_min, &args.tool_max),
            op,
        },
    )
}

fn validate_box_extents(min: &[f64; 3], max: &[f64; 3]) -> Result<(), DomainError> {
    for i in 0..3 {
        if !min[i].is_finite() || !max[i].is_finite() || max[i] <= min[i] {
            return Err(wire_err(
                METHOD_ASSEMBLY_FEATURES_ADD,
                format!(
                    "finite toolMax[{i}] > toolMin[{i}], got {} <= {}",
                    max[i], min[i]
                ),
            ));
        }
    }
    Ok(())
}

fn box_scalars(min: &[f64; 3], max: &[f64; 3]) -> Vec<FeatureScalar> {
    vec![
        make_scalar(0, "Width", "mm", max[0] - min[0]),
        make_scalar(1, "Depth", "mm", max[1] - min[1]),
        make_scalar(2, "Height", "mm", max[2] - min[2]),
    ]
}

fn handle_add_extrude(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyExtrudeArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, json)?;
    let operation = validate_boolean_op(METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, &args.operation)?;
    validate_sketch_profile(
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        args.sketch_index,
        args.profile_index,
    )?;
    require_positive(
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        "distance",
        args.distance,
    )?;
    let op = StoredAssemblyFeatureOp::Extrude {
        operation,
        sketch_index: args.sketch_index,
        profile_index: args.profile_index,
        distance: args.distance,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "extrude",
            prefix: "Extrusion",
            participants: active_participant_ids(doc, None),
            scalars: vec![make_scalar(0, "Distance", "mm", args.distance)],
            op,
        },
    )
}

fn handle_add_revolve(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyRevolveArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, json)?;
    let operation = validate_boolean_op(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, &args.operation)?;
    validate_sketch_profile(
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        args.sketch_index,
        args.profile_index,
    )?;
    let axis = normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE)?;
    validate_revolve_angle(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, args.angle)?;
    let op = StoredAssemblyFeatureOp::Revolve {
        operation,
        sketch_index: args.sketch_index,
        profile_index: args.profile_index,
        axis,
        angle: args.angle,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "revolve",
            prefix: "Revolution",
            participants: active_participant_ids(doc, None),
            scalars: vec![make_scalar(0, "Angle", "deg", args.angle)],
            op,
        },
    )
}

fn handle_add_sweep(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblySweepArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_SWEEP, json)?;
    let operation = validate_boolean_op(METHOD_ASSEMBLY_FEATURES_ADD_SWEEP, &args.operation)?;
    validate_sketch_profile(
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        args.sketch_index,
        args.profile_index,
    )?;
    let path = validate_sweep_path(args.path.as_deref())?;
    let op = StoredAssemblyFeatureOp::Sweep {
        operation,
        sketch_index: args.sketch_index,
        profile_index: args.profile_index,
        path,
        twist: 0.0,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "sweep",
            prefix: "Sweep",
            participants: active_participant_ids(doc, None),
            scalars: vec![make_scalar(0, "Twist", "deg", 0.0)],
            op,
        },
    )
}

fn validate_sweep_path(raw: Option<&[[f64; 3]]>) -> Result<Vec<[f64; 3]>, DomainError> {
    let pts = raw.unwrap_or_default();
    if pts.len() < 2 {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
            format!("sweep path with at least 2 points, got {}", pts.len()),
        ));
    }
    Ok(pts.to_vec())
}

fn handle_add_hole(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyHoleArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, json)?;
    let axis = normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_HOLE)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "diameter", args.diameter)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "depth", args.depth)?;
    let scalars = vec![
        make_scalar(0, "Diameter", "mm", args.diameter),
        make_scalar(1, "Depth", "mm", args.depth),
    ];
    let op = StoredAssemblyFeatureOp::Hole {
        origin: args.center,
        axis,
        diameter: args.diameter,
        depth: args.depth,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "hole",
            prefix: "Hole",
            participants: active_participant_ids(doc, None),
            scalars,
            op,
        },
    )
}

fn handle_add_fillet(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyFilletArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_FILLET, json)?;
    require_positive(METHOD_ASSEMBLY_FEATURES_ADD_FILLET, "radius", args.radius)?;
    let (participants, edges) = validate_edge_refs(
        doc,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        args.edges.as_deref(),
    )?;
    let op = StoredAssemblyFeatureOp::Fillet {
        radius: args.radius,
        edges,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "fillet",
            prefix: "Fillet",
            participants,
            scalars: vec![make_scalar(0, "Radius", "mm", args.radius)],
            op,
        },
    )
}

fn handle_add_chamfer(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyChamferArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, json)?;
    require_positive(
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        "distance",
        args.distance,
    )?;
    let (participants, edges) = validate_edge_refs(
        doc,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        args.edges.as_deref(),
    )?;
    let op = StoredAssemblyFeatureOp::Chamfer {
        distance: args.distance,
        edges,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "chamfer",
            prefix: "Chamfer",
            participants,
            scalars: vec![make_scalar(0, "Distance", "mm", args.distance)],
            op,
        },
    )
}

fn handle_add_move_face(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAssemblyMoveFaceArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE, json)?;
    let raw_faces = args.faces.as_deref().unwrap_or_default();
    if raw_faces.is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            "non-empty faces list, got 0 faces",
        ));
    }
    let (participants, faces) = validate_face_refs(doc, raw_faces)?;
    let op = StoredAssemblyFeatureOp::MoveFace {
        faces,
        translation: args.translation,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "moveFace",
            prefix: "MoveFace",
            participants,
            scalars: move_face_scalars(&args.translation),
            op,
        },
    )
}

fn move_face_scalars(t: &[f64; 3]) -> Vec<FeatureScalar> {
    vec![
        make_scalar(0, "DX", "mm", t[0]),
        make_scalar(1, "DY", "mm", t[1]),
        make_scalar(2, "DZ", "mm", t[2]),
    ]
}

fn handle_add_proxy_cut(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddProxyCutFeatureArgs = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, json)?;
    let operation = validate_boolean_op(METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, &args.operation)?;
    if args.source == 0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
            format!("non-zero source occurrence id, got {}", args.source),
        ));
    }
    let _ = doc.find_occurrence(args.source)?;
    let op = StoredAssemblyFeatureOp::ProxyCut {
        operation,
        source: args.source,
    };
    push_feature(
        doc,
        NewFeatureSpec {
            kind: "proxyCut",
            prefix: "ProxyCut",
            participants: active_participant_ids(doc, Some(args.source)),
            scalars: Vec::new(),
            op,
        },
    )
}

fn push_feature(
    doc: &mut AssemblyDocument,
    spec: NewFeatureSpec<'_>,
) -> Result<String, DomainError> {
    let feature = doc.mutate_wire_state(|st| {
        let id = st.next_feature_id;
        st.next_feature_id = id.saturating_add(1);
        let ordinal = st.features.iter().filter(|f| f.kind == spec.kind).count() + 1;
        let info = build_feature_info(
            id,
            spec.kind,
            format!("{}{ordinal}", spec.prefix),
            spec.participants,
            spec.scalars,
        );
        st.features.push(info.clone());
        st.feature_ops.insert(id, spec.op);
        info
    });
    encode_json(&AssemblyFeatureResult { feature })
}

fn build_feature_info(
    id: u64,
    kind: &str,
    name: String,
    participants: Vec<u64>,
    scalars: Vec<FeatureScalar>,
) -> AssemblyFeatureInfo {
    AssemblyFeatureInfo {
        id,
        kind: kind.into(),
        name,
        suppressed: false,
        health: "healthy".into(),
        participants: (!participants.is_empty()).then_some(participants),
        participant_paths: None,
        scalars: (!scalars.is_empty()).then_some(scalars),
    }
}

pub(super) fn active_participant_ids(doc: &AssemblyDocument, exclude: Option<u64>) -> Vec<u64> {
    doc.occurrences()
        .iter()
        .filter(|o| !o.suppressed && Some(o.session_id) != exclude)
        .map(|o| o.session_id)
        .collect()
}

fn validate_boolean_op(method: &str, raw: &str) -> Result<String, DomainError> {
    let norm = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        "" | "cut" | "difference" => Ok("difference".into()),
        "join" | "union" => Ok("union".into()),
        "intersect" => Ok("intersect".into()),
        _ => Err(wire_err(
            method,
            format!("boolean operation in cut|difference|join|union|intersect, got {raw:?}"),
        )),
    }
}

pub(super) fn validate_revolve_angle(method: &str, angle: f64) -> Result<(), DomainError> {
    if !angle.is_finite() || angle <= 0.0 || angle > MAX_REVOLVE_DEG {
        return Err(wire_err(
            method,
            format!("angle in (0, {MAX_REVOLVE_DEG}], got {angle}"),
        ));
    }
    Ok(())
}

fn validate_sketch_profile(
    method: &str,
    sketch_index: i64,
    profile_index: i64,
) -> Result<(), DomainError> {
    if sketch_index < 0 || profile_index < 0 {
        return Err(wire_err(
            method,
            format!(
                "non-negative sketchIndex and profileIndex, got ({sketch_index}, {profile_index})"
            ),
        ));
    }
    Ok(())
}

pub(super) fn build_features_result(doc: &AssemblyDocument) -> AssemblyFeaturesResult {
    let eof = build_eof_result(doc);
    AssemblyFeaturesResult {
        features: Some(doc.wire_state().features.clone()),
        end_of_features: eof.position,
        rolled_back: eof.rolled_back,
    }
}

pub(super) fn build_eof_result(doc: &AssemblyDocument) -> EndOfFeaturesResult {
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

pub(super) fn require_positive(method: &str, name: &str, value: f64) -> Result<(), DomainError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(wire_err(
            method,
            format!("positive finite {name}, got {value}"),
        ));
    }
    Ok(())
}
