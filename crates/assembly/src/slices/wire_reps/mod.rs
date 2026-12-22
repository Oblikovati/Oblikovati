// SPDX-License-Identifier: GPL-2.0-only
//! Canonical Assembly Bounded-Context wire handlers for `designReps.*`,
//! `positionalReps.*`, `lodReps.*`, `contactSets.*`, `contactSolver.*`,
//! and `dsJoints.*` (#4308).

mod contact_ds;
mod reps;
mod reps_pos_lod;
mod state;

pub(crate) use state::AssemblyRepsState;

use crate::{assembly::AssemblyOccurrenceRecipe, document::AssemblyDocument};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};

/// All 7 `designReps.*` wire methods.
pub(crate) const DESIGN_REP_METHODS: [&str; 7] = [
    METHOD_DESIGN_REPS_ACTIVATE,
    METHOD_DESIGN_REPS_ADD_SECTION,
    METHOD_DESIGN_REPS_CAPTURE,
    METHOD_DESIGN_REPS_DELETE,
    METHOD_DESIGN_REPS_LIST,
    METHOD_DESIGN_REPS_SET_APPEARANCE,
    METHOD_DESIGN_REPS_SET_VISIBILITY,
];

/// All 6 `positionalReps.*` wire methods.
pub(crate) const POSITIONAL_REP_METHODS: [&str; 6] = [
    METHOD_POSITIONAL_REPS_ACTIVATE,
    METHOD_POSITIONAL_REPS_CAPTURE,
    METHOD_POSITIONAL_REPS_DELETE,
    METHOD_POSITIONAL_REPS_LIST,
    METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
    METHOD_POSITIONAL_REPS_SET_OVERRIDE,
];

/// All 5 `lodReps.*` wire methods.
pub(crate) const LOD_REP_METHODS: [&str; 5] = [
    METHOD_LOD_REPS_ACTIVATE,
    METHOD_LOD_REPS_CAPTURE,
    METHOD_LOD_REPS_DELETE,
    METHOD_LOD_REPS_LIST,
    METHOD_LOD_REPS_SET_SUPPRESSED,
];

/// All 5 `contactSets.*` wire methods.
pub(crate) const CONTACT_SET_METHODS: [&str; 5] = [
    METHOD_CONTACT_SETS_ADD_MEMBER,
    METHOD_CONTACT_SETS_CREATE,
    METHOD_CONTACT_SETS_DELETE,
    METHOD_CONTACT_SETS_LIST,
    METHOD_CONTACT_SETS_REMOVE_MEMBER,
];

/// All 2 `contactSolver.*` wire methods.
pub(crate) const CONTACT_SOLVER_METHODS: [&str; 2] = [
    METHOD_CONTACT_SOLVER_SET_ENABLED,
    METHOD_CONTACT_SOLVER_STATUS,
];

/// All 4 `dsJoints.*` wire methods.
pub(crate) const DS_JOINT_METHODS: [&str; 4] = [
    METHOD_DS_JOINTS_ADD,
    METHOD_DS_JOINTS_DELETE,
    METHOD_DS_JOINTS_LIST,
    METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
];

/// Read-only view of assembly state for query handlers.
pub(super) struct RepsReadContext<'a> {
    pub state: &'a AssemblyRepsState,
    pub occurrences: &'a [AssemblyOccurrenceRecipe],
    pub joints: &'a [(u64, String, u64, f64, f64)],
}

/// Mutable view of assembly state for command handlers.
pub(super) struct RepsMutContext<'a> {
    pub state: &'a mut AssemblyRepsState,
    pub occurrences: &'a mut [AssemblyOccurrenceRecipe],
    pub constraints: &'a mut [(u64, f64)],
    pub joints: &'a mut [(u64, String, u64, f64, f64)],
}

