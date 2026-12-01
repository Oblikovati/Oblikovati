// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `contactSets.*` (5), `contactSolver.*` (2), `dsJoints.*` (4), and `assemblyDrive.*` (1).

use super::state::{
    StoredContactSet, StoredDsDof, StoredDsJoint, read_reps_state, write_reps_state,
};
use crate::{
    assembly_api::{
        constraints::validate_geom_ref,
        math::{identity_matrix, mul_mat4, rotation_about_axis_mat4, translation_mat4},
        state::{StoredGeomRef, active_assembly, read_state},
    },
    decode, encode,
};
use oblikovati_api::{Error, types::Matrix, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_CONTACT_SETS_CREATE => contact_create(files, decode(method, request)?),
        METHOD_CONTACT_SETS_LIST => contact_list(files),
        METHOD_CONTACT_SETS_DELETE => contact_delete(files, decode(method, request)?),
        METHOD_CONTACT_SETS_ADD_MEMBER => contact_add_member(files, decode(method, request)?),
        METHOD_CONTACT_SETS_REMOVE_MEMBER => contact_remove_member(files, decode(method, request)?),
        METHOD_CONTACT_SOLVER_SET_ENABLED => solver_set_enabled(files, decode(method, request)?),
        METHOD_CONTACT_SOLVER_STATUS => solver_status(files),
        METHOD_DS_JOINTS_LIST => ds_list(files),
        METHOD_DS_JOINTS_ADD => ds_add(files, decode(method, request)?),
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION => {
            ds_set_imposed_motion(files, decode(method, request)?)
        }
        METHOD_DS_JOINTS_DELETE => ds_delete(files, decode(method, request)?),
        METHOD_ASSEMBLY_DRIVE_PREVIEW => drive_preview(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported assembly contact/drive method {method:?}"
        ))),
    }
}

fn contact_create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CreateContactSetArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_CONTACT_SETS_CREATE)?;
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Create Contact Set", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let id = state.next_contact_set_id;
            state.next_contact_set_id = id.saturating_add(1);
            let name = if args.name.trim().is_empty() {
                format!("Contact:{}", state.contact_sets.len() + 1)
            } else {
                args.name
            };
            let set = StoredContactSet {
                id,
                name,
                members: Vec::new(),
            };
            state.contact_sets.push(set.clone());
            write_reps_state(snapshot, &state)?;
            Ok::<StoredContactSet, Error>(set)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ContactSetResult {
        contact_set: contact_set_info(&created),
    })
}

fn contact_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_CONTACT_SETS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&ContactSetsResult {
        contact_sets: Some(state.contact_sets.iter().map(contact_set_info).collect()),
    })
}

fn contact_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ContactSetRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_CONTACT_SETS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Contact Set", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            state.contact_sets.retain(|cs| cs.id != args.id);
            let out = state.contact_sets.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<Vec<StoredContactSet>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ContactSetsResult {
        contact_sets: Some(remaining.iter().map(contact_set_info).collect()),
    })
}

fn contact_add_member<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ContactMemberArgs,
) -> Result<Vec<u8>, Error> {
    contact_edit_member(files, args, true, METHOD_CONTACT_SETS_ADD_MEMBER)
}

fn contact_remove_member<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ContactMemberArgs,
) -> Result<Vec<u8>, Error> {
    contact_edit_member(files, args, false, METHOD_CONTACT_SETS_REMOVE_MEMBER)
}

fn contact_edit_member<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ContactMemberArgs,
    add: bool,
    method: &str,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, method)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Contact Set", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let set = state
                .contact_sets
                .iter_mut()
                .find(|cs| cs.id == args.set)
                .ok_or_else(|| Error(format!("{method}: no contact set with id {}", args.set)))?;
            if add {
                if !set.members.contains(&args.occurrence) {
                    set.members.push(args.occurrence);
                }
            } else {
                set.members.retain(|&id| id != args.occurrence);
            }
            let out = set.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredContactSet, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ContactSetResult {
        contact_set: contact_set_info(&updated),
    })
}

fn solver_set_enabled<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ContactSolverEnableArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_CONTACT_SOLVER_SET_ENABLED)?;
    let info = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Set Contact Solver Enabled", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            state.contact_enabled = args.enabled;
            let info = ContactSolverInfo {
                enabled: state.contact_enabled,
                set_count: state.contact_sets.len() as i64,
            };
            write_reps_state(snapshot, &state)?;
            Ok::<ContactSolverInfo, Error>(info)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ContactSolverResult { solver: info })
}

fn solver_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_CONTACT_SOLVER_STATUS)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&ContactSolverResult {
        solver: ContactSolverInfo {
            enabled: state.contact_enabled,
            set_count: state.contact_sets.len() as i64,
        },
    })
}

