// SPDX-License-Identifier: GPL-2.0-only
//! Solve the assembly after each command that changes a relationship or a component (#4380).

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    eval::ComponentSnapshotRegistry,
    positioning::{
        Change, JointVariable, Pin, Travel, bounds,
        extras::{ConstraintExtras, JointExtras},
        joint_variables, settle,
    },
    slices::wire::{encode_json, to_occurrence_info, wire_err},
};
use oblikovati_api::wire::{AssemblyConstraintInfo, JointInfo};
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The state that the solver reads, before a command.
#[derive(Clone, PartialEq)]
pub(super) struct Before {
    constraints: Vec<AssemblyConstraintInfo>,
    constraint_extras: BTreeMap<u64, ConstraintExtras>,
    joints: Vec<JointInfo>,
    joint_extras: BTreeMap<u64, JointExtras>,
    occurrences: Vec<AssemblyOccurrenceRecipe>,
    /// The joint that a window made after this state.
    pub(super) placed: Option<u64>,
}

impl Before {
    pub(super) fn read(doc: &AssemblyDocument) -> Self {
        let state = doc.wire_state();
        Self {
            constraints: state.constraints.clone(),
            constraint_extras: state.constraint_extras.clone(),
            joints: state.joints.clone(),
            joint_extras: state.joint_extras.clone(),
            occurrences: doc.occurrences().to_vec(),
            placed: None,
        }
    }

    /// Solve when the command changed an input of the solver, and put the solved rows in the reply.
    pub(super) fn settle_changes(
        self,
        doc: &mut AssemblyDocument,
        components: &ComponentSnapshotRegistry,
        reply: String,
    ) -> Result<String, DomainError> {
        if !self.settle(doc, components)? {
            return Ok(reply);
        }
        refreshed(doc, reply)
    }

    /// Solve when the solver has another input than before the command; tells if it did.
    pub(super) fn settle(
        self,
        doc: &mut AssemblyDocument,
        components: &ComponentSnapshotRegistry,
    ) -> Result<bool, DomainError> {
        if !doc.has_live_relationships() || self == Self::read(doc) {
            return Ok(false);
        }
        drop_orphans(doc);
        let change = Change {
            travels: self.travels(doc),
            limited: self.limited(doc),
            oriented: self.oriented(doc),
            placed: self.placed,
            moved: self.moved(doc),
        };
        settle(doc, components, &change)?;
        Ok(true)
    }

    /// The joint positions that the command set.
    fn travels(&self, doc: &AssemblyDocument) -> Vec<Travel> {
        let mut travels = Vec::new();
        for new in &doc.wire_state().joints {
            let old = self.joints.iter().find(|row| row.id == new.id);
            let [turned, slid] = old.map_or([0.0; 2], |o| [o.angular_position, o.linear_position]);
            push_travel(
                &mut travels,
                new.id,
                JointVariable::Angular,
                (turned, new.angular_position),
            );
            push_travel(
                &mut travels,
                new.id,
                JointVariable::Linear,
                (slid, new.linear_position),
            );
        }
        travels
    }

    /// The joint motions whose limits the command changed; a new joint has new limits.
    fn limited(&self, doc: &AssemblyDocument) -> Vec<(u64, JointVariable)> {
        let of = |row: &JointInfo, variable| row.limits.as_deref().map(|it| bounds(it, variable));
        let mut limited = Vec::new();
        for new in &doc.wire_state().joints {
            let old = self.joints.iter().find(|row| row.id == new.id);
            let is_new = |variable: &JointVariable| {
                let before = old.map(|old| of(old, *variable));
                before != Some(of(new, *variable))
            };
            let variables = joint_variables(&new.type_).iter().copied();
            limited.extend(variables.filter(is_new).map(|variable| (new.id, variable)));
        }
        limited
    }

    /// The joints that the command turned over. A new joint makes the least motion, but not when it
    /// starts with an orientation that the user chose.
    fn oriented(&self, doc: &AssemblyDocument) -> Vec<u64> {
        let turn = |row: &JointInfo, extras: Option<&JointExtras>| {
            let extras = extras.cloned().unwrap_or_default();
            (row.flip, extras.inverted, extras.alignment)
        };
        let state = doc.wire_state();
        let is_turned = |new: &&JointInfo| {
            let old = self.joints.iter().find(|old| old.id == new.id);
            let before = old.map(|old| turn(old, self.joint_extras.get(&old.id)));
            turn(new, state.joint_extras.get(&new.id)) != before.unwrap_or_default()
        };
        let turned = state.joints.iter().filter(is_turned);
        turned.map(|row| row.id).collect()
    }

