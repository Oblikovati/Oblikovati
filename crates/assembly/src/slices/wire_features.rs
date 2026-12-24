// SPDX-License-Identifier: GPL-2.0-only
//! Creation and query wire handlers for assembly-level features (`assemblyFeatures.*`) (#4302).

use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_features_edit::{try_edit_feature, validate_edge_refs, validate_face_refs},
        wire_occurrences::normalize_vec3,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use std::f64::consts::TAU;

pub(super) struct NewFeatureSpec<'a> {
    pub(super) kind: &'a str,
    pub(super) prefix: &'a str,
    pub(super) participants: Vec<u64>,
    pub(super) scalars: Vec<FeatureScalar>,
    pub(super) op: StoredAssemblyFeatureOp,
}

impl<'a> NewFeatureSpec<'a> {
    fn new(
        (kind, prefix): (&'a str, &'a str),
        participants: Vec<u64>,
        scalars: Vec<FeatureScalar>,
        op: StoredAssemblyFeatureOp,
    ) -> Self {
        Self {
            kind,
            prefix,
            participants,
            scalars,
            op,
        }
    }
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
    let scalars = box_scalars(&args.tool_min, &args.tool_max);
    let op = StoredAssemblyFeatureOp::BoxCut {
        operation,
        tool_min: args.tool_min,
        tool_max: args.tool_max,
    };
    push_active_feature(doc, ("boxCut", "BoxCut"), scalars, op)
}

fn validate_box_extents(min: &[f64; 3], max: &[f64; 3]) -> Result<(), DomainError> {
    (0..3).try_for_each(|i| validate_box_axis(i, min[i], max[i]))
}

fn validate_box_axis(i: usize, min: f64, max: f64) -> Result<(), DomainError> {
    if min.is_finite() && max.is_finite() && max > min {
        return Ok(());
    }
    Err(wire_err(
        METHOD_ASSEMBLY_FEATURES_ADD,
        format!("finite toolMax[{i}] > toolMin[{i}], got {max} <= {min}"),
    ))
}

fn box_scalars(min: &[f64; 3], max: &[f64; 3]) -> Vec<FeatureScalar> {
    vec![
        make_scalar(0, "Width", "cm", max[0] - min[0]),
        make_scalar(1, "Depth", "cm", max[1] - min[1]),
        make_scalar(2, "Height", "cm", max[2] - min[2]),
    ]
}

fn handle_add_extrude(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE;
    let args: AddAssemblyExtrudeArgs = decode_json(METHOD, json)?;
    let operation = validate_sketch_op(
        METHOD,
        &args.operation,
        args.sketch_index,
        args.profile_index,
    )?;
    require_positive(METHOD, "distance", args.distance)?;
    let scalars = vec![make_scalar(0, "Distance", "cm", args.distance)];
    let op = StoredAssemblyFeatureOp::Extrude {
        operation,
        sketch: sketch_of(doc, METHOD, args.sketch_index)?,
        profile_index: args.profile_index,
        distance: args.distance,
    };
    push_active_feature(doc, ("extrude", "Extrusion"), scalars, op)
}

fn handle_add_revolve(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE;
    let args: AddAssemblyRevolveArgs = decode_json(METHOD, json)?;
    let operation = validate_sketch_op(
        METHOD,
        &args.operation,
        args.sketch_index,
        args.profile_index,
    )?;
    let axis = normalize_vec3(args.axis, METHOD)?;
    validate_revolve_angle(METHOD, args.angle)?;
    let scalars = vec![make_scalar(0, "Angle", "deg", args.angle.to_degrees())];
    let op = StoredAssemblyFeatureOp::Revolve {
        operation,
        sketch: sketch_of(doc, METHOD, args.sketch_index)?,
        profile_index: args.profile_index,
        origin: args.origin,
        axis,
        angle: args.angle,
    };
    push_active_feature(doc, ("revolve", "Revolution"), scalars, op)
}

fn handle_add_sweep(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_SWEEP;
    let args: AddAssemblySweepArgs = decode_json(METHOD, json)?;
    let operation = validate_sketch_op(
        METHOD,
        &args.operation,
        args.sketch_index,
        args.profile_index,
    )?;
    let path = validate_sweep_path(args.path.as_deref())?;
    let scalars = vec![make_scalar(0, "Twist", "deg", 0.0)];
    let op = StoredAssemblyFeatureOp::Sweep {
        operation,
        sketch: sketch_of(doc, METHOD, args.sketch_index)?,
        profile_index: args.profile_index,
        path,
        twist: 0.0,
    };
    push_active_feature(doc, ("sweep", "Sweep"), scalars, op)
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
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_HOLE;
    let args: AddAssemblyHoleArgs = decode_json(METHOD, json)?;
    let axis = normalize_vec3(args.axis, METHOD)?;
    require_positive(METHOD, "diameter", args.diameter)?;
    require_positive(METHOD, "depth", args.depth)?;
    let scalars = vec![
        make_scalar(0, "Diameter", "cm", args.diameter),
        make_scalar(1, "Depth", "cm", args.depth),
    ];
    let op = StoredAssemblyFeatureOp::Hole {
        origin: args.center,
        axis,
        diameter: args.diameter,
        depth: args.depth,
    };
    push_active_feature(doc, ("hole", "Hole"), scalars, op)
}

