// SPDX-License-Identifier: GPL-2.0-only
//! The definition of a joint beside its wire record: the vertices of its origins and the
//! directions that they turn to (#4378).

use super::{AssemblySources, RelationshipKey, RelationshipRecord, RelationshipRequest};
use crate::{
    document::AssemblyDocument,
    document_ops::AssemblyWireState,
    positioning::{
        GeometrySource, JointModel, JointVariable,
        extras::{ConstraintExtras, JointExtras},
        joint_variables,
    },
};
use oblikovati_api::wire::{AssemblyConstraintInfo, JointInfo};
use oblikovati_foundation::DomainError;

pub(super) fn show(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    shown: bool,
) -> Result<RelationshipKey, DomainError> {
    require_relationship(doc, key)?;
    doc.mutate_wire_state(|state| match key {
        RelationshipKey::Constraint(id) => {
            state.constraint_extras.entry(id).or_default().shown = shown;
        }
        RelationshipKey::Joint(id) => state.joint_extras.entry(id).or_default().shown = shown,
    });
    Ok(key)
}

pub(super) fn lock_rotation(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    locked: bool,
) -> Result<RelationshipKey, DomainError> {
    require_relationship(doc, key)?;
    let id = match key {
        RelationshipKey::Constraint(id) if is_insert_constraint(doc, id) => id,
        _ => {
            return Err(crate::slices::wire::wire_err(
                "relationship",
                "an Insert constraint for Lock Rotation",
            ));
        }
    };
    doc.mutate_wire_state(|s| s.constraint_extras.entry(id).or_default().lock_rotation = locked);
    Ok(key)
}

fn is_insert_constraint(doc: &AssemblyDocument, id: u64) -> bool {
    doc.relationship_records().iter().any(|record| {
        matches!(
            record,
            RelationshipRecord::Constraint { info, .. }
                if info.id == id && info.type_ == "insert"
        )
    })
}

fn require_relationship(doc: &AssemblyDocument, key: RelationshipKey) -> Result<(), DomainError> {
    if doc.relationship_records().iter().any(|r| r.key() == key) {
        return Ok(());
    }
    Err(crate::slices::wire::wire_err(
        "relationship",
        format!("a relationship of this assembly, got {key:?}"),
    ))
}

pub(super) fn constraint_record(
    info: &AssemblyConstraintInfo,
    extras: Option<&ConstraintExtras>,
) -> RelationshipRecord {
    RelationshipRecord::Constraint {
        info: Box::new(info.clone()),
        third: extras.and_then(|it| it.third.clone()),
        shown: extras.is_some_and(|it| it.shown),
        lock_rotation: extras.is_some_and(|it| it.lock_rotation),
    }
}

pub(super) fn joint_record(info: &JointInfo, extras: Option<&JointExtras>) -> RelationshipRecord {
    let e = extras.cloned().unwrap_or_default();
    RelationshipRecord::Joint {
        info: Box::new(info.clone()),
        shown: e.shown,
        points: e.origin_points,
        alignment: e.alignment,
        inverted: e.inverted,
    }
}

pub(super) fn take_constraint_place(
    doc: &mut AssemblyDocument,
    id: u64,
    new: u64,
    request: &RelationshipRequest,
) {
    doc.mutate_wire_state(|state| replace_constraint_entry(state, id, new, &request.name));
}

fn replace_constraint_entry(state: &mut AssemblyWireState, id: u64, new: u64, name: &str) {
    state.next_constraint_id = new;
    let (extras, made) = (
        state.constraint_extras.remove(&new),
        state.constraints.pop(),
    );
    let old = state.constraints.iter_mut().find(|r| r.id == id);
    let (Some(old), Some(mut made), Some(mut extras)) = (old, made, extras) else {
        return;
    };
    made.id = id;
    if name.trim().is_empty() && old.type_ == made.type_ {
        made.name.clone_from(&old.name);
    }
    let is_insert = made.type_ == "insert";
    *old = made;
    keep_constraint_extras(state.constraint_extras.get(&id), &mut extras, is_insert);
    state.constraint_extras.insert(id, extras);
}

fn keep_constraint_extras(
    own: Option<&ConstraintExtras>,
    extras: &mut ConstraintExtras,
    is_insert: bool,
) {
    if let Some(own) = own {
        extras.sequence = own.sequence;
        extras.shown = own.shown;
        extras.lock_rotation = own.lock_rotation && is_insert;
    }
}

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
    let (row, extras) = doc.mutate_wire_state(|s| save_joint_frame_extras(s, id, request));
    let source = GeometrySource::new(doc, &sources.components);
    row.map(|row| JointModel::resolve(&source, &row, &extras))
        .transpose()
        .map(drop)
}

fn save_joint_frame_extras(
    state: &mut crate::document_ops::AssemblyWireState,
    id: u64,
    request: &RelationshipRequest,
) -> (
    Option<oblikovati_api::wire::JointInfo>,
    crate::positioning::extras::JointExtras,
) {
    let extras = state.joint_extras.entry(id).or_default();
    extras.origin_points.clone_from(&request.joint_points);
    extras.alignment.clone_from(&request.joint_alignment);
    extras.inverted = request.joint_inverted;
    let row = state.joints.iter().find(|r| r.id == id).cloned();
    (row, extras.clone())
}

/// Put the joint `new` in the place of the joint `id`, with its identity.
pub(super) fn take_joint_place(
    doc: &mut AssemblyDocument,
    id: u64,
    new: u64,
    request: &RelationshipRequest,
) {
    doc.mutate_wire_state(|state| replace_joint_entry(state, id, new, &request.name));
}

fn replace_joint_entry(
    state: &mut crate::document_ops::AssemblyWireState,
    id: u64,
    new: u64,
    requested_name: &str,
) {
    state.next_joint_id = new;
    let (extras, made) = (state.joint_extras.remove(&new), state.joints.pop());
    let old = state.joints.iter_mut().find(|row| row.id == id);
    let (Some(old), Some(mut made), Some(mut extras)) = (old, made, extras) else {
        return;
    };
    preserve_joint_fields(old, &mut made, id, requested_name);
    if let Some(own) = state.joint_extras.get(&id) {
        (extras.sequence, extras.shown) = (own.sequence, own.shown);
        keep_origins((old, own), (&mut made, &mut extras));
    }
    *old = made;
    state.joint_extras.insert(id, extras);
}

fn preserve_joint_fields(
    old: &oblikovati_api::wire::JointInfo,
    made: &mut oblikovati_api::wire::JointInfo,
    id: u64,
    requested_name: &str,
) {
    made.id = id;
    if requested_name.trim().is_empty() && old.type_ == made.type_ {
        made.name.clone_from(&old.name);
    }
    made.protected = old.protected;
    keep_absent_positions(old, made);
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
