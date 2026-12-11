// SPDX-License-Identifier: GPL-2.0-only
//! Canonical Assembly Bounded-Context wire handlers for `assemblyFeatures.*`, `designReps.*`,
//! `positionalReps.*`, `lodReps.*`, `contactSets.*`, `contactSolver.*`, `dsJoints.*`,
//! and `assemblyDrive.*` (#4308).

mod contact_ds_drive;
mod features;
mod features_edit;
mod reps;
mod reps_pos_lod;
mod state;

pub(crate) use state::AssemblyRepsState;

use crate::{assembly::AssemblyOccurrenceRecipe, document::AssemblyDocument};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};

/// All 14 `assemblyFeatures.*` wire methods.
pub(crate) const ASSEMBLY_FEATURE_METHODS: [&str; 14] = [
    METHOD_ASSEMBLY_FEATURES_ADD,
    METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
    METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
    METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
    METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
    METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
    METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    METHOD_ASSEMBLY_FEATURES_EDIT,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
    METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
];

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

/// The `assemblyDrive.*` wire method.
pub(crate) const ASSEMBLY_DRIVE_METHODS: [&str; 1] = [METHOD_ASSEMBLY_DRIVE_PREVIEW];

/// Read-only view of assembly state for query handlers.
pub(super) struct RepsReadContext<'a> {
    pub state: &'a AssemblyRepsState,
    pub occurrences: &'a [AssemblyOccurrenceRecipe],
    pub end_of_features: i64,
    pub joints: &'a [(u64, String, u64, f64, f64)],
}

/// Mutable view of assembly state for command handlers.
pub(super) struct RepsMutContext<'a> {
    pub state: &'a mut AssemblyRepsState,
    pub occurrences: &'a mut [AssemblyOccurrenceRecipe],
    pub end_of_features: i64,
    pub constraints: &'a mut [(u64, f64)],
    pub joints: &'a mut [(u64, String, u64, f64, f64)],
}

/// Return the transaction label for a mutating reps method, or `None` for read-only queries.
pub(crate) fn tx_label(method: &str) -> Option<&'static str> {
    match method {
        METHOD_ASSEMBLY_FEATURES_LIST
        | METHOD_DESIGN_REPS_LIST
        | METHOD_POSITIONAL_REPS_LIST
        | METHOD_LOD_REPS_LIST
        | METHOD_CONTACT_SETS_LIST
        | METHOD_CONTACT_SOLVER_STATUS
        | METHOD_DS_JOINTS_LIST
        | METHOD_ASSEMBLY_DRIVE_PREVIEW => None,
        METHOD_ASSEMBLY_FEATURES_ADD
        | METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT
        | METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE => Some("Add Assembly Feature"),
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE => Some("Hole"),
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE => Some("Extrude"),
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP => Some("Sweep"),
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER => Some("Chamfer"),
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET => Some("Fillet"),
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE => Some("Move Face"),
        METHOD_ASSEMBLY_FEATURES_EDIT => Some("Edit Assembly Feature"),
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS
        | METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS => Some("Edit Participants"),
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED => Some("Suppress Assembly Feature"),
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

/// Report whether `method` is owned by the Wave 3B reps/features/contact/drive subsystem.
pub(crate) fn handles(method: &str) -> bool {
    ASSEMBLY_FEATURE_METHODS.contains(&method)
        || DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
        || CONTACT_SET_METHODS.contains(&method)
        || CONTACT_SOLVER_METHODS.contains(&method)
        || DS_JOINT_METHODS.contains(&method)
        || ASSEMBLY_DRIVE_METHODS.contains(&method)
}

/// Dispatch a read-only reps query against an [`AssemblyDocument`].
pub(crate) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
    request_json: &str,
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
        end_of_features: doc.wire_state().end_of_features,
        joints: &joints,
    };
    Some(dispatch_read(&ctx, method, request_json))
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
        return try_dispatch_query(doc, method, request_json);
    }
    Some(
        doc.mutate_reps_state(|state, occurrences, eof, constraints, joints| {
            let mut ctx = RepsMutContext {
                state,
                occurrences,
                end_of_features: eof,
                constraints,
                joints,
            };
            dispatch_mut(&mut ctx, method, request_json)
        }),
    )
}

/// Stateless JSON bridge allowing legacy `FileHost` to delegate all 44 Wave 3B methods.
pub(crate) fn dispatch_reps_json(
    state_json: &mut Option<String>,
    occurrences: &mut [AssemblyOccurrenceRecipe],
    end_of_features: i64,
    constraints: &mut [(u64, f64)],
    joints: &mut [(u64, String, u64, f64, f64)],
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    let mut state: AssemblyRepsState = match state_json.as_deref() {
        Some(raw) => serde_json::from_str(raw)
            .map_err(|e| err(format!("decode assembly reps state: {e}")))?,
        None => AssemblyRepsState::default(),
    };
    let reply = if tx_label(method).is_none() {
        let ctx = RepsReadContext {
            state: &state,
            occurrences,
            end_of_features,
            joints,
        };
        dispatch_read(&ctx, method, request_json)?
    } else {
        let mut ctx = RepsMutContext {
            state: &mut state,
            occurrences,
            end_of_features,
            constraints,
            joints,
        };
        let out = dispatch_mut(&mut ctx, method, request_json)?;
        *state_json = Some(
            serde_json::to_string(&state)
                .map_err(|e| err(format!("encode assembly reps state: {e}")))?,
        );
        out
    };
    Ok(reply)
}

fn dispatch_read(
    ctx: &RepsReadContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_FEATURES_LIST => features::list(ctx),
        METHOD_DESIGN_REPS_LIST => reps::design_list(ctx),
        METHOD_POSITIONAL_REPS_LIST => reps_pos_lod::pos_list(ctx),
        METHOD_LOD_REPS_LIST => reps_pos_lod::lod_list(ctx),
        METHOD_CONTACT_SETS_LIST => contact_ds_drive::contact_list(ctx),
        METHOD_CONTACT_SOLVER_STATUS => contact_ds_drive::solver_status(ctx),
        METHOD_DS_JOINTS_LIST => contact_ds_drive::ds_list(ctx),
        METHOD_ASSEMBLY_DRIVE_PREVIEW => {
            contact_ds_drive::drive_preview(ctx, decode(method, request_json)?)
        }
        _ => Err(err(format!("unsupported read-only reps method {method:?}"))),
    }
}

fn dispatch_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if ASSEMBLY_FEATURE_METHODS.contains(&method) {
        return features::apply_mut(ctx, method, request_json);
    }
    if DESIGN_REP_METHODS.contains(&method)
        || POSITIONAL_REP_METHODS.contains(&method)
        || LOD_REP_METHODS.contains(&method)
    {
        return reps::apply_mut(ctx, method, request_json);
    }
    contact_ds_drive::apply_mut(ctx, method, request_json)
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