    /// The component that the command moved, when it is only one.
    fn moved(&self, doc: &AssemblyDocument) -> Option<u64> {
        let mut moved = doc.occurrences().iter().filter(|new| {
            let mut rows = self.occurrences.iter();
            let old = rows.find(|old| old.session_id == new.session_id);
            old.is_some_and(|old| old.transform != new.transform)
        });
        let first = moved.next()?;
        moved.next().is_none().then_some(first.session_id)
    }
}

/// A relationship goes away together with one of its components.
fn push_travel(
    travels: &mut Vec<Travel>,
    joint: u64,
    variable: JointVariable,
    (from, value): (f64, f64),
) {
    if from != value {
        travels.push(Travel {
            pin: Pin {
                joint,
                variable,
                value,
            },
            from,
        });
    }
}

fn drop_orphans(doc: &mut AssemblyDocument) {
    let known: BTreeSet<u64> = doc.occurrences().iter().map(|r| r.session_id).collect();
    let ok = |body: u64| body == 0 || known.contains(&body);
    let state = doc.wire_state();
    let lost = lost_third_constraints(state, ok);
    let keeps = |r: &AssemblyConstraintInfo| {
        ok(r.a.occurrence) && ok(r.b.occurrence) && !lost.contains(&r.id)
    };
    let joins = |r: &JointInfo| ok(r.a.occurrence) && ok(r.b.occurrence);
    if !state.constraints.iter().all(keeps) || !state.joints.iter().all(joins) {
        doc.mutate_wire_state(|s| {
            s.constraints.retain(keeps);
            s.joints.retain(joins);
        });
    }
}

fn lost_third_constraints(
    state: &crate::document_ops::AssemblyWireState,
    ok: impl Fn(u64) -> bool,
) -> BTreeSet<u64> {
    state
        .constraint_extras
        .iter()
        .filter(|(_, e)| e.third.as_ref().is_some_and(|s| !ok(s.occurrence)))
        .map(|(&id, _)| id)
        .collect()
}

/// The command made its reply before the solve, thus its rows have the old placement and health.
fn refreshed(doc: &AssemblyDocument, reply: String) -> Result<String, DomainError> {
    let parsed = serde_json::from_str(&reply);
    let mut value: Value = parsed.map_err(|cause| wire_err("reply", cause))?;
    let Some(fields) = value.as_object_mut() else {
        return Ok(reply);
    };
    for (name, field) in fields {
        let kind = name.trim_end_matches('s');
        match field {
            Value::Array(rows) => {
                for row in rows {
                    refresh_row(doc, kind, row)?;
                }
            }
            row => refresh_row(doc, kind, row)?,
        }
    }
    encode_json(&value)
}

fn refresh_row(doc: &AssemblyDocument, kind: &str, row: &mut Value) -> Result<(), DomainError> {
    let Some(id) = row.get("id").and_then(Value::as_u64) else {
        return Ok(());
    };
    if let Some(current) = lookup_refreshed_row(doc, kind, id)? {
        *row = current.map_err(|cause| wire_err("reply", cause))?;
    }
    Ok(())
}

type JsonRow = Result<Value, serde_json::Error>;

fn lookup_refreshed_row(
    doc: &AssemblyDocument,
    kind: &str,
    id: u64,
) -> Result<Option<JsonRow>, DomainError> {
    let s = doc.wire_state();
    Ok(match kind {
        "constraint" => find_json(&s.constraints, |i| i.id == id),
        "joint" => find_json(&s.joints, |i| i.id == id),
        "occurrence" => refreshed_occurrence(doc, id)?,
        _ => None,
    })
}

fn find_json<T: serde::Serialize>(rows: &[T], pred: impl Fn(&T) -> bool) -> Option<JsonRow> {
    rows.iter().find(|r| pred(r)).map(serde_json::to_value)
}

fn refreshed_occurrence(
    doc: &AssemblyDocument,
    id: u64,
) -> Result<Option<Result<Value, serde_json::Error>>, DomainError> {
    let Ok(found) = doc.find_occurrence(id) else {
        return Ok(None);
    };
    Ok(Some(serde_json::to_value(to_occurrence_info(found)?)))
}
