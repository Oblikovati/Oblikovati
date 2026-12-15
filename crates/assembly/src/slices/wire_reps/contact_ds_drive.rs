// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `contactSets.*` (5), `contactSolver.*` (2), `dsJoints.*` (4), and `assemblyDrive.*` (1) (#4308).

use super::{
    RepsMutContext, RepsReadContext, decode, encode, err,
    state::{StoredContactSet, StoredDsDof, StoredDsJoint, StoredGeomRef},
};
use crate::assembly::AssemblyOccurrenceRecipe;
use oblikovati_api::{types::Matrix, wire::*};
use oblikovati_foundation::DomainError;

pub(super) fn contact_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&ContactSetsResult {
        contact_sets: Some(
            ctx.state
                .contact_sets
                .iter()
                .map(contact_set_info)
                .collect(),
        ),
    })
}

pub(super) fn solver_status(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&ContactSolverResult {
        solver: ContactSolverInfo {
            enabled: ctx.state.contact_enabled,
            set_count: ctx.state.contact_sets.len() as i64,
        },
    })
}

pub(super) fn ds_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&DSJointsResult {
        joints: Some(
            ctx.state
                .ds_joints
                .iter()
                .map(StoredDsJoint::to_wire)
                .collect(),
        ),
    })
}

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_CONTACT_SETS_CREATE => contact_create(ctx, decode(method, request_json)?),
        METHOD_CONTACT_SETS_DELETE => contact_delete(ctx, decode(method, request_json)?),
        METHOD_CONTACT_SETS_ADD_MEMBER => {
            contact_edit_member(ctx, decode(method, request_json)?, true, method)
        }
        METHOD_CONTACT_SETS_REMOVE_MEMBER => {
            contact_edit_member(ctx, decode(method, request_json)?, false, method)
        }
        METHOD_CONTACT_SOLVER_SET_ENABLED => solver_set_enabled(ctx, decode(method, request_json)?),
        METHOD_DS_JOINTS_ADD => ds_add(ctx, decode(method, request_json)?),
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION => {
            ds_set_imposed_motion(ctx, decode(method, request_json)?)
        }
        METHOD_DS_JOINTS_DELETE => ds_delete(ctx, decode(method, request_json)?),
        _ => Err(err(format!(
            "unsupported assembly contact/drive method {method:?}"
        ))),
    }
}

fn contact_create(
    ctx: &mut RepsMutContext<'_>,
    args: CreateContactSetArgs,
) -> Result<String, DomainError> {
    let id = ctx.state.next_contact_set_id;
    ctx.state.next_contact_set_id = id.saturating_add(1);
    let name = if args.name.trim().is_empty() {
        format!("Contact:{}", ctx.state.contact_sets.len() + 1)
    } else {
        args.name
    };
    let set = StoredContactSet {
        id,
        name,
        members: Vec::new(),
    };
    ctx.state.contact_sets.push(set.clone());
    encode(&ContactSetResult {
        contact_set: contact_set_info(&set),
    })
}

fn contact_delete(
    ctx: &mut RepsMutContext<'_>,
    args: ContactSetRef,
) -> Result<String, DomainError> {
    ctx.state.contact_sets.retain(|cs| cs.id != args.id);
    encode(&ContactSetsResult {
        contact_sets: Some(
            ctx.state
                .contact_sets
                .iter()
                .map(contact_set_info)
                .collect(),
        ),
    })
}

fn contact_edit_member(
    ctx: &mut RepsMutContext<'_>,
    args: ContactMemberArgs,
    add: bool,
    method: &str,
) -> Result<String, DomainError> {
    let set = ctx
        .state
        .contact_sets
        .iter_mut()
        .find(|cs| cs.id == args.set)
        .ok_or_else(|| err(format!("{method}: no contact set with id {}", args.set)))?;
    if add {
        if !set.members.contains(&args.occurrence) {
            set.members.push(args.occurrence);
        }
    } else {
        set.members.retain(|&id| id != args.occurrence);
    }
    let updated = set.clone();
    encode(&ContactSetResult {
        contact_set: contact_set_info(&updated),
    })
}

fn solver_set_enabled(
    ctx: &mut RepsMutContext<'_>,
    args: ContactSolverEnableArgs,
) -> Result<String, DomainError> {
    ctx.state.contact_enabled = args.enabled;
    encode(&ContactSolverResult {
        solver: ContactSolverInfo {
            enabled: ctx.state.contact_enabled,
            set_count: ctx.state.contact_sets.len() as i64,
        },
    })
}

