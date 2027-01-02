// SPDX-License-Identifier: GPL-2.0-only
//! The motion of a joint. An accepted drive can stop past its limits, and the joint loses them
//! (#4378).

use super::{AssemblyCommandSlice, AssemblySources, RelationshipKey, wire};
use crate::{
    document::AssemblyDocument,
    positioning::{JointVariable, bounds, contact_stops, joint_frame},
    tolerances::LIMIT_TOL,
};
use oblikovati_api::wire::{
    JointInfo, JointLimits, METHOD_ASSEMBLY_JOINTS_SET_STATE, SetJointStateArgs,
};
use oblikovati_foundation::DomainError;

impl AssemblyCommandSlice {
    /// True when the contact solver is on, and the motion from `before` to `after` puts two
    /// members of a contact set into each other (#4391).
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(!AssemblyCommandSlice::contact_stops(&doc, &doc, &sources).unwrap());
    /// ```
    pub fn contact_stops(
        before: &AssemblyDocument,
        after: &AssemblyDocument,
        sources: &AssemblySources,
    ) -> Result<bool, DomainError> {
        contact_stops(before, after, &sources.components)
    }

    /// The place (cm) of the first origin of a joint, the axis of its motions, and the direction
    /// where its turn is zero. None when the assembly does not have the joint or its geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::joint_frame(&doc, &sources, 1).is_none());
    /// ```
    pub fn joint_frame(
        doc: &AssemblyDocument,
        sources: &AssemblySources,
        joint: u64,
    ) -> Option<[[f64; 3]; 3]> {
        joint_frame(doc, &sources.components, joint)
    }
}

/// The wire command knows which motions the joint has.
pub(super) fn move_joint(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    [gap, linear, angular]: [Option<f64>; 3],
) -> Result<RelationshipKey, DomainError> {
    let state = SetJointStateArgs {
        gap: gap.map(Box::new),
        linear_position: linear.map(Box::new),
        angular_position: angular.map(Box::new),
        ..SetJointStateArgs::default()
    };
    set_state(doc, sources, key, state)
}

/// Change the lock and the protection of a joint.
pub(super) fn guard_joint(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    [locked, protected]: [Option<bool>; 2],
) -> Result<RelationshipKey, DomainError> {
    let state = SetJointStateArgs {
        locked: locked.map(Box::new),
        protected: protected.map(Box::new),
        ..SetJointStateArgs::default()
    };
    set_state(doc, sources, key, state)
}

fn set_state(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    state: SetJointStateArgs,
) -> Result<RelationshipKey, DomainError> {
    let RelationshipKey::Joint(id) = key else {
        let expected = format!("a joint, got {key:?}");
        return Err(wire::wire_err("relationship", expected));
    };
    let json = wire::encode_json(&SetJointStateArgs { id, ..state })?;
    let _ = wire::apply_command(doc, sources, METHOD_ASSEMBLY_JOINTS_SET_STATE, &json)?;
    Ok(key)
}

/// Move the joint, and remove the limits of each motion that has its position outside them.
pub(super) fn drive_joint(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    motion: [Option<f64>; 3],
) -> Result<RelationshipKey, DomainError> {
    let key = move_joint(doc, sources, key, motion)?;
    doc.mutate_wire_state(|state| {
        let mut rows = state.joints.iter_mut();
        if let Some(row) = rows.find(|row| RelationshipKey::Joint(row.id) == key) {
            release(row);
        }
    });
    Ok(key)
}

fn release(row: &mut JointInfo) {
    let (slide, turn) = (row.linear_position, row.angular_position);
    let Some(limits) = row.limits.as_deref_mut() else {
        return;
    };
    if is_past(limits, JointVariable::Linear, slide) {
        (limits.has_linear_min, limits.linear_min) = (false, 0.0);
        (limits.has_linear_max, limits.linear_max) = (false, 0.0);
    }
    if is_past(limits, JointVariable::Angular, turn) {
        (limits.has_angular_min, limits.angular_min) = (false, 0.0);
        (limits.has_angular_max, limits.angular_max) = (false, 0.0);
    }
}

fn is_past(limits: &JointLimits, variable: JointVariable, position: f64) -> bool {
    let (low, high) = bounds(limits, variable);
    low.is_some_and(|low| position < low - LIMIT_TOL)
        || high.is_some_and(|high| position > high + LIMIT_TOL)
}

/// When an edit moves a joint's angular position outside already-active closed angular limits,
/// clamping the turn back to its limit also resets an unbounded-below linear position to 0.
pub(super) fn adjust_replaced_joint_request(
    old: &super::relationship::RelationshipRecord,
    request: &super::relationship::RelationshipRequest,
) -> super::relationship::RelationshipRequest {
    let mut next = request.clone();
    if !had_closed_angular_limits(old) {
        return next;
    }
    let Some([_, angular]) = next.joint_position else {
        return next;
    };
    let lim = next.joint_limits.as_ref();
    let clamped = clamped_angular(lim, angular);
    if clamped != angular && lim.is_some_and(|l| !l.has_linear_min) {
        next.joint_position = Some([0.0, clamped]);
    }
    next
}

fn clamped_angular(limits: Option<&JointLimits>, angular: f64) -> f64 {
    match limits.map(|l| bounds(l, JointVariable::Angular)) {
        Some((Some(low), Some(high))) => angular.clamp(low, high),
        _ => angular,
    }
}

fn had_closed_angular_limits(old: &super::relationship::RelationshipRecord) -> bool {
    let super::relationship::RelationshipRecord::Joint { info, .. } = old else {
        return false;
    };
    info.limits
        .as_deref()
        .is_some_and(|lim| lim.has_angular_min && lim.has_angular_max)
}
