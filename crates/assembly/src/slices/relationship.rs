// SPDX-License-Identifier: GPL-2.0-only
//! Changes to one constraint or joint that the wire contract does not have: replace, suppress,
//! show its glyph, rename, and set its value (#4433).

use crate::{
    document::AssemblyDocument,
    positioning::{HEALTHY, JointVariable, bounds, collides_after},
    slices::{
        AssemblyCommandSlice, AssemblySources,
        joint_definition::{
            constraint_record, joint_record, store_frames, take_constraint_place, take_joint_place,
        },
        joint_motion::{drive_joint, guard_joint, move_joint},
        wire,
        wire::wire_err,
        wire_settle::Before,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde_json::Value;

const SUBJECT: &str = "relationship";

/// The identity of a constraint or a joint. The two kinds have separate numbers.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RelationshipKey {
    Constraint(u64),
    Joint(u64),
}

/// A constraint or a joint with the inputs that its wire record does not have.
#[derive(Clone, Debug, PartialEq)]
pub enum RelationshipRecord {
    Constraint {
        info: Box<AssemblyConstraintInfo>,
        /// The plane of a symmetry, or the reference vector of an angle.
        third: Option<ConstraintGeomRef>,
        shown: bool,
    },
    Joint {
        info: Box<JointInfo>,
        shown: bool,
        /// The vertex of each origin.
        points: [Option<ConstraintGeomRef>; 2],
        /// The geometry that each origin turns to.
        alignment: [Option<ConstraintGeomRef>; 2],
        /// The second component has a half turn about the axis of the joint.
        inverted: bool,
    },
}

/// A new relationship, or the new definition of a relationship.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelationshipRequest {
    /// The wire method that adds this kind of relationship, and its arguments.
    pub method: String,
    pub arguments: String,
    /// An empty name keeps the automatic one.
    pub name: String,
    pub suppressed: bool,
    /// A value that the arguments of the method cannot hold, such as the offset of a tangent.
    pub value: Option<f64>,
    pub limits: Option<ConstraintLimits>,
    pub joint_limits: Option<JointLimits>,
    /// Where the joint rests: the slide (cm) and the turn (rad).
    pub joint_position: Option<[f64; 2]>,
    /// The vertex where each origin of a joint is; the sides `a` and `b` give the directions there.
    pub joint_points: [Option<ConstraintGeomRef>; 2],
    /// The edge, axis, or face of the component that each origin turns to.
    pub joint_alignment: [Option<ConstraintGeomRef>; 2],
    /// Give the second component a half turn about the axis of the joint.
    pub joint_inverted: bool,
}

/// One change of the relationships of an assembly.
#[derive(Clone, Debug, PartialEq)]
pub enum RelationshipChange {
    Add(RelationshipRequest),
    /// The relationship keeps its identity and its place in the order.
    Replace(RelationshipKey, RelationshipRequest),
    Suppress(RelationshipKey, bool),
    /// Show or hide the glyph of the relationship in the view.
    Show(RelationshipKey, bool),
    Rename(RelationshipKey, String),
    /// The offset (cm), the angle (rad), or the ratio of a constraint; the gap (cm) of a joint.
    Value(RelationshipKey, f64),
    /// The gap (cm), the slide (cm), and the turn (rad) of a joint; none keeps the present one.
    Move(RelationshipKey, [Option<f64>; 3]),
    /// As `Move`, and a motion that stops past its limits has no limits after that.
    Drive(RelationshipKey, [Option<f64>; 3]),
    /// The lock and the protection of a joint; none keeps the present one.
    Guard(RelationshipKey, [Option<bool>; 2]),
    Delete(RelationshipKey),
}

