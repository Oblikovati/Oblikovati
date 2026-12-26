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
        let has_relations =
            !doc.wire_state().constraints.is_empty() || !doc.wire_state().joints.is_empty();
        if !has_relations || self == Self::read(doc) {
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
            let mut rows = self.joints.iter();
            let old = rows.find(|row| row.id == new.id);
            // A new joint starts at zero, thus its first position is a motion too.
            let [turned, slid] =
                old.map_or([0.0; 2], |old| [old.angular_position, old.linear_position]);
            for (variable, from, value) in [
                (JointVariable::Angular, turned, new.angular_position),
                (JointVariable::Linear, slid, new.linear_position),
            ] {
                let pin = Pin {
                    joint: new.id,
                    variable,
                    value,
                };
                travels.extend((from != value).then_some(Travel { pin, from }));
            }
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
fn drop_orphans(doc: &mut AssemblyDocument) {
    let known: BTreeSet<u64> = doc.occurrences().iter().map(|row| row.session_id).collect();
    let is_known = |body: u64| body == 0 || known.contains(&body);
    let state = doc.wire_state();
    let thirds = state.constraint_extras.iter();
    let lost: BTreeSet<u64> = thirds
        .filter(|(_, extras)| {
            let third = extras.third.as_ref();
            third.is_some_and(|side| !is_known(side.occurrence))
        })
        .map(|(id, _)| *id)
        .collect();
    let keeps = |row: &AssemblyConstraintInfo| {
        is_known(row.a.occurrence) && is_known(row.b.occurrence) && !lost.contains(&row.id)
    };
    let joins = |row: &JointInfo| is_known(row.a.occurrence) && is_known(row.b.occurrence);
    if state.constraints.iter().all(keeps) && state.joints.iter().all(joins) {
        return;
    }
    doc.mutate_wire_state(|state| {
        state.constraints.retain(keeps);
        state.joints.retain(joins);
    });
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
    let state = doc.wire_state();
    let current = match kind {
        "constraint" => {
            let found = state.constraints.iter().find(|info| info.id == id);
            found.map(serde_json::to_value)
        }
        "joint" => {
            let found = state.joints.iter().find(|info| info.id == id);
            found.map(serde_json::to_value)
        }
        "occurrence" => match doc.find_occurrence(id) {
            Ok(found) => Some(serde_json::to_value(to_occurrence_info(found)?)),
            Err(_) => None,
        },
        _ => None,
    };
    if let Some(current) = current {
        *row = current.map_err(|cause| wire_err("reply", cause))?;
    }
    Ok(())
}
