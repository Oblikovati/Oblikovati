// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for all 12 `assemblyJoints.*` wire methods.

use super::constraints::validate_geom_ref;
use super::state::{
    StoredGeomRef, StoredJoint, StoredJointLimits, active_assembly, read_state, write_state,
};
use crate::{decode, encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_JOINTS_LIST => list(files),
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID => {
            add_joint(files, method, "rigid", "Rigid", decode(method, request)?)
        }
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL => add_joint(
            files,
            method,
            "rotational",
            "Rotational",
            decode(method, request)?,
        ),
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER => {
            add_joint(files, method, "slider", "Slider", decode(method, request)?)
        }
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL => add_joint(
            files,
            method,
            "cylindrical",
            "Cylindrical",
            decode(method, request)?,
        ),
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR => {
            add_joint(files, method, "planar", "Planar", decode(method, request)?)
        }
        METHOD_ASSEMBLY_JOINTS_ADD_BALL => {
            add_joint(files, method, "ball", "Ball", decode(method, request)?)
        }
        METHOD_ASSEMBLY_JOINTS_DELETE => delete(files, decode(method, request)?),
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS => set_limits(files, decode(method, request)?),
        METHOD_ASSEMBLY_JOINTS_SET_FLIP => set_flip(files, decode(method, request)?),
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN => set_origin(files, decode(method, request)?),
        METHOD_ASSEMBLY_JOINTS_SET_STATE => set_state(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported assembly joint method {method:?}"
        ))),
    }
}

fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_state(session.snapshot())?;
    encode(&AssemblyJointsResult {
        joints: Some(state.joints.iter().map(joint_info).collect()),
    })
}

fn add_joint<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    kind: &str,
    prefix: &str,
    args: AddJointArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, method)?;
    let stored = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Joint", |snapshot, _| {
            let rows = snapshot
                .assembly
                .as_deref()
                .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))?;
            validate_geom_ref(rows, &args.a, method)?;
            validate_geom_ref(rows, &args.b, method)?;
            let mut state = read_state(snapshot)?;
            let id = state.next_joint_id;
            state.next_joint_id = id.saturating_add(1);
            let count = state.joints.iter().filter(|j| j.kind == kind).count() + 1;
            let joint = StoredJoint {
                id,
                kind: kind.into(),
                name: format!("{prefix}:{count}"),
                a: StoredGeomRef::from_wire(&args.a),
                b: StoredGeomRef::from_wire(&args.b),
                flip: args.flip,
                gap: args.gap,
                health: "healthy".into(),
                ..Default::default()
            };
            state.joints.push(joint.clone());
            write_state(snapshot, &state)?;
            Ok::<StoredJoint, Error>(joint)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyJointResult {
        joint: joint_info(&stored),
    })
}

fn delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeleteJointArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Joint", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pos = state
                .joints
                .iter()
                .position(|j| j.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_JOINTS_DELETE}: no joint with id {}",
                        args.id
                    ))
                })?;
            state.joints.remove(pos);
            let out = state.joints.clone();
            write_state(snapshot, &state)?;
            Ok::<Vec<StoredJoint>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyJointsResult {
        joints: Some(remaining.iter().map(joint_info).collect()),
    })
}

fn set_limits<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetJointLimitsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_SET_LIMITS)?;
    let limits = StoredJointLimits::from_wire(&args.limits);
    if limits.has_linear_min && limits.has_linear_max && limits.linear_min > limits.linear_max {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_JOINTS_SET_LIMITS}: linearMin {} exceeds linearMax {}",
            limits.linear_min, limits.linear_max
        )));
    }
    if limits.has_angular_min && limits.has_angular_max && limits.angular_min > limits.angular_max {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_JOINTS_SET_LIMITS}: angularMin {} exceeds angularMax {}",
            limits.angular_min, limits.angular_max
        )));
    }
    let updated = mutate_joint(
        files,
        owner,
        args.id,
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
        "Edit Joint",
        |joint| {
            joint.limits = limits.any().then_some(limits);
            Ok(())
        },
    )?;
    encode(&AssemblyJointResult {
        joint: joint_info(&updated),
    })
}

fn set_flip<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetJointFlipArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_SET_FLIP)?;
    let updated = mutate_joint(
        files,
        owner,
        args.id,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        "Edit Joint",
        |joint| {
            joint.flip = args.flip;
            Ok(())
        },
    )?;
    encode(&AssemblyJointResult {
        joint: joint_info(&updated),
    })
}

