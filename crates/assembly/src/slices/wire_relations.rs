// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly constraints, joints, and component patterns (#4302).

use crate::{
    document::AssemblyDocument,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_relations_health::{compute_health, handle_constraints_solve},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch read-only queries for constraints, constraint health, joints, and patterns.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_LIST => encode_json(&ConstraintsResult {
            constraints: Some(doc.wire_state().constraints.clone()),
        }),
        METHOD_ASSEMBLY_CONSTRAINTS_HEALTH => encode_json(&compute_health(doc)),
        METHOD_ASSEMBLY_JOINTS_LIST => encode_json(&AssemblyJointsResult {
            joints: Some(doc.wire_state().joints.clone()),
        }),
        _ => return None,
    })
}

/// Dispatch mutating constraint and joint commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if let Some(res) = try_constraint_command(doc, method, json) {
        return Some(res);
    }
    try_joint_command(doc, method, json)
}

fn try_constraint_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE => handle_add_mate(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH => handle_add_flush(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE => handle_add_angle(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT => handle_add_tangent(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT => handle_add_insert(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY => handle_add_symmetry(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE => handle_constraint_delete(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS => handle_constraint_limits(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE => handle_constraints_solve(doc),
        _ => return None,
    })
}

fn handle_add_mate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddMateArgs = decode_json(method, json)?;
    let sol = if a.solution.eq_ignore_ascii_case("aligned") {
        "aligned"
    } else {
        "opposed"
    };
    add_constraint(doc, "mate", "Mate", a.a, a.b, a.offset, sol)
}

fn handle_add_flush(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddFlushArgs = decode_json(method, json)?;
    add_constraint(doc, "flush", "Flush", a.a, a.b, a.offset, "")
}

fn handle_add_angle(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddAngleArgs = decode_json(method, json)?;
    add_constraint(doc, "angle", "Angle", a.a, a.b, a.angle, &a.solution)
}

fn handle_add_tangent(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddTangentArgs = decode_json(method, json)?;
    let sol = if a.inside { "inside" } else { "outside" };
    add_constraint(doc, "tangent", "Tangent", a.a, a.b, 0.0, sol)
}

fn handle_add_insert(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddInsertArgs = decode_json(method, json)?;
    let sol = if a.aligned { "aligned" } else { "opposed" };
    add_constraint(doc, "insert", "Insert", a.a, a.b, a.offset, sol)
}

fn handle_add_symmetry(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddSymmetryArgs = decode_json(method, json)?;
    add_constraint(doc, "symmetry", "Symmetry", a.a, a.b, 0.0, "")
}

struct ConstraintDraft<'a> {
    kind: &'a str,
    prefix: &'a str,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    value: f64,
    solution: &'a str,
}

pub(super) fn add_constraint(
    doc: &mut AssemblyDocument,
    kind: &str,
    prefix: &str,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    value: f64,
    solution: &str,
) -> Result<String, DomainError> {
    let draft = ConstraintDraft {
        kind,
        prefix,
        a,
        b,
        value,
        solution,
    };
    commit_constraint_draft(doc, draft)
}

fn commit_constraint_draft(
    doc: &mut AssemblyDocument,
    draft: ConstraintDraft<'_>,
) -> Result<String, DomainError> {
    validate_geom_ref(doc, &draft.a)?;
    validate_geom_ref(doc, &draft.b)?;
    if !draft.value.is_finite() {
        return Err(wire_err(
            draft.kind,
            format!("finite numeric offset/angle, got {}", draft.value),
        ));
    }
    let constraint = doc.mutate_wire_state(|st| push_constraint_record(st, draft));
    encode_json(&ConstraintResult { constraint })
}

fn push_constraint_record(
    st: &mut crate::document_ops::AssemblyWireState,
    draft: ConstraintDraft<'_>,
) -> AssemblyConstraintInfo {
    let id = st.next_constraint_id;
    st.next_constraint_id = id.saturating_add(1);
    let ordinal = st
        .constraints
        .iter()
        .filter(|c| c.type_ == draft.kind)
        .count()
        + 1;
    let name = format!("{}:{ordinal}", draft.prefix);
    let info = make_constraint_info(id, name, draft);
    st.constraints.push(info.clone());
    info
}

fn make_constraint_info(id: u64, name: String, d: ConstraintDraft<'_>) -> AssemblyConstraintInfo {
    AssemblyConstraintInfo {
        id,
        type_: d.kind.into(),
        name,
        a: d.a,
        b: d.b,
        value: d.value,
        solution: d.solution.into(),
        limits: None,
        health: "healthy".into(),
        suppressed: false,
    }
}

fn handle_constraint_delete(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteAssemblyConstraintArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_DELETE, json)?;
    let remaining = doc.mutate_wire_state(|st| {
        let before = st.constraints.len();
        st.constraints.retain(|c| c.id != args.id);
        (before != st.constraints.len()).then(|| st.constraints.clone())
    });
    let list = remaining.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
            format!("existing constraint id, got {}", args.id),
        )
    })?;
    encode_json(&ConstraintsResult {
        constraints: Some(list),
    })
}