fn handle_add_fillet(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_FILLET;
    let args: AddAssemblyFilletArgs = decode_json(METHOD, json)?;
    require_positive(METHOD, "radius", args.radius)?;
    require_miter_corner(METHOD, &args.corner_type)?;
    let (participants, edges) = validate_edge_refs(doc, METHOD, args.edges.as_deref())?;
    let scalars = vec![make_scalar(0, "Radius", "cm", args.radius)];
    let op = StoredAssemblyFeatureOp::Fillet {
        radius: args.radius,
        edges,
    };
    let spec = NewFeatureSpec::new(("fillet", "Fillet"), participants, scalars, op);
    push_feature(doc, spec)
}

/// The fillet of the kernel makes the miter corner only, as the fillet of a part (#4428).
fn require_miter_corner(method: &str, corner: &str) -> Result<(), DomainError> {
    match corner {
        "" | "miter" => Ok(()),
        other => Err(wire_err(
            method,
            format!("cornerType \"miter\", the one that the fillet makes, got {other:?}"),
        )),
    }
}

fn handle_add_chamfer(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER;
    let args: AddAssemblyChamferArgs = decode_json(METHOD, json)?;
    require_positive(METHOD, "distance", args.distance)?;
    let (participants, edges) = validate_edge_refs(doc, METHOD, args.edges.as_deref())?;
    let scalars = vec![make_scalar(0, "Distance", "cm", args.distance)];
    let op = StoredAssemblyFeatureOp::Chamfer {
        distance: args.distance,
        edges,
    };
    let spec = NewFeatureSpec::new(("chamfer", "Chamfer"), participants, scalars, op);
    push_feature(doc, spec)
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
    let scalars = move_face_scalars(&args.translation);
    let op = StoredAssemblyFeatureOp::MoveFace {
        faces,
        translation: args.translation,
    };
    let spec = NewFeatureSpec::new(("moveFace", "MoveFace"), participants, scalars, op);
    push_feature(doc, spec)
}

fn move_face_scalars(t: &[f64; 3]) -> Vec<FeatureScalar> {
    vec![
        make_scalar(0, "DX", "cm", t[0]),
        make_scalar(1, "DY", "cm", t[1]),
        make_scalar(2, "DZ", "cm", t[2]),
    ]
}

fn handle_add_proxy_cut(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT;
    let args: AddProxyCutFeatureArgs = decode_json(METHOD, json)?;
    let operation = validate_boolean_op(METHOD, &args.operation)?;
    if args.source == 0 {
        return Err(wire_err(
            METHOD,
            format!("non-zero source occurrence id, got {}", args.source),
        ));
    }
    doc.find_occurrence(args.source)?;
    let participants = active_participant_ids(doc, Some(args.source));
    let op = StoredAssemblyFeatureOp::ProxyCut {
        operation,
        source: args.source,
    };
    let spec = NewFeatureSpec::new(("proxyCut", "ProxyCut"), participants, Vec::new(), op);
    push_feature(doc, spec)
}

/// Records a feature whose participants are every unsuppressed occurrence.
fn push_active_feature(
    doc: &mut AssemblyDocument,
    kind_and_prefix: (&str, &str),
    scalars: Vec<FeatureScalar>,
    op: StoredAssemblyFeatureOp,
) -> Result<String, DomainError> {
    let participants = active_participant_ids(doc, None);
    let spec = NewFeatureSpec::new(kind_and_prefix, participants, scalars, op);
    push_feature(doc, spec)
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
        // Empty is healthy. The host adds the reason when the evaluation of the feature fails.
        health: String::new(),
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

/// The angle in the request is in radians.
fn validate_revolve_angle(method: &str, angle: f64) -> Result<(), DomainError> {
    if angle > 0.0 && angle <= TAU {
        return Ok(());
    }
    Err(wire_err(
        method,
        format!("angle in radians in (0, 2π], got {angle}"),
    ))
}

/// The identity of the sketch at a position of the API. The feature stores the identity, thus it
/// keeps its sketch when an earlier sketch is deleted (#4437).
fn sketch_of(
    doc: &AssemblyDocument,
    method: &str,
    index: i64,
) -> Result<DocumentSketchId, DomainError> {
    let sketch = doc.sketches().at_wire_index(index);
    sketch
        .map(|sketch| sketch.id())
        .map_err(|cause| wire_err(method, cause.to_string()))
}

/// Validates the boolean operation and sketch profile shared by sketch-based features.
fn validate_sketch_op(
    method: &str,
    operation: &str,
    sketch_index: i64,
    profile_index: i64,
) -> Result<String, DomainError> {
    let operation = validate_boolean_op(method, operation)?;
    validate_sketch_profile(method, sketch_index, profile_index)?;
    Ok(operation)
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