fn set_origin<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetJointOriginArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_SET_ORIGIN)?;
    if args.which != 1 && args.which != 2 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_JOINTS_SET_ORIGIN}: which must be 1 or 2, got {}",
            args.which
        )));
    }
    let mode = match args.mode.as_str() {
        "infer" => "",
        "offset" => "offset",
        "betweenTwoFaces" => "betweenTwoFaces",
        other => {
            return Err(Error(format!(
                "{METHOD_ASSEMBLY_JOINTS_SET_ORIGIN}: unknown origin mode {other:?}"
            )));
        }
    };
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Joint Origin", |snapshot, _| {
            let rows = snapshot.assembly.as_deref().ok_or_else(|| {
                Error(format!(
                    "{METHOD_ASSEMBLY_JOINTS_SET_ORIGIN}: document {owner} is not an assembly"
                ))
            })?;
            if mode == "betweenTwoFaces" {
                validate_geom_ref(rows, &args.face_a, METHOD_ASSEMBLY_JOINTS_SET_ORIGIN)?;
                validate_geom_ref(rows, &args.face_b, METHOD_ASSEMBLY_JOINTS_SET_ORIGIN)?;
            }
            let mut state = read_state(snapshot)?;
            let joint = state
                .joints
                .iter_mut()
                .find(|j| j.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_JOINTS_SET_ORIGIN}: no joint with id {}",
                        args.id
                    ))
                })?;
            if args.which == 1 {
                joint.origin_one_mode = mode.into();
                if mode == "offset" {
                    joint.origin_one_x_offset = args.x_offset;
                    joint.origin_one_y_offset = args.y_offset;
                } else {
                    joint.origin_one_x_offset = 0.0;
                    joint.origin_one_y_offset = 0.0;
                }
            } else {
                joint.origin_two_mode = mode.into();
                if mode == "offset" {
                    joint.origin_two_x_offset = args.x_offset;
                    joint.origin_two_y_offset = args.y_offset;
                } else {
                    joint.origin_two_x_offset = 0.0;
                    joint.origin_two_y_offset = 0.0;
                }
            }
            let out = joint.clone();
            write_state(snapshot, &state)?;
            Ok::<StoredJoint, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyJointResult {
        joint: joint_info(&updated),
    })
}

fn set_state<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetJointStateArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_JOINTS_SET_STATE)?;
    let updated = mutate_joint(
        files,
        owner,
        args.id,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
        "Edit Joint",
        |joint| {
            if let Some(gap) = args.gap {
                joint.gap = *gap;
            }
            if let Some(lin) = args.linear_position {
                joint.linear_position = *lin;
            }
            if let Some(ang) = args.angular_position {
                joint.angular_position = *ang;
            }
            if let Some(locked) = args.locked {
                joint.locked = *locked;
            }
            if let Some(protected) = args.protected {
                joint.protected = *protected;
            }
            Ok(())
        },
    )?;
    encode(&AssemblyJointResult {
        joint: joint_info(&updated),
    })
}

fn mutate_joint<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    id: u64,
    method: &str,
    label: &str,
    edit: impl FnOnce(&mut StoredJoint) -> Result<(), Error>,
) -> Result<StoredJoint, Error> {
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let joint = state
                .joints
                .iter_mut()
                .find(|j| j.id == id)
                .ok_or_else(|| Error(format!("{method}: no joint with id {id}")))?;
            edit(joint)?;
            let out = joint.clone();
            write_state(snapshot, &state)?;
            Ok::<StoredJoint, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))
}

fn joint_dof(joint: &StoredJoint) -> i64 {
    if joint.locked || joint.suppressed {
        return 0;
    }
    match joint.kind.as_str() {
        "rigid" => 0,
        "rotational" | "slider" => 1,
        "cylindrical" => 2,
        "planar" | "ball" => 3,
        _ => 0,
    }
}

fn joint_info(j: &StoredJoint) -> JointInfo {
    JointInfo {
        id: j.id,
        type_: j.kind.clone(),
        name: j.name.clone(),
        a: j.a.to_wire(),
        b: j.b.to_wire(),
        flip: j.flip,
        degrees_of_freedom: joint_dof(j),
        limits: j.limits.as_ref().map(|l| Box::new(l.to_wire())),
        health: j.health.clone(),
        suppressed: j.suppressed,
        gap: j.gap,
        linear_position: j.linear_position,
        angular_position: j.angular_position,
        locked: j.locked,
        protected: j.protected,
        origin_one_mode: j.origin_one_mode.clone(),
        origin_two_mode: j.origin_two_mode.clone(),
        origin_one_x_offset: j.origin_one_x_offset,
        origin_one_y_offset: j.origin_one_y_offset,
        origin_two_x_offset: j.origin_two_x_offset,
        origin_two_y_offset: j.origin_two_y_offset,
    }
}
