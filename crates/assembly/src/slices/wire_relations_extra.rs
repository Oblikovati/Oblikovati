// SPDX-License-Identifier: GPL-2.0-only
//! Extended wire handlers for motion/transitional/custom/snap constraints,
//! joint origin updates, and drive previews (#4302).

use crate::{
    document::AssemblyDocument,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_occurrences::mul_mat4,
        wire_relations::{add_constraint, validate_geom_ref},
    },
};
use oblikovati_api::{types::Matrix, wire::*};
use oblikovati_foundation::DomainError;

const MAX_DRIVE_STEPS: usize = 2048;
const DRIVE_COLLISION_CLEARANCE_SQ: f64 = 1.0e-6;

/// Dispatch read-only drive preview queries.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    (method == METHOD_ASSEMBLY_DRIVE_PREVIEW).then(|| handle_drive_preview(doc, json))
}

/// Dispatch mutating extended constraint and joint-origin commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE => handle_rotate_rotate(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE => {
            handle_rotate_translate(doc, method, json)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE => {
            handle_translate_translate(doc, method, json)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL => handle_transitional(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM => handle_custom(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP => handle_snap(doc, method, json),
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN => handle_joint_origin(doc, json),
        METHOD_ASSEMBLY_DRIVE_PREVIEW => handle_drive_preview(doc, json),
        _ => return None,
    })
}

fn handle_rotate_rotate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddRotateRotateArgs = decode_json(method, json)?;
    if !a.ratio.is_finite() || a.ratio == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite ratio, got {}", a.ratio),
        ));
    }
    add_constraint(doc, "rotateRotate", "RotateRotate", a.a, a.b, a.ratio, "")
}

fn handle_rotate_translate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddRotateTranslateArgs = decode_json(method, json)?;
    if !a.distance.is_finite() || a.distance == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite distance, got {}", a.distance),
        ));
    }
    add_constraint(
        doc,
        "rotateTranslate",
        "RotateTranslate",
        a.a,
        a.b,
        a.distance,
        "",
    )
}

fn handle_translate_translate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddTranslateTranslateArgs = decode_json(method, json)?;
    if !a.ratio.is_finite() || a.ratio == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite ratio, got {}", a.ratio),
        ));
    }
    add_constraint(
        doc,
        "translateTranslate",
        "TranslateTranslate",
        a.a,
        a.b,
        a.ratio,
        "",
    )
}

fn handle_transitional(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddTransitionalArgs = decode_json(method, json)?;
    add_constraint(doc, "transitional", "Transitional", a.a, a.b, 0.0, "")
}

fn handle_custom(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddCustomArgs = decode_json(method, json)?;
    let kind = a.kind.trim();
    if kind.is_empty() {
        return Err(wire_err(
            method,
            format!("non-empty custom constraint kind, got {:?}", a.kind),
        ));
    }
    let val = a
        .params
        .as_deref()
        .and_then(|p| p.first())
        .copied()
        .unwrap_or(0.0);
    add_constraint(doc, kind, "Custom", a.a, a.b, val, "")
}

fn handle_snap(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: SnapConstraintArgs = decode_json(method, json)?;
    let (kind, prefix) = match a.prefer.trim().to_ascii_lowercase().as_str() {
        "flush" => ("flush", "Flush"),
        "insert" => ("insert", "Insert"),
        "tangent" => ("tangent", "Tangent"),
        "angle" => ("angle", "Angle"),
        _ => ("mate", "Mate"),
    };
    add_constraint(doc, kind, prefix, a.a, a.b, 0.0, "opposed")
}

fn handle_joint_origin(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetJointOriginArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_ORIGIN, json)?;
    let mode = validate_joint_origin(doc, &args)?;
    let updated = doc.mutate_wire_state(|st| {
        let j = st.joints.iter_mut().find(|j| j.id == args.id)?;
        apply_joint_origin(j, &args, mode);
        Some(j.clone())
    });
    let joint = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("existing joint id, got {}", args.id),
        )
    })?;
    encode_json(&AssemblyJointResult { joint })
}

fn validate_joint_origin(
    doc: &AssemblyDocument,
    args: &SetJointOriginArgs,
) -> Result<&'static str, DomainError> {
    validate_origin_slot_and_offsets(args)?;
    let mode = parse_origin_mode(&args.mode)?;
    if mode == "betweenTwoFaces" {
        validate_geom_ref(doc, &args.face_a)?;
        validate_geom_ref(doc, &args.face_b)?;
    }
    Ok(mode)
}