fn ds_add(ctx: &mut RepsMutContext<'_>, args: AddDSJointArgs) -> Result<String, DomainError> {
    validate_geom_ref(ctx.occurrences, &args.a, METHOD_DS_JOINTS_ADD)?;
    validate_geom_ref(ctx.occurrences, &args.b, METHOD_DS_JOINTS_ADD)?;
    let (kind, trans, rot) = ds_joint_spec(&args.type_);
    let id = ctx.state.next_ds_joint_id;
    ctx.state.next_ds_joint_id = id.saturating_add(1);
    let count = ctx
        .state
        .ds_joints
        .iter()
        .filter(|j| j.kind == kind)
        .count()
        + 1;
    let mut dofs = Vec::with_capacity(trans + rot);
    for _ in 0..trans {
        dofs.push(StoredDsDof {
            rotational: false,
            imposed_motion: "free".into(),
            value: 0.0,
        });
    }
    for _ in 0..rot {
        dofs.push(StoredDsDof {
            rotational: true,
            imposed_motion: "free".into(),
            value: 0.0,
        });
    }
    let joint = StoredDsJoint {
        id,
        kind: kind.into(),
        name: format!("DSJoint:{count}"),
        a: StoredGeomRef::from_wire(&args.a),
        b: StoredGeomRef::from_wire(&args.b),
        dofs,
    };
    ctx.state.ds_joints.push(joint.clone());
    encode(&DSJointResult {
        joint: joint.to_wire(),
    })
}

fn ds_set_imposed_motion(
    ctx: &mut RepsMutContext<'_>,
    args: SetImposedMotionArgs,
) -> Result<String, DomainError> {
    let motion = match args.imposed_motion.as_str() {
        "driven" => "driven",
        "locked" => "locked",
        _ => "free",
    };
    let joint = ctx
        .state
        .ds_joints
        .iter_mut()
        .find(|j| j.id == args.id)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_DS_JOINTS_SET_IMPOSED_MOTION}: no DS joint with id {}",
                args.id
            ))
        })?;
    let Some(i) = usize::try_from(args.dof_index)
        .ok()
        .filter(|&i| i < joint.dofs.len())
    else {
        return Err(err(format!(
            "{METHOD_DS_JOINTS_SET_IMPOSED_MOTION}: DOF index {} out of range (0..{})",
            args.dof_index,
            joint.dofs.len()
        )));
    };
    joint.dofs[i].imposed_motion = motion.into();
    joint.dofs[i].value = args.value;
    let updated = joint.clone();
    encode(&DSJointResult {
        joint: updated.to_wire(),
    })
}

fn ds_delete(ctx: &mut RepsMutContext<'_>, args: DeleteDSJointArgs) -> Result<String, DomainError> {
    let before = ctx.state.ds_joints.len();
    ctx.state.ds_joints.retain(|j| j.id != args.id);
    if ctx.state.ds_joints.len() == before {
        return Err(err(format!(
            "{METHOD_DS_JOINTS_DELETE}: no DS joint with id {}",
            args.id
        )));
    }
    encode(&DSJointsResult {
        joints: Some(
            ctx.state
                .ds_joints
                .iter()
                .map(StoredDsJoint::to_wire)
                .collect(),
        ),
    })
}

pub(super) fn drive_preview(
    ctx: &RepsReadContext<'_>,
    args: DriveJointArgs,
) -> Result<String, DomainError> {
    let (_, kind, moved_occ, _, _) = ctx
        .joints
        .iter()
        .find(|(id, _, _, _, _)| *id == args.joint)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_ASSEMBLY_DRIVE_PREVIEW}: no joint with id {} to drive",
                args.joint
            ))
        })?;
    let resolved = resolve_drive_variable(kind, &args.settings.variable).ok_or_else(|| {
        err(format!(
            "{METHOD_ASSEMBLY_DRIVE_PREVIEW}: joint {} ({kind}) is not drivable for variable {:?}",
            args.joint, args.settings.variable
        ))
    })?;
    let values = drive_values(&args.settings);
    let mut frames = Vec::with_capacity(values.len());
    for value in values {
        let delta = if resolved == "linear" {
            translation_mat4(value, 0.0, 0.0)
        } else {
            rotation_z_mat4(value)
        };
        let placements = ctx
            .occurrences
            .iter()
            .filter(|r| !r.suppressed && !r.grounded)
            .map(|r| {
                let base = slice_to_mat4(&r.transform);
                let cells = if r.session_id == *moved_occ {
                    mul_mat4(&delta, &base)
                } else {
                    base
                };
                DrivePlacement {
                    occurrence: r.session_id,
                    transform: Matrix { cells },
                }
            })
            .collect();
        frames.push(DriveFrame {
            value,
            placements: Some(placements),
            collided: false,
        });
    }
    encode(&DriveResult {
        frames: Some(frames),
        stopped_by_collision: false,
        stopped_at_step: 0,
    })
}