impl RelationshipRecord {
    /// The identity of this relationship.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{RelationshipKey, RelationshipRecord};
    /// let info = Box::new(oblikovati_api::wire::JointInfo { id: 3, ..Default::default() });
    /// let record = RelationshipRecord::Joint {
    ///     info, shown: false, points: [None, None], alignment: [None, None], inverted: false,
    /// };
    /// assert_eq!(record.key(), RelationshipKey::Joint(3));
    /// ```
    pub fn key(&self) -> RelationshipKey {
        match self {
            Self::Constraint { info, .. } => RelationshipKey::Constraint(info.id),
            Self::Joint { info, .. } => RelationshipKey::Joint(info.id),
        }
    }

    /// True when the solver can hold this relationship together with the others.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::RelationshipRecord;
    /// let info = Box::new(oblikovati_api::wire::JointInfo { health: "sick".into(), ..Default::default() });
    /// let record = RelationshipRecord::Joint {
    ///     info, shown: false, points: [None, None], alignment: [None, None], inverted: false,
    /// };
    /// assert!(!record.is_healthy());
    /// ```
    pub fn is_healthy(&self) -> bool {
        match self {
            Self::Constraint { info, .. } => info.suppressed || info.health == HEALTHY,
            Self::Joint { info, .. } => info.suppressed || info.health == HEALTHY,
        }
    }
}

impl AssemblyDocument {
    /// The constraints and then the joints, each in the order of creation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::AssemblyDocument;
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(AssemblyDocument::new(id, "Top").relationship_records().is_empty());
    /// ```
    pub fn relationship_records(&self) -> Vec<RelationshipRecord> {
        let s = self.wire_state();
        let cs = s
            .constraints
            .iter()
            .map(|info| constraint_record(info, s.constraint_extras.get(&info.id)));
        let js = s
            .joints
            .iter()
            .map(|info| joint_record(info, s.joint_extras.get(&info.id)));
        cs.chain(js).collect()
    }
}

impl AssemblyCommandSlice {
    /// Change one relationship, and solve the assembly one time.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::*;
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let change = RelationshipChange::Delete(RelationshipKey::Joint(4));
    /// let sources = AssemblySources::default();
    /// assert!(AssemblyCommandSlice::change_relationship(&mut doc, &sources, &change).is_err());
    /// ```
    pub fn change_relationship(
        doc: &mut AssemblyDocument,
        sources: &AssemblySources,
        change: &RelationshipChange,
    ) -> Result<RelationshipKey, DomainError> {
        let mut before = Before::read(doc);
        let key = apply_relationship_change(doc, sources, change)?;
        before.placed = match (change, key) {
            (RelationshipChange::Add(_), RelationshipKey::Joint(id)) => Some(id),
            _ => None,
        };
        before.settle(doc, &sources.components)?;
        Ok(key)
    }

    /// True when a component that moved from `before` to `after` has a common volume with another
    /// component. Contact without a common volume is not a collision.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let sources = AssemblySources::default();
    /// assert!(!AssemblyCommandSlice::collides_after(&doc, &doc, &sources).unwrap());
    /// ```
    pub fn collides_after(
        before: &AssemblyDocument,
        after: &AssemblyDocument,
        sources: &AssemblySources,
    ) -> Result<bool, DomainError> {
        collides_after(before, after, &sources.components)
    }
}

fn refused(expected: impl std::fmt::Display) -> DomainError {
    wire_err(SUBJECT, expected)
}

fn missing(key: RelationshipKey) -> DomainError {
    refused(format!("a relationship of this assembly, got {key:?}"))
}

/// The wire command makes the record, thus a window and an add-in get the same relationship.
fn apply_relationship_change(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    change: &RelationshipChange,
) -> Result<RelationshipKey, DomainError> {
    match change {
        RelationshipChange::Add(r) => add(doc, sources, r),
        RelationshipChange::Replace(k, r) => replace(doc, sources, *k, r),
        RelationshipChange::Suppress(k, s) => suppress(doc, *k, *s),
        RelationshipChange::Show(k, s) => show(doc, *k, *s),
        RelationshipChange::Rename(k, n) => rename(doc, *k, n),
        RelationshipChange::Value(k, v) => set_value(doc, *k, *v),
        RelationshipChange::Move(k, m) => move_joint(doc, sources, *k, *m),
        RelationshipChange::Drive(k, m) => drive_joint(doc, sources, *k, *m),
        RelationshipChange::Guard(k, g) => guard_joint(doc, sources, *k, *g),
        RelationshipChange::Delete(k) => delete(doc, *k),
    }
}

