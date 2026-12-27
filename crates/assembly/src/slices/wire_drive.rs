// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for the preview of a joint drive (#4302, #4380, #4398).

use crate::{
    document::AssemblyDocument,
    eval::ComponentSnapshotRegistry,
    positioning::{Drive, JointVariable, joint_variables, preview},
    slices::wire::{decode_json, encode_json, wire_err},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// The largest number of positions in one preview; each one is a complete solve.
const MAX_DRIVE_STEPS: usize = 2048;

/// Dispatch the drive preview, which does not change the document.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    (method == METHOD_ASSEMBLY_DRIVE_PREVIEW).then(|| handle_preview(doc, components, json))
}

fn handle_preview(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    json: &str,
) -> Result<String, DomainError> {
    let args: DriveJointArgs = decode_json(METHOD_ASSEMBLY_DRIVE_PREVIEW, json)?;
    let mut joints = doc.wire_state().joints.iter();
    let joint = joints.find(|row| row.id == args.joint);
    let joint = joint.ok_or_else(|| refused(format!("existing joint id, got {}", args.joint)))?;
    let values = sample(&args.settings)?;
    let drive = Drive {
        joint: args.joint,
        variable: driven_variable(joint, &args.settings.variable)?,
        values: &values,
        stops_at_collision: args.settings.collision_detection,
    };
    encode_json(&preview(doc, components, &drive)?)
}

fn refused(detail: impl std::fmt::Display) -> DomainError {
    wire_err(METHOD_ASSEMBLY_DRIVE_PREVIEW, detail)
}

/// The variable of the request, or the first one of the joint type.
fn driven_variable(joint: &JointInfo, requested: &str) -> Result<JointVariable, DomainError> {
    let mut variables = joint_variables(&joint.type_).iter().copied();
    let found = match requested {
        "" | "natural" => variables.next(),
        "angular" => variables.find(|variable| *variable == JointVariable::Angular),
        "linear" => variables.find(|variable| *variable == JointVariable::Linear),
        _ => None,
    };
    let (id, kind) = (joint.id, &joint.type_);
    found.ok_or_else(|| {
        let expected = "drivable joint for variable";
        refused(format!("{expected} {requested:?}, got joint {id} ({kind})"))
    })
}

fn sample(settings: &DriveSettingsDTO) -> Result<Vec<f64>, DomainError> {
    let forward = ramp(settings)?;
    let count = usize::try_from(settings.repetition_count.max(1)).unwrap_or(usize::MAX);
    require_few(forward.len().saturating_mul(count))?;
    let mut values = Vec::with_capacity(forward.len() * count);
    for repetition in 0..count {
        if settings.repetition_start_end_start && repetition % 2 == 1 {
            values.extend(forward.iter().rev());
        } else {
            values.extend(&forward);
        }
    }
    Ok(values)
}

/// The preview does not leave out positions, because a collision could be between them.
fn require_few(count: usize) -> Result<(), DomainError> {
    if count <= MAX_DRIVE_STEPS {
        return Ok(());
    }
    let expected = format!("at most {MAX_DRIVE_STEPS} positions");
    Err(refused(format!(
        "{expected}, got {count}: use a larger step"
    )))
}

fn ramp(settings: &DriveSettingsDTO) -> Result<Vec<f64>, DomainError> {
    let (start, end, step) = (settings.start, settings.end, settings.step);
    if !start.is_finite() || !end.is_finite() || !step.is_finite() || step <= 0.0 {
        let given = format!("start={start} end={end} step={step}");
        return Err(refused(format!(
            "finite start/end and step > 0, got {given}"
        )));
    }
    let steps = ((end - start).abs() / step).floor();
    require_few(steps as usize)?;
    let signed = step.copysign(end - start);
    let mut values: Vec<f64> = (0..=steps as usize)
        .map(|i| start + signed * (i as f64))
        .collect();
    let rounding = end.abs().max(step).max(1.0) * f64::EPSILON * 1024.0;
    match values.last_mut() {
        Some(last) if (*last - end).abs() <= rounding => *last = end,
        _ => values.push(end),
    }
    Ok(values)
}