fn validate_origin_slot_and_offsets(args: &SetJointOriginArgs) -> Result<(), DomainError> {
    if args.which != 1 && args.which != 2 {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("which in {{1, 2}}, got {}", args.which),
        ));
    }
    if !args.x_offset.is_finite() || !args.y_offset.is_finite() {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!(
                "finite xOffset and yOffset, got ({}, {})",
                args.x_offset, args.y_offset
            ),
        ));
    }
    Ok(())
}

fn parse_origin_mode(raw: &str) -> Result<&'static str, DomainError> {
    match raw {
        "" | "infer" => Ok(""),
        "offset" => Ok("offset"),
        "betweenTwoFaces" => Ok("betweenTwoFaces"),
        other => Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("origin mode in {{\"infer\", \"offset\", \"betweenTwoFaces\"}}, got {other:?}"),
        )),
    }
}

fn apply_joint_origin(j: &mut JointInfo, args: &SetJointOriginArgs, mode: &str) {
    let (ox, oy) = if mode == "offset" {
        (args.x_offset, args.y_offset)
    } else {
        (0.0, 0.0)
    };
    if args.which == 1 {
        j.origin_one_mode = mode.into();
        j.origin_one_x_offset = ox;
        j.origin_one_y_offset = oy;
    } else {
        j.origin_two_mode = mode.into();
        j.origin_two_x_offset = ox;
        j.origin_two_y_offset = oy;
    }
}

fn handle_drive_preview(doc: &AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DriveJointArgs = decode_json(METHOD_ASSEMBLY_DRIVE_PREVIEW, json)?;
    let joint = find_joint(doc, args.joint)?;
    let variable = resolve_drive_variable(&joint.type_, &args.settings.variable, args.joint)?;
    let values = sample_drive_values(&args.settings)?;
    let base = snapshot_placements(doc)?;
    let driven_occ = pick_driven_occurrence(doc, joint);
    let result = evaluate_drive_frames(&values, &base, driven_occ, variable, &args.settings);
    encode_json(&result)
}

fn resolve_drive_variable(
    joint_kind: &str,
    requested: &str,
    joint_id: u64,
) -> Result<&'static str, DomainError> {
    let req = normalize_drive_request(requested);
    match_drive_variable(joint_kind, req).ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_DRIVE_PREVIEW,
            format!(
                "drivable joint for variable {requested:?}, got joint {joint_id} ({joint_kind})"
            ),
        )
    })
}

fn normalize_drive_request(requested: &str) -> &'static str {
    match requested {
        "angular" => "angular",
        "linear" => "linear",
        _ => "natural",
    }
}

fn match_drive_variable(joint_kind: &str, req: &str) -> Option<&'static str> {
    match joint_kind {
        "rotational" => (req == "natural" || req == "angular").then_some("angular"),
        "slider" => (req == "natural" || req == "linear").then_some("linear"),
        "cylindrical" => Some(if req == "linear" { "linear" } else { "angular" }),
        _ => None,
    }
}

fn pick_driven_occurrence(doc: &AssemblyDocument, joint: &JointInfo) -> u64 {
    let is_movable = |id: u64| {
        id != 0
            && doc
                .occurrences()
                .iter()
                .any(|o| o.session_id == id && !o.grounded && !o.suppressed)
    };
    if is_movable(joint.b.occurrence) {
        return joint.b.occurrence;
    }
    if is_movable(joint.a.occurrence) {
        return joint.a.occurrence;
    }
    joint.b.occurrence
}

fn evaluate_drive_frames(
    values: &[f64],
    base: &[DrivePlacement],
    driven_occ: u64,
    variable: &str,
    settings: &DriveSettingsDTO,
) -> DriveResult {
    let mut frames = Vec::with_capacity(values.len());
    for (idx, &value) in values.iter().enumerate() {
        let (frame, collided) = build_drive_frame(base, driven_occ, variable, idx, value);
        frames.push(frame);
        if collided && settings.collision_detection {
            return build_drive_result(frames, true, idx as i64);
        }
    }
    build_drive_result(frames, false, 0)
}

fn build_drive_frame(
    base: &[DrivePlacement],
    driven_occ: u64,
    variable: &str,
    idx: usize,
    value: f64,
) -> (DriveFrame, bool) {
    let placements = step_placements(base, driven_occ, variable, value);
    let collided = idx > 0 && has_driven_collision(&placements, driven_occ);
    let frame = DriveFrame {
        value,
        placements: Some(placements),
        collided,
    };
    (frame, collided)
}

