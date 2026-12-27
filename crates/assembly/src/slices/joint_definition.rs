// SPDX-License-Identifier: GPL-2.0-only
//! The definition of a joint beside its wire record: the vertices of its origins and the
//! directions that they turn to (#4378).

use super::{AssemblySources, RelationshipKey, RelationshipRequest};
use crate::{
    document::AssemblyDocument,
    positioning::{
        GeometrySource, JointModel, JointVariable, extras::JointExtras, joint_variables,
    },
};
use oblikovati_api::wire::JointInfo;
use oblikovati_foundation::DomainError;

/// Store the origin points and the alignment of a new joint. Geometry that is not on the component
/// of its origin is refused.
pub(super) fn store_frames(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<(), DomainError> {
    let RelationshipKey::Joint(id) = key else {
        return Ok(());
    };
    let (row, extras) = doc.mutate_wire_state(|state| {
        let extras = state.joint_extras.entry(id).or_default();
        extras.origin_points.clone_from(&request.joint_points);
        extras.alignment.clone_from(&request.joint_alignment);
        extras.inverted = request.joint_inverted;
        let extras = extras.clone();
        let row = state.joints.iter().find(|row| row.id == id).cloned();
        (row, extras)
    });
    let source = GeometrySource::new(doc, &sources.components);
    let checked = row.map(|row| JointModel::resolve(&source, &row, &extras));
    checked.transpose().map(drop)
}

/// Put the joint `new` in the place of the joint `id`, with its identity.
pub(super) fn take_joint_place(
    doc: &mut AssemblyDocument,
    id: u64,
    new: u64,
    request: &RelationshipRequest,
) {
    doc.mutate_wire_state(|state| {
        state.next_joint_id = new;
        let extras = state.joint_extras.remove(&new);
        let made = state.joints.pop();
        let old = state.joints.iter_mut().find(|row| row.id == id);
        let (Some(old), Some(mut made), Some(mut extras)) = (old, made, extras) else {
            return;
        };
        made.id = id;
        if request.name.trim().is_empty() && old.type_ == made.type_ {
            made.name.clone_from(&old.name);
        }
        made.protected = old.protected;
        keep_absent_positions(old, &mut made);
        if let Some(own) = state.joint_extras.get(&id) {
            (extras.sequence, extras.shown) = (own.sequence, own.shown);
            keep_origins((old, own), (&mut made, &mut extras));
        }
        *old = made;
        let _ = state.joint_extras.insert(id, extras);
    });
}

/// A motion that the new type does not have rests where it was, thus a joint that gets its first
/// type again has its position.
fn keep_absent_positions(old: &JointInfo, new: &mut JointInfo) {
    let present = joint_variables(&new.type_);
    if !present.contains(&JointVariable::Linear) {
        new.linear_position = old.linear_position;
    }
    if !present.contains(&JointVariable::Angular) {
        new.angular_position = old.angular_position;
    }
}

/// The window has no controls for the offsets of an origin, thus an edit must not lose them. An
/// origin on other geometry starts without offsets.
fn keep_origins(
    (old, own): (&JointInfo, &JointExtras),
    (new, extras): (&mut JointInfo, &mut JointExtras),
) {
    if old.a == new.a && extras.origin_points[0].is_none() {
        new.origin_one_mode.clone_from(&old.origin_one_mode);
        new.origin_one_x_offset = old.origin_one_x_offset;
        new.origin_one_y_offset = old.origin_one_y_offset;
        extras.origin_faces[0].clone_from(&own.origin_faces[0]);
    }
    if old.b == new.b && extras.origin_points[1].is_none() {
        new.origin_two_mode.clone_from(&old.origin_two_mode);
        new.origin_two_x_offset = old.origin_two_x_offset;
        new.origin_two_y_offset = old.origin_two_y_offset;
        extras.origin_faces[1].clone_from(&own.origin_faces[1]);
    }
}