fn handle_constraint_limits(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetConstraintLimitsArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS, json)?;
    validate_constraint_limits(&args.limits)?;
    let updated = doc.mutate_wire_state(|st| {
        let c = st.constraints.iter_mut().find(|c| c.id == args.id)?;
        c.limits = Some(Box::new(args.limits.clone()));
        Some(c.clone())
    });
    let constraint = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
            format!("existing constraint id, got {}", args.id),
        )
    })?;
    encode_json(&ConstraintResult { constraint })
}

fn validate_constraint_limits(limits: &ConstraintLimits) -> Result<(), DomainError> {
    if limits.has_min && limits.has_max && limits.min > limits.max {
        return Err(wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
            format!("min <= max, got {} > {}", limits.min, limits.max),
        ));
    }
    Ok(())
}

fn try_joint_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    let (kind, prefix) = match method {
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID => ("rigid", "Rigid"),
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL => ("rotational", "Rotational"),
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER => ("slider", "Slider"),
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL => ("cylindrical", "Cylindrical"),
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR => ("planar", "Planar"),
        METHOD_ASSEMBLY_JOINTS_ADD_BALL => ("ball", "Ball"),
        METHOD_ASSEMBLY_JOINTS_DELETE => return Some(handle_joint_delete(doc, json)),
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS => return Some(handle_joint_limits(doc, json)),
        METHOD_ASSEMBLY_JOINTS_SET_FLIP => return Some(handle_joint_flip(doc, json)),
        METHOD_ASSEMBLY_JOINTS_SET_STATE => return Some(handle_joint_state(doc, json)),
        _ => return None,
    };
    Some(handle_joint_add(doc, method, kind, prefix, json))
}

fn handle_joint_add(
    doc: &mut AssemblyDocument,
    method: &str,
    kind: &str,
    prefix: &str,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddJointArgs = decode_json(method, json)?;
    validate_geom_ref(doc, &args.a)?;
    validate_geom_ref(doc, &args.b)?;
    let joint = doc.mutate_wire_state(|st| {
        let id = st.next_joint_id;
        st.next_joint_id = id.saturating_add(1);
        let ordinal = st.joints.iter().filter(|j| j.type_ == kind).count() + 1;
        let info = make_joint_info(id, kind, format!("{prefix}:{ordinal}"), args);
        st.joints.push(info.clone());
        info
    });
    encode_json(&AssemblyJointResult { joint })
}