fn ds_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DS_JOINTS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&DSJointsResult {
        joints: Some(state.ds_joints.iter().map(StoredDsJoint::to_wire).collect()),
    })
}

fn ds_add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddDSJointArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DS_JOINTS_ADD)?;
    let (kind, trans, rot) = ds_joint_spec(&args.type_);
    let stored = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add DS Joint", |snapshot, _| {
            let rows = snapshot.assembly.as_deref().ok_or_else(|| {
                Error(format!(
                    "{METHOD_DS_JOINTS_ADD}: document {owner} is not an assembly"
                ))
            })?;
            validate_geom_ref(rows, &args.a, METHOD_DS_JOINTS_ADD)?;
            validate_geom_ref(rows, &args.b, METHOD_DS_JOINTS_ADD)?;
            let mut state = read_reps_state(snapshot)?;
            let id = state.next_ds_joint_id;
            state.next_ds_joint_id = id.saturating_add(1);
            let count = state.ds_joints.iter().filter(|j| j.kind == kind).count() + 1;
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
            state.ds_joints.push(joint.clone());
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDsJoint, Error>(joint)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DSJointResult {
        joint: stored.to_wire(),
    })
}

fn ds_set_imposed_motion<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetImposedMotionArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DS_JOINTS_SET_IMPOSED_MOTION)?;
    let motion = match args.imposed_motion.as_str() {
        "driven" => "driven",
        "locked" => "locked",
        _ => "free",
    };
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Set DS Imposed Motion", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let joint = state
                .ds_joints
                .iter_mut()
                .find(|j| j.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_DS_JOINTS_SET_IMPOSED_MOTION}: no DS joint with id {}",
                        args.id
                    ))
                })?;
            let dof_idx = usize::try_from(args.dof_index)
                .ok()
                .filter(|&i| i < joint.dofs.len());
            let Some(i) = dof_idx else {
                return Err(Error(format!(
                    "{METHOD_DS_JOINTS_SET_IMPOSED_MOTION}: DOF index {} out of range (0..{})",
                    args.dof_index,
                    joint.dofs.len()
                )));
            };
            joint.dofs[i].imposed_motion = motion.into();
            joint.dofs[i].value = args.value;
            let out = joint.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDsJoint, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DSJointResult {
        joint: updated.to_wire(),
    })
}

fn ds_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeleteDSJointArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DS_JOINTS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete DS Joint", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let before = state.ds_joints.len();
            state.ds_joints.retain(|j| j.id != args.id);
            if state.ds_joints.len() == before {
                return Err(Error(format!(
                    "{METHOD_DS_JOINTS_DELETE}: no DS joint with id {}",
                    args.id
                )));
            }
            let out = state.ds_joints.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<Vec<StoredDsJoint>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DSJointsResult {
        joints: Some(remaining.iter().map(StoredDsJoint::to_wire).collect()),
    })
}

fn drive_preview<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    args: DriveJointArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_DRIVE_PREVIEW)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let snapshot = session.snapshot();
    let rows = snapshot.assembly.as_deref().ok_or_else(|| {
        Error(format!(
            "{METHOD_ASSEMBLY_DRIVE_PREVIEW}: document {owner} is not an assembly"
        ))
    })?;
    let api = read_state(snapshot)?;
    let joint = api
        .joints
        .iter()
        .find(|j| j.id == args.joint)
        .ok_or_else(|| {
            Error(format!(
                "{METHOD_ASSEMBLY_DRIVE_PREVIEW}: no joint with id {} to drive",
                args.joint
            ))
        })?;
    let resolved =
        resolve_drive_variable(&joint.kind, &args.settings.variable).ok_or_else(|| {
            Error(format!(
                "{METHOD_ASSEMBLY_DRIVE_PREVIEW}: joint {} ({}) is not drivable for variable {:?}",
                args.joint, joint.kind, args.settings.variable
            ))
        })?;
    let values = drive_values(&args.settings);
    let moved_occ = joint.b.occurrence;
    let mut frames = Vec::with_capacity(values.len());
    for value in values {
        let delta = if resolved == "linear" {
            translation_mat4(value, 0.0, 0.0)
        } else {
            rotation_about_axis_mat4([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], value)
        };
        let placements = rows
            .iter()
            .filter(|r| !r.suppressed && !r.grounded)
            .map(|r| {
                let base = slice_to_mat4(&r.transform);
                let cells = if r.session_id == moved_occ {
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

fn contact_set_info(cs: &StoredContactSet) -> ContactSetInfo {
    let members = if cs.members.is_empty() {
        None
    } else {
        Some(cs.members.clone())
    };
    ContactSetInfo {
        id: cs.id,
        name: cs.name.clone(),
        members,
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
        identity_matrix().cells
    }
}