fn add(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    request: &RelationshipRequest,
) -> Result<RelationshipKey, DomainError> {
    let reply = wire::apply_command(doc, sources, &request.method, &request.arguments)?;
    let key = created(&reply).ok_or_else(|| {
        refused(format!(
            "a method that adds a constraint or a joint, got {:?}",
            request.method
        ))
    })?;
    apply_added_settings(doc, sources, key, request)
}

fn apply_added_settings(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<RelationshipKey, DomainError> {
    if !request.name.trim().is_empty() {
        rename(doc, key, &request.name)?;
    }
    if let Some(value) = request.value {
        set_value(doc, key, value)?;
    }
    store_limits(doc, key, request)?;
    store_frames(doc, sources, key, request)?;
    store_position(doc, sources, key, request)?;
    suppress(doc, key, request.suppressed)
}

fn created(reply: &str) -> Option<RelationshipKey> {
    let reply: Value = serde_json::from_str(reply).ok()?;
    let id = |kind: &str| reply.get(kind)?.get("id")?.as_u64();
    let constraint = id("constraint").map(RelationshipKey::Constraint);
    constraint.or_else(|| id("joint").map(RelationshipKey::Joint))
}

fn store_limits(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<(), DomainError> {
    match key {
        RelationshipKey::Constraint(id) => {
            if let Some(limits) = request.limits.clone() {
                let args = SetConstraintLimitsArgs { id, limits };
                command(doc, METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS, &args)?;
            }
        }
        RelationshipKey::Joint(id) => {
            if let Some(limits) = &request.joint_limits {
                doc.mutate_wire_state(|s| set_joint_limits(s, id, limits));
            }
        }
    }
    Ok(())
}

fn set_joint_limits(
    state: &mut crate::document_ops::AssemblyWireState,
    id: u64,
    limits: &oblikovati_api::wire::JointLimits,
) {
    for row in state.joints.iter_mut().filter(|r| r.id == id) {
        row.limits = Some(Box::new(limits.clone()));
    }
}

fn store_position(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<(), DomainError> {
    let Some([linear, angular]) = request.joint_position else {
        return Ok(());
    };
    let linear = clamp_closed_limit(request.joint_limits.as_ref(), JointVariable::Linear, linear);
    let angular = clamp_closed_limit(
        request.joint_limits.as_ref(),
        JointVariable::Angular,
        angular,
    );
    move_joint(doc, sources, key, [None, Some(linear), Some(angular)]).map(drop)
}

fn clamp_closed_limit(
    limits: Option<&oblikovati_api::wire::JointLimits>,
    variable: JointVariable,
    value: f64,
) -> f64 {
    match limits.map(|limits| bounds(limits, variable)) {
        Some((Some(low), Some(high))) => value.clamp(low, high),
        _ => value,
    }
}

fn command(
    doc: &mut AssemblyDocument,
    method: &str,
    args: &impl serde::Serialize,
) -> Result<String, DomainError> {
    let json = wire::encode_json(args)?;
    wire::apply_command(doc, &AssemblySources::default(), method, &json)
}

/// Make the new definition as a new relationship, and put it in the place of the old one.
fn replace(
    doc: &mut AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<RelationshipKey, DomainError> {
    let name = match record(doc, key)? {
        RelationshipRecord::Constraint { info, .. } => info.name,
        RelationshipRecord::Joint { info, .. } => info.name,
    };
    if name.is_empty() || request.name.trim() != name {
        let made = add(doc, sources, request)?;
        return take_place(doc, key, made, request);
    }
    let mut unnamed = request.clone();
    unnamed.name.clear();
    replace(doc, sources, key, &unnamed)?;
    rename(doc, key, &name)
}

fn take_place(
    doc: &mut AssemblyDocument,
    old: RelationshipKey,
    made: RelationshipKey,
    request: &RelationshipRequest,
) -> Result<RelationshipKey, DomainError> {
    use RelationshipKey::{Constraint, Joint};
    match (old, made) {
        (Constraint(id), Constraint(new)) => take_constraint_place(doc, id, new, request),
        (Joint(id), Joint(new)) => take_joint_place(doc, id, new, request),
        _ => {
            let expected = format!("the same kind as {old:?}, got {made:?}");
            return Err(refused(expected));
        }
    }
    Ok(old)
}

fn record(doc: &AssemblyDocument, key: RelationshipKey) -> Result<RelationshipRecord, DomainError> {
    let mut records = doc.relationship_records().into_iter();
    records
        .find(|record| record.key() == key)
        .ok_or_else(|| missing(key))
}

fn suppress(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    suppressed: bool,
) -> Result<RelationshipKey, DomainError> {
    change_row(doc, key, |row| match row {
        Row::Constraint(row) => row.suppressed = suppressed,
        Row::Joint(row) => row.suppressed = suppressed,
    })
}

fn rename(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    name: &str,
) -> Result<RelationshipKey, DomainError> {
    let name = name.trim();
    let mut others = doc.relationship_records().into_iter();
    let is_used = others.any(|record| record.key() != key && record_name(&record) == name);
    if name.is_empty() || is_used {
        return Err(refused(format!(
            "a name that no other relationship has, got {name:?}"
        )));
    }
    change_row(doc, key, |row| match row {
        Row::Constraint(row) => row.name = name.into(),
        Row::Joint(row) => row.name = name.into(),
    })
}

fn record_name(record: &RelationshipRecord) -> &str {
    match record {
        RelationshipRecord::Constraint { info, .. } => &info.name,
        RelationshipRecord::Joint { info, .. } => &info.name,
    }
}

fn set_value(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    value: f64,
) -> Result<RelationshipKey, DomainError> {
    if !value.is_finite() {
        return Err(refused(format!("a finite value, got {value}")));
    }
    change_row(doc, key, |row| match row {
        Row::Constraint(row) => row.value = value,
        Row::Joint(row) => row.gap = value,
    })
}

enum Row<'a> {
    Constraint(&'a mut AssemblyConstraintInfo),
    Joint(&'a mut JointInfo),
}

fn change_row(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    change: impl Fn(Row<'_>),
) -> Result<RelationshipKey, DomainError> {
    let _ = record(doc, key)?;
    doc.mutate_wire_state(|state| match key {
        RelationshipKey::Constraint(id) => {
            let found = state.constraints.iter_mut().find(|row| row.id == id);
            found
                .into_iter()
                .for_each(|row| change(Row::Constraint(row)));
        }
        RelationshipKey::Joint(id) => {
            let found = state.joints.iter_mut().find(|row| row.id == id);
            found.into_iter().for_each(|row| change(Row::Joint(row)));
        }
    });
    Ok(key)
}

fn show(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
    shown: bool,
) -> Result<RelationshipKey, DomainError> {
    let _ = record(doc, key)?;
    doc.mutate_wire_state(|state| match key {
        RelationshipKey::Constraint(id) => {
            state.constraint_extras.entry(id).or_default().shown = shown;
        }
        RelationshipKey::Joint(id) => state.joint_extras.entry(id).or_default().shown = shown,
    });
    Ok(key)
}

fn delete(
    doc: &mut AssemblyDocument,
    key: RelationshipKey,
) -> Result<RelationshipKey, DomainError> {
    let done = match key {
        RelationshipKey::Constraint(id) => command(
            doc,
            METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
            &DeleteAssemblyConstraintArgs { id },
        ),
        RelationshipKey::Joint(id) => {
            command(doc, METHOD_ASSEMBLY_JOINTS_DELETE, &DeleteJointArgs { id })
        }
    };
    done.map(|_| key)
}
