// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly joints: add, delete, limits, flip, origin, and state (#4302, #4380).

use crate::{
    document::AssemblyDocument,
    document_ops::AssemblyWireState,
    eval::ComponentSnapshotRegistry,
    positioning::{
        GeometrySource, HEALTHY, JointModel, JointVariable, extras::JointExtras, joint_freedom,
        joint_variables,
    },
    slices::wire::{decode_json, encode_json, wire_err},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

type Reply = Result<String, DomainError>;

/// Dispatch the read-only list of joints.
pub(super) fn try_dispatch_query(doc: &AssemblyDocument, method: &str) -> Option<Reply> {
    (method == METHOD_ASSEMBLY_JOINTS_LIST).then(|| {
        encode_json(&AssemblyJointsResult {
            joints: Some(doc.wire_state().joints.clone()),
        })
    })
}

/// Dispatch mutating joint commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Option<Reply> {
    if let Some(kind) = add_joint_kind(method) {
        return Some(handle_add(doc, components, method, kind, json));
    }
    Some(match method {
        METHOD_ASSEMBLY_JOINTS_DELETE => handle_delete(doc, json),
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS => handle_limits(doc, components, json),
        METHOD_ASSEMBLY_JOINTS_SET_FLIP => handle_flip(doc, components, json),
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN => handle_origin(doc, components, json),
        METHOD_ASSEMBLY_JOINTS_SET_STATE => handle_state(doc, components, json),
        _ => return None,
    })
}

fn add_joint_kind(method: &str) -> Option<[&'static str; 2]> {
    Some(match method {
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID => ["rigid", "Rigid"],
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL => ["rotational", "Rotational"],
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER => ["slider", "Slider"],
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL => ["cylindrical", "Cylindrical"],
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR => ["planar", "Planar"],
        METHOD_ASSEMBLY_JOINTS_ADD_BALL => ["ball", "Ball"],
        _ => return None,
    })
}

fn handle_add(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    kind: [&str; 2],
    json: &str,
) -> Reply {
    let args: AddJointArgs = decode_json(method, json)?;
    finite(method, "gap", args.gap)?;
    let joint = new_joint(doc.wire_state(), kind, args);
    let extras = JointExtras {
        sequence: doc.wire_state().next_sequence,
        ..JointExtras::default()
    };
    JointModel::resolve(&GeometrySource::new(doc, components), &joint, &extras)?;
    store_joint(doc, joint.clone(), extras);
    encode_json(&AssemblyJointResult { joint })
}

fn store_joint(doc: &mut AssemblyDocument, joint: JointInfo, extras: JointExtras) {
    doc.mutate_wire_state(|state| {
        state.next_joint_id = joint.id.saturating_add(1);
        state.next_sequence = extras.sequence.saturating_add(1);
        state.joint_extras.insert(joint.id, extras);
        state.joints.push(joint);
    });
}

fn new_joint(
    state: &AssemblyWireState,
    [kind, prefix]: [&str; 2],
    args: AddJointArgs,
) -> JointInfo {
    let alike = state.joints.iter().filter(|row| row.type_ == kind);
    JointInfo {
        id: state.next_joint_id,
        type_: kind.into(),
        name: format!("{prefix}:{}", alike.count() + 1),
        a: args.a,
        b: args.b,
        flip: args.flip,
        degrees_of_freedom: joint_freedom(kind),
        health: HEALTHY.into(),
        gap: args.gap,
        ..JointInfo::default()
    }
}

fn finite(method: &str, name: &str, value: f64) -> Result<f64, DomainError> {
    if value.is_finite() {
        return Ok(value);
    }
    Err(wire_err(method, format!("finite {name}, got {value}")))
}

fn find(doc: &AssemblyDocument, id: u64, method: &str) -> Result<JointInfo, DomainError> {
    let mut rows = doc.wire_state().joints.iter();
    rows.find(|row| row.id == id)
        .cloned()
        .ok_or_else(|| wire_err(method, format!("existing joint id, got {id}")))
}

/// Change one joint. The change is stored only when the geometry of the joint still exists.
fn edit(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    (id, method): (u64, &str),
    change: impl FnOnce(&mut JointInfo, &mut JointExtras) -> Result<(), DomainError>,
) -> Reply {
    let mut joint = find(doc, id, method)?;
    let extras = doc.wire_state().joint_extras.get(&id);
    let mut extras = extras.cloned().unwrap_or_default();
    change(&mut joint, &mut extras)?;
    let _ = JointModel::resolve(&GeometrySource::new(doc, components), &joint, &extras)?;
    doc.mutate_wire_state(|state| {
        let rows = state.joints.iter_mut().filter(|row| row.id == id);
        rows.for_each(|row| *row = joint.clone());
        let _ = state.joint_extras.insert(id, extras);
    });
    encode_json(&AssemblyJointResult { joint })
}

fn handle_delete(doc: &mut AssemblyDocument, json: &str) -> Reply {
    let args: DeleteJointArgs = decode_json(METHOD_ASSEMBLY_JOINTS_DELETE, json)?;
    let _ = find(doc, args.id, METHOD_ASSEMBLY_JOINTS_DELETE)?;
    let left = doc.mutate_wire_state(|state| {
        state.joints.retain(|row| row.id != args.id);
        let _ = state.joint_extras.remove(&args.id);
        state.joints.clone()
    });
    encode_json(&AssemblyJointsResult { joints: Some(left) })
}