fn make_joint_info(id: u64, kind: &str, name: String, args: AddJointArgs) -> JointInfo {
    JointInfo {
        id,
        type_: kind.into(),
        name,
        a: args.a,
        b: args.b,
        flip: args.flip,
        degrees_of_freedom: joint_dof(kind, false),
        limits: None,
        health: "healthy".into(),
        suppressed: false,
        gap: args.gap,
        ..JointInfo::default()
    }
}

fn handle_joint_delete(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteJointArgs = decode_json(METHOD_ASSEMBLY_JOINTS_DELETE, json)?;
    let remaining = doc.mutate_wire_state(|st| {
        let before = st.joints.len();
        st.joints.retain(|j| j.id != args.id);
        (before != st.joints.len()).then(|| st.joints.clone())
    });
    let list = remaining.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_JOINTS_DELETE,
            format!("existing joint id, got {}", args.id),
        )
    })?;
    encode_json(&AssemblyJointsResult { joints: Some(list) })
}

fn handle_joint_limits(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetJointLimitsArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_LIMITS, json)?;
    let l = &args.limits;
    if (l.has_linear_min && l.has_linear_max && l.linear_min > l.linear_max)
        || (l.has_angular_min && l.has_angular_max && l.angular_min > l.angular_max)
    {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
            format!(
                "min limit <= max limit, got linear=({}..{}) angular=({}..{})",
                l.linear_min, l.linear_max, l.angular_min, l.angular_max
            ),
        ));
    }
    let joint = mutate_joint_by_id(doc, args.id, METHOD_ASSEMBLY_JOINTS_SET_LIMITS, |j| {
        j.limits = Some(Box::new(args.limits.clone()));
    })?;
    encode_json(&AssemblyJointResult { joint })
}

fn handle_joint_flip(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetJointFlipArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_FLIP, json)?;
    let joint = mutate_joint_by_id(doc, args.id, METHOD_ASSEMBLY_JOINTS_SET_FLIP, |j| {
        j.flip = args.flip;
    })?;
    encode_json(&AssemblyJointResult { joint })
}

fn handle_joint_state(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetJointStateArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_STATE, json)?;
    let joint = mutate_joint_by_id(doc, args.id, METHOD_ASSEMBLY_JOINTS_SET_STATE, |j| {
        apply_joint_state(j, &args);
    })?;
    encode_json(&AssemblyJointResult { joint })
}

fn apply_joint_state(j: &mut JointInfo, args: &SetJointStateArgs) {
    if let Some(v) = args.gap.as_deref() {
        j.gap = *v;
    }
    if let Some(v) = args.linear_position.as_deref() {
        j.linear_position = *v;
    }
    if let Some(v) = args.angular_position.as_deref() {
        j.angular_position = *v;
    }
    if let Some(v) = args.locked.as_deref() {
        j.locked = *v;
    }
    if let Some(v) = args.protected.as_deref() {
        j.protected = *v;
    }
    j.degrees_of_freedom = joint_dof(&j.type_, j.locked);
}

fn mutate_joint_by_id(
    doc: &mut AssemblyDocument,
    id: u64,
    method: &str,
    f: impl FnOnce(&mut JointInfo),
) -> Result<JointInfo, DomainError> {
    doc.mutate_wire_state(|st| {
        st.joints.iter_mut().find(|j| j.id == id).map(|j| {
            f(j);
            j.clone()
        })
    })
    .ok_or_else(|| wire_err(method, format!("existing joint id, got {id}")))
}

pub(super) fn validate_geom_ref(
    doc: &AssemblyDocument,
    r: &ConstraintGeomRef,
) -> Result<(), DomainError> {
    if r.occurrence == 0 {
        return Ok(());
    }
    let _ = doc.find_occurrence(r.occurrence)?;
    Ok(())
}

fn joint_dof(kind: &str, locked: bool) -> i64 {
    if locked {
        return 0;
    }
    match kind {
        "rigid" => 0,
        "rotational" | "slider" => 1,
        "cylindrical" => 2,
        "planar" | "ball" => 3,
        _ => 6,
    }
}
