// SPDX-License-Identifier: GPL-2.0-only
//! Extended wire handlers for motion/transitional/custom/snap constraints,
//! joint origin updates, and drive previews (#4302).

use crate::{
    document::AssemblyDocument,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_relations::add_constraint,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

const MAX_DRIVE_STEPS: usize = 2048;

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
        return Err(wire_err(method, "non-empty custom constraint kind"));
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
    validate_joint_origin(&args)?;
    let updated = doc.mutate_wire_state(|st| {
        let j = st.joints.iter_mut().find(|j| j.id == args.id)?;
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

fn validate_joint_origin(args: &SetJointOriginArgs) -> Result<(), DomainError> {
    if args.which != 1 && args.which != 2 {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("which in {{1, 2}}, got {}", args.which),
        ));
    }
    if !args.x_offset.is_finite() || !args.y_offset.is_finite() {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            "finite xOffset and yOffset",
        ));
    }
    Ok(())
}

fn handle_drive_preview(doc: &AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DriveJointArgs = decode_json(METHOD_ASSEMBLY_DRIVE_PREVIEW, json)?;
    let _joint = find_joint(doc, args.joint)?;
    let values = sample_drive_values(&args.settings)?;
    let placements = snapshot_placements(doc)?;
    let frames = values
        .into_iter()
        .map(|value| DriveFrame {
            value,
            placements: Some(placements.clone()),
            collided: false,
        })
        .collect();
    encode_json(&DriveResult {
        frames: Some(frames),
        stopped_by_collision: false,
        stopped_at_step: 0,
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
    if !s.start.is_finite() || !s.end.is_finite() || !s.step.is_finite() || s.step <= 0.0 {
        return Err(wire_err(
            METHOD_ASSEMBLY_DRIVE_PREVIEW,
            format!("finite start/end and step > 0, got step={}", s.step),
        ));
    }
    let span = (s.end - s.start).abs();
    let count = ((span / s.step).floor() as usize).min(MAX_DRIVE_STEPS);
    let sign = if s.end >= s.start { 1.0 } else { -1.0 };
    let mut out: Vec<f64> = (0..=count)
        .map(|i| s.start + sign * s.step * (i as f64))
        .collect();
    let endpoint_tol = s.end.abs().max(s.step.abs()).max(1.0) * f64::EPSILON * 1024.0;
    if out.last().is_none_or(|&v| (v - s.end).abs() > endpoint_tol) {
        out.push(s.end);
    }
    Ok(out)
}

fn snapshot_placements(doc: &AssemblyDocument) -> Result<Vec<DrivePlacement>, DomainError> {
    doc.occurrences()
        .iter()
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