/// Return the transaction label for a mutating reps method, or `None` for read-only queries.
pub(crate) fn tx_label(method: &str) -> Option<&'static str> {
    match method {
        METHOD_DESIGN_REPS_LIST
        | METHOD_POSITIONAL_REPS_LIST
        | METHOD_LOD_REPS_LIST
        | METHOD_CONTACT_SETS_LIST
        | METHOD_CONTACT_SOLVER_STATUS
        | METHOD_DS_JOINTS_LIST => None,
        METHOD_DESIGN_REPS_CAPTURE => Some("Capture Design View"),
        METHOD_DESIGN_REPS_ACTIVATE => Some("Activate Design View"),
        METHOD_DESIGN_REPS_DELETE => Some("Delete Design View"),
        METHOD_DESIGN_REPS_SET_VISIBILITY | METHOD_DESIGN_REPS_SET_APPEARANCE => {
            Some("Edit Design View")
        }
        METHOD_DESIGN_REPS_ADD_SECTION => Some("Add Section View"),
        METHOD_POSITIONAL_REPS_CAPTURE => Some("Capture Positional Rep"),
        METHOD_POSITIONAL_REPS_ACTIVATE => Some("Activate Positional Rep"),
        METHOD_POSITIONAL_REPS_DELETE => Some("Delete Positional Rep"),
        METHOD_POSITIONAL_REPS_SET_OVERRIDE | METHOD_POSITIONAL_REPS_SET_FLEXIBLE => {
            Some("Edit Positional Rep")
        }
        METHOD_LOD_REPS_CAPTURE => Some("Capture LOD Rep"),
        METHOD_LOD_REPS_ACTIVATE => Some("Activate LOD Rep"),
        METHOD_LOD_REPS_DELETE => Some("Delete LOD Rep"),
        METHOD_LOD_REPS_SET_SUPPRESSED => Some("Edit LOD Rep"),
        METHOD_CONTACT_SETS_CREATE => Some("Create Contact Set"),
        METHOD_CONTACT_SETS_DELETE => Some("Delete Contact Set"),
        METHOD_CONTACT_SETS_ADD_MEMBER | METHOD_CONTACT_SETS_REMOVE_MEMBER => {
            Some("Edit Contact Set")
        }
        METHOD_CONTACT_SOLVER_SET_ENABLED => Some("Set Contact Solver Enabled"),
        METHOD_DS_JOINTS_ADD => Some("Add DS Joint"),
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION => Some("Set DS Imposed Motion"),
        METHOD_DS_JOINTS_DELETE => Some("Delete DS Joint"),
        _ => None,
    }
}

/// Report whether `method` is owned by the representation, contact, and DS joint group.
pub(crate) fn handles(method: &str) -> bool {
    DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
        || CONTACT_SET_METHODS.contains(&method)
        || CONTACT_SOLVER_METHODS.contains(&method)
        || DS_JOINT_METHODS.contains(&method)
}

/// Dispatch a read-only reps query against an [`AssemblyDocument`].
pub(crate) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    if !handles(method) || tx_label(method).is_some() {
        return None;
    }
    let joints: Vec<(u64, String, u64, f64, f64)> = doc
        .wire_state()
        .joints
        .iter()
        .map(|j| {
            (
                j.id,
                j.type_.clone(),
                j.b.occurrence,
                j.linear_position,
                j.angular_position,
            )
        })
        .collect();
    let ctx = RepsReadContext {
        state: &doc.wire_state().reps,
        occurrences: doc.occurrences(),
        joints: &joints,
    };
    Some(dispatch_read(&ctx, method))
}

/// Dispatch any reps command (or read query) against a mutable [`AssemblyDocument`].
pub(crate) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    request_json: &str,
) -> Option<Result<String, DomainError>> {
    if !handles(method) {
        return None;
    }
    if tx_label(method).is_none() {
        return try_dispatch_query(doc, method);
    }
    Some(
        doc.mutate_reps_state(|state, occurrences, constraints, joints| {
            let mut ctx = RepsMutContext {
                state,
                occurrences,
                constraints,
                joints,
            };
            dispatch_mut(&mut ctx, method, request_json)
        }),
    )
}

fn dispatch_read(ctx: &RepsReadContext<'_>, method: &str) -> Result<String, DomainError> {
    match method {
        METHOD_DESIGN_REPS_LIST => reps::design_list(ctx),
        METHOD_POSITIONAL_REPS_LIST => reps_pos_lod::pos_list(ctx),
        METHOD_LOD_REPS_LIST => reps_pos_lod::lod_list(ctx),
        METHOD_CONTACT_SETS_LIST => contact_ds::contact_list(ctx),
        METHOD_CONTACT_SOLVER_STATUS => contact_ds::solver_status(ctx),
        METHOD_DS_JOINTS_LIST => contact_ds::ds_list(ctx),
        _ => Err(err(format!("unsupported read-only reps method {method:?}"))),
    }
}

fn dispatch_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
    {
        return reps::apply_mut(ctx, method, request_json);
    }
    contact_ds::apply_mut(ctx, method, request_json)
}

pub(super) fn decode<T: DeserializeOwned + Default>(
    method: &str,
    raw: &str,
) -> Result<T, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(T::default());
    }
    serde_json::from_str(trimmed).map_err(|e| err(format!("{method}: invalid JSON arguments: {e}")))
}

pub(super) fn encode<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| err(format!("encode reps reply: {e}")))
}

pub(super) fn err(msg: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: "assembly.reps".into(),
        expected: msg.into(),
    }
}