fn build_drive_result(frames: Vec<DriveFrame>, stopped: bool, step: i64) -> DriveResult {
    DriveResult {
        frames: Some(frames),
        stopped_by_collision: stopped,
        stopped_at_step: step,
    }
}

fn step_placements(
    base: &[DrivePlacement],
    driven_occ: u64,
    variable: &str,
    value: f64,
) -> Vec<DrivePlacement> {
    let delta = drive_delta_mat4(variable, value);
    base.iter()
        .map(|p| step_one_placement(p, driven_occ, &delta))
        .collect()
}

fn step_one_placement(p: &DrivePlacement, driven_occ: u64, delta: &[f64; 16]) -> DrivePlacement {
    let cells = if p.occurrence == driven_occ {
        mul_mat4(delta, &p.transform.cells)
    } else {
        p.transform.cells
    };
    DrivePlacement {
        occurrence: p.occurrence,
        transform: Matrix { cells },
    }
}

fn drive_delta_mat4(variable: &str, value: f64) -> [f64; 16] {
    if variable == "linear" {
        return [
            1.0, 0.0, 0.0, value, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
    }
    let (s, c) = value.sin_cos();
    [
        c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn has_driven_collision(placements: &[DrivePlacement], driven_occ: u64) -> bool {
    let Some(driven) = placements.iter().find(|p| p.occurrence == driven_occ) else {
        return false;
    };
    let dc = [
        driven.transform.cells[3],
        driven.transform.cells[7],
        driven.transform.cells[11],
    ];
    placements
        .iter()
        .filter(|p| p.occurrence != driven_occ)
        .any(|other| {
            let dx = dc[0] - other.transform.cells[3];
            let dy = dc[1] - other.transform.cells[7];
            let dz = dc[2] - other.transform.cells[11];
            dx * dx + dy * dy + dz * dz <= DRIVE_COLLISION_CLEARANCE_SQ
        })
}

fn find_joint(doc: &AssemblyDocument, id: u64) -> Result<&JointInfo, DomainError> {
    doc.wire_state()
        .joints
        .iter()
        .find(|j| j.id == id)
        .ok_or_else(|| {
            wire_err(
                METHOD_ASSEMBLY_DRIVE_PREVIEW,
                format!("existing joint id, got {id}"),
            )
        })
}

fn sample_drive_values(s: &DriveSettingsDTO) -> Result<Vec<f64>, DomainError> {
    let forward = ramp_drive_values(s)?;
    let reps = usize::try_from(s.repetition_count.max(1)).unwrap_or(1);
    let mut out = Vec::with_capacity(forward.len().saturating_mul(reps));
    for r in 0..reps {
        if s.repetition_start_end_start && r % 2 == 1 {
            out.extend(forward.iter().rev().copied());
        } else {
            out.extend(forward.iter().copied());
        }
    }
    Ok(out)
}

fn ramp_drive_values(s: &DriveSettingsDTO) -> Result<Vec<f64>, DomainError> {
    validate_ramp_bounds(s)?;
    let count = (((s.end - s.start).abs() / s.step).floor() as usize).min(MAX_DRIVE_STEPS);
    let sign = if s.end >= s.start { 1.0 } else { -1.0 };
    let mut out: Vec<f64> = (0..=count)
        .map(|i| s.start + sign * s.step * (i as f64))
        .collect();
    let tol = s.end.abs().max(s.step.abs()).max(1.0) * f64::EPSILON * 1024.0;
    if out.last().is_none_or(|&v| (v - s.end).abs() > tol) {
        out.push(s.end);
    }
    Ok(out)
}

fn validate_ramp_bounds(s: &DriveSettingsDTO) -> Result<(), DomainError> {
    if !s.start.is_finite() || !s.end.is_finite() || !s.step.is_finite() || s.step <= 0.0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_DRIVE_PREVIEW,
            format!(
                "finite start/end and step > 0, got start={} end={} step={}",
                s.start, s.end, s.step
            ),
        ));
    }
    Ok(())
}

fn snapshot_placements(doc: &AssemblyDocument) -> Result<Vec<DrivePlacement>, DomainError> {
    doc.occurrences()
        .iter()
        .filter(|occ| !occ.suppressed)
        .map(|occ| {
            let transform = occ
                .placement()
                .map_err(|e| wire_err(METHOD_ASSEMBLY_DRIVE_PREVIEW, e))?;
            Ok(DrivePlacement {
                occurrence: occ.session_id,
                transform,
            })
        })
        .collect()
}