fn handle_limits(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    json: &str,
) -> Reply {
    let args: SetJointLimitsArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_LIMITS, json)?;
    // The Limits tab permits a start after the end, thus the two limits have no order (#4378).
    let key = (args.id, METHOD_ASSEMBLY_JOINTS_SET_LIMITS);
    edit(doc, components, key, |joint, _| {
        joint.limits = Some(Box::new(args.limits));
        Ok(())
    })
}

fn handle_flip(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    json: &str,
) -> Reply {
    let args: SetJointFlipArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_FLIP, json)?;
    let key = (args.id, METHOD_ASSEMBLY_JOINTS_SET_FLIP);
    edit(doc, components, key, |joint, _| {
        joint.flip = args.flip;
        Ok(())
    })
}

fn handle_state(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    json: &str,
) -> Reply {
    let args: SetJointStateArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_STATE, json)?;
    let key = (args.id, METHOD_ASSEMBLY_JOINTS_SET_STATE);
    edit(doc, components, key, |joint, extras| {
        apply_state(joint, extras, &args)
    })
}

fn apply_state(
    joint: &mut JointInfo,
    extras: &mut JointExtras,
    args: &SetJointStateArgs,
) -> Result<(), DomainError> {
    if let Some(gap) = args.gap.as_deref() {
        joint.gap = finite(METHOD_ASSEMBLY_JOINTS_SET_STATE, "gap", *gap)?;
    }
    if let Some(at) = args.linear_position.as_deref() {
        joint.linear_position = settable(joint, JointVariable::Linear, *at)?;
    }
    if let Some(at) = args.angular_position.as_deref() {
        joint.angular_position = settable(joint, JointVariable::Angular, *at)?;
    }
    if let Some(protected) = args.protected.as_deref() {
        joint.protected = *protected;
    }
    apply_lock(joint, extras, args);
    Ok(())
}

/// A locked joint goes to a position that the user asks for, and is then locked there.
fn apply_lock(joint: &mut JointInfo, extras: &mut JointExtras, args: &SetJointStateArgs) {
    if let Some(locked) = args.locked.as_deref() {
        joint.locked = *locked;
    }
    let moves = [&args.gap, &args.linear_position, &args.angular_position];
    if !joint.locked || moves.iter().any(|value| value.is_some()) {
        extras.locked = None;
    }
    let free = joint_freedom(&joint.type_);
    joint.degrees_of_freedom = if joint.locked { 0 } else { free };
}

/// A joint without the motion stays at zero in it, thus only zero is a true position there.
fn settable(joint: &JointInfo, variable: JointVariable, value: f64) -> Result<f64, DomainError> {
    let has_motion = joint_variables(&joint.type_).contains(&variable);
    if value.is_finite() && (has_motion || value == 0.0) {
        return Ok(value);
    }
    let detail = format!(
        "a finite {variable:?} position on a joint with this motion, got {value} for {:?} ({})",
        joint.name, joint.type_
    );
    Err(wire_err(METHOD_ASSEMBLY_JOINTS_SET_STATE, detail))
}

fn handle_origin(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    json: &str,
) -> Reply {
    let method = METHOD_ASSEMBLY_JOINTS_SET_ORIGIN;
    let args: SetJointOriginArgs = decode_json(method, json)?;
    let is_second = is_second_side(args.which)?;
    let mode = origin_mode(&args.mode)?;
    let offsets = origin_offsets(mode, &args)?;
    edit(doc, components, (args.id, method), |joint, extras| {
        let faces = (mode == "betweenTwoFaces").then_some([args.face_a, args.face_b]);
        extras.origin_faces[usize::from(is_second)] = faces;
        // The mode gives the point now, and not the vertex of the window.
        extras.origin_points[usize::from(is_second)] = None;
        store_origin(joint, is_second, mode, offsets);
        Ok(())
    })
}

fn is_second_side(which: i64) -> Result<bool, DomainError> {
    match which {
        1 | 2 => Ok(which == 2),
        other => Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("which in {{1, 2}}, got {other}"),
        )),
    }
}

/// Only an offset origin has distances. The other modes ignore the values of the request.
fn origin_offsets(mode: &str, args: &SetJointOriginArgs) -> Result<[f64; 2], DomainError> {
    if mode != "offset" {
        return Ok([0.0; 2]);
    }
    let checked = |name, value| finite(METHOD_ASSEMBLY_JOINTS_SET_ORIGIN, name, value);
    Ok([
        checked("xOffset", args.x_offset)?,
        checked("yOffset", args.y_offset)?,
    ])
}

fn origin_mode(raw: &str) -> Result<&'static str, DomainError> {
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

fn store_origin(joint: &mut JointInfo, is_second: bool, mode: &str, [x, y]: [f64; 2]) {
    if is_second {
        joint.origin_two_mode = mode.into();
        joint.origin_two_x_offset = x;
        joint.origin_two_y_offset = y;
    } else {
        joint.origin_one_mode = mode.into();
        joint.origin_one_x_offset = x;
        joint.origin_one_y_offset = y;
    }
}