fn validate_geom_ref(
    rows: &[AssemblyOccurrenceRecipe],
    g: &ConstraintGeomRef,
    method: &str,
) -> Result<(), DomainError> {
    if !rows.iter().any(|r| r.session_id == g.occurrence) {
        return Err(err(format!(
            "{method}: no occurrence with id {} in the assembly",
            g.occurrence
        )));
    }
    if g.entity.trim().is_empty() {
        return Err(err(format!(
            "{method}: geometry reference on occurrence {} requires a non-empty entity key",
            g.occurrence
        )));
    }
    Ok(())
}

fn contact_set_info(cs: &StoredContactSet) -> ContactSetInfo {
    ContactSetInfo {
        id: cs.id,
        name: cs.name.clone(),
        members: (!cs.members.is_empty()).then(|| cs.members.clone()),
    }
}

fn ds_joint_spec(raw: &str) -> (&'static str, usize, usize) {
    match raw {
        "rotational" => ("rotational", 0, 1),
        "prismatic" => ("prismatic", 1, 0),
        "cylindrical" => ("cylindrical", 1, 1),
        "planar" => ("planar", 2, 1),
        "spherical" => ("spherical", 0, 3),
        _ => ("rigid", 0, 0),
    }
}

fn resolve_drive_variable(joint_kind: &str, requested: &str) -> Option<&'static str> {
    let req = match requested {
        "angular" => "angular",
        "linear" => "linear",
        _ => "natural",
    };
    match joint_kind {
        "rotational" => (req == "natural" || req == "angular").then_some("angular"),
        "slider" => (req == "natural" || req == "linear").then_some("linear"),
        "cylindrical" => Some(if req == "linear" { "linear" } else { "angular" }),
        _ => None,
    }
}

fn drive_values(s: &DriveSettingsDTO) -> Vec<f64> {
    let forward = ramp_values(s.start, s.end, s.step);
    let reps = s.repetition_count.max(1);
    let mut out = Vec::with_capacity(forward.len().saturating_mul(reps as usize));
    for r in 0..reps {
        if s.repetition_start_end_start && r % 2 == 1 {
            out.extend(forward.iter().rev().copied());
        } else {
            out.extend(forward.iter().copied());
        }
    }
    out
}

fn ramp_values(start: f64, end: f64, step: f64) -> Vec<f64> {
    if step <= 0.0 {
        return vec![start, end];
    }
    let dir = if end < start { -1.0 } else { 1.0 };
    let mut out = Vec::new();
    let mut v = start;
    let max_steps = 10_000;
    while (v - end) * dir < step * 0.5 && out.len() < max_steps {
        out.push(v);
        v += step * dir;
    }
    if out.last().copied() != Some(end) {
        out.push(end);
    }
    out
}

fn slice_to_mat4(raw: &[f64]) -> [f64; 16] {
    if raw.len() == 16 {
        let mut cells = [0.0; 16];
        cells.copy_from_slice(raw);
        cells
    } else {
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ]
    }
}

fn translation_mat4(dx: f64, dy: f64, dz: f64) -> [f64; 16] {
    [
        1.0, 0.0, 0.0, dx, 0.0, 1.0, 0.0, dy, 0.0, 0.0, 1.0, dz, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn rotation_z_mat4(angle: f64) -> [f64; 16] {
    let (s, c) = angle.sin_cos();
    [
        c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn mul_mat4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[r * 4 + c] = a[r * 4] * b[c]
                + a[r * 4 + 1] * b[4 + c]
                + a[r * 4 + 2] * b[8 + c]
                + a[r * 4 + 3] * b[12 + c];
        }
    }
    out
}
