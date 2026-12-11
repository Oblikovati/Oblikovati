// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly constraints, joints, and component patterns (#4302).

use crate::{
    document::AssemblyDocument,
    slices::wire::{decode_json, encode_json, wire_err},
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::*,
};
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
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE => {
            let a: AddMateArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let sol = if a.solution.eq_ignore_ascii_case("aligned") {
                "aligned"
            } else {
                "opposed"
            };
            add_constraint(doc, "mate", "Mate", a.a, a.b, a.offset, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH => {
            let a: AddFlushArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(doc, "flush", "Flush", a.a, a.b, a.offset, "")
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE => {
            let a: AddAngleArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(doc, "angle", "Angle", a.a, a.b, a.angle, &a.solution)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT => {
            let a: AddTangentArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let sol = if a.inside { "inside" } else { "outside" };
            add_constraint(doc, "tangent", "Tangent", a.a, a.b, 0.0, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT => {
            let a: AddInsertArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let sol = if a.aligned { "aligned" } else { "opposed" };
            add_constraint(doc, "insert", "Insert", a.a, a.b, a.offset, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY => {
            let a: AddSymmetryArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(doc, "symmetry", "Symmetry", a.a, a.b, 0.0, "")
        }
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE => handle_constraint_delete(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS => handle_constraint_limits(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE => encode_json(&compute_health(doc)),
        _ => return None,
    })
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
    validate_geom_ref(doc, &a)?;
    validate_geom_ref(doc, &b)?;
    if !value.is_finite() {
        return Err(wire_err(kind, "finite numeric offset/angle"));
    }
    let created = doc.mutate_wire_state(|st| {
        let id = st.next_constraint_id;
        st.next_constraint_id = id.saturating_add(1);
        let ordinal = st.constraints.iter().filter(|c| c.type_ == kind).count() + 1;
        let info = AssemblyConstraintInfo {
            id,
            type_: kind.into(),
            name: format!("{prefix}:{ordinal}"),
            a,
            b,
            value,
            solution: solution.into(),
            limits: None,
            health: "healthy".into(),
            suppressed: false,
        };
        st.constraints.push(info.clone());
        info
    });
    encode_json(&ConstraintResult {
        constraint: created,
    })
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
    if args.limits.has_min && args.limits.has_max && args.limits.min > args.limits.max {
        return Err(wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
            format!("min <= max, got {} > {}", args.limits.min, args.limits.max),
        ));
    }
    let updated = doc.mutate_wire_state(|st| {
        st.constraints
            .iter_mut()
            .find(|c| c.id == args.id)
            .map(|c| {
                c.limits = Some(Box::new(args.limits.clone()));
                c.clone()
            })
    });
    let constraint = updated.ok_or_else(|| {
        wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
            format!("existing constraint id, got {}", args.id),
        )
    })?;
    encode_json(&ConstraintResult { constraint })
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
    let created = doc.mutate_wire_state(|st| {
        let id = st.next_joint_id;
        st.next_joint_id = id.saturating_add(1);
        let ordinal = st.joints.iter().filter(|j| j.type_ == kind).count() + 1;
        let info = JointInfo {
            id,
            type_: kind.into(),
            name: format!("{prefix}:{ordinal}"),
            a: args.a,
            b: args.b,
            flip: args.flip,
            degrees_of_freedom: joint_dof(kind, false),
            limits: None,
            health: "healthy".into(),
            suppressed: false,
            gap: args.gap,
            ..JointInfo::default()
        };
        st.joints.push(info.clone());
        info
    });
    encode_json(&AssemblyJointResult { joint: created })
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
            "min limit <= max limit",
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
    })?;
    encode_json(&AssemblyJointResult { joint })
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

fn compute_health(doc: &AssemblyDocument) -> AssemblyHealthResult {
    let st = doc.wire_state();
    let active_c = st.constraints.iter().filter(|c| !c.suppressed).count() as i64;
    let mut total_dof: i64 = 0;
    let mut occ_dofs = Vec::new();
    for row in doc.occurrences() {
        if row.suppressed {
            continue;
        }
        let center = row
            .placement()
            .map(|m| Point {
                x: m.cells[3],
                y: m.cells[7],
                z: m.cells[11],
            })
            .unwrap_or_default();
        let (free_t, free_r) = if row.grounded {
            (0, 0)
        } else {
            let mut rt = 0_i64;
            let mut rr = 0_i64;
            for c in st.constraints.iter().filter(|c| !c.suppressed) {
                if c.a.occurrence == row.session_id || c.b.occurrence == row.session_id {
                    let (dt, dr) = match c.type_.as_str() {
                        "mate" | "flush" | "tangent" | "symmetry" => (1, 2),
                        "angle" => (0, 1),
                        "insert" => (3, 2),
                        _ => (0, 0),
                    };
                    rt += dt;
                    rr += dr;
                }
            }
            for j in st.joints.iter().filter(|j| !j.suppressed) {
                if j.a.occurrence == row.session_id || j.b.occurrence == row.session_id {
                    let (dt, dr) = if j.locked {
                        (3, 3)
                    } else {
                        match j.type_.as_str() {
                            "rigid" => (3, 3),
                            "rotational" => (3, 2),
                            "slider" => (2, 3),
                            "cylindrical" => (2, 2),
                            "planar" => (1, 2),
                            "ball" => (3, 0),
                            _ => (0, 0),
                        }
                    };
                    rt += dt;
                    rr += dr;
                }
            }
            ((3 - rt).max(0), (3 - rr).max(0))
        };
        let dof = free_t + free_r;
        total_dof += dof;
        occ_dofs.push(OccurrenceDOFInfo {
            occurrence: row.session_id,
            degrees_of_freedom: dof,
            translation_count: free_t,
            rotation_count: free_r,
            center,
            translation_axes: basis_axes(free_t),
            rotation_axes: basis_axes(free_r),
        });
    }
    let status = if total_dof > 0 {
        "under-constrained"
    } else {
        "well-constrained"
    };
    AssemblyHealthResult {
        status: status.into(),
        constraints: active_c,
        redundant: 0,
        degrees_of_freedom: total_dof,
        occurrences: (!occ_dofs.is_empty()).then_some(occ_dofs),
        converged: true,
    }
}

fn basis_axes(count: i64) -> Option<Vec<Vector>> {
    let basis = [
        Vector {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    ];
    let n = usize::try_from(count.clamp(0, 3)).unwrap_or(0);
    (n > 0).then(|| basis[..n].to_vec())
}
