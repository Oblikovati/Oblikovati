// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly joints: add, delete, limits, flip, origin, and state (#4302, #4380).

use crate::{
    document::AssemblyDocument,
    eval::ComponentSnapshotRegistry,
    positioning::{
        HEALTHY, JointModel, JointVariable, extras::JointExtras, joint_freedom, joint_variables,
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
    let kind = match method {
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID => ["rigid", "Rigid"],
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL => ["rotational", "Rotational"],
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER => ["slider", "Slider"],
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL => ["cylindrical", "Cylindrical"],
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR => ["planar", "Planar"],
        METHOD_ASSEMBLY_JOINTS_ADD_BALL => ["ball", "Ball"],
        METHOD_ASSEMBLY_JOINTS_DELETE => return Some(handle_delete(doc, json)),
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS => return Some(handle_limits(doc, components, json)),
        METHOD_ASSEMBLY_JOINTS_SET_FLIP => return Some(handle_flip(doc, components, json)),
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN => return Some(handle_origin(doc, components, json)),
        METHOD_ASSEMBLY_JOINTS_SET_STATE => return Some(handle_state(doc, components, json)),
        _ => return None,
    };
    Some(handle_add(doc, components, method, kind, json))
}

fn handle_add(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    [kind, prefix]: [&str; 2],
    json: &str,
) -> Reply {
    let args: AddJointArgs = decode_json(method, json)?;
    let state = doc.wire_state();
    let alike = state.joints.iter().filter(|row| row.type_ == kind);
    let joint = JointInfo {
        id: state.next_joint_id,
        type_: kind.into(),
        name: format!("{prefix}:{}", alike.count() + 1),
        a: args.a,
        b: args.b,
        flip: args.flip,
        degrees_of_freedom: joint_freedom(kind),
        health: HEALTHY.into(),
        gap: finite(method, "gap", args.gap)?,
        ..JointInfo::default()
    };
    let extras = JointExtras {
        sequence: state.next_sequence,
        ..JointExtras::default()
    };
    let _ = JointModel::resolve(doc, components, &joint, &extras)?;
    doc.mutate_wire_state(|state| {
        state.next_joint_id = joint.id.saturating_add(1);
        state.next_sequence = extras.sequence.saturating_add(1);
        let _ = state.joint_extras.insert(joint.id, extras);
        state.joints.push(joint.clone());
    });
    encode_json(&AssemblyJointResult { joint })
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
    let _ = JointModel::resolve(doc, components, &joint, &extras)?;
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
    let method = METHOD_ASSEMBLY_JOINTS_SET_STATE;
    if let Some(gap) = args.gap.as_deref() {
        joint.gap = finite(method, "gap", *gap)?;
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
    if let Some(locked) = args.locked.as_deref() {
        joint.locked = *locked;
    }
    // A locked joint goes to a position that the user asks for, and is then locked there.
    let moves = [&args.gap, &args.linear_position, &args.angular_position];
    if !joint.locked || moves.iter().any(|value| value.is_some()) {
        extras.locked = None;
    }
    let free = joint_freedom(&joint.type_);
    joint.degrees_of_freedom = if joint.locked { 0 } else { free };
    Ok(())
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
    if args.which != 1 && args.which != 2 {
        return Err(wire_err(
            method,
            format!("which in {{1, 2}}, got {}", args.which),
        ));
    }
    let mode = origin_mode(&args.mode)?;
    let offsets = match mode {
        "offset" => [
            finite(method, "xOffset", args.x_offset)?,
            finite(method, "yOffset", args.y_offset)?,
        ],
        _ => [0.0; 2],
    };
    edit(doc, components, (args.id, method), |joint, extras| {
        let faces = (mode == "betweenTwoFaces").then_some([args.face_a, args.face_b]);
        extras.origin_faces[usize::from(args.which == 2)] = faces;
        // The mode gives the point now, and not the vertex of the window.
        extras.origin_points[usize::from(args.which == 2)] = None;
        store_origin(joint, args.which == 2, mode, offsets);
        Ok(())
    })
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
