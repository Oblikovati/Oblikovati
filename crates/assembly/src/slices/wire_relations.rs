// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for assembly constraints: list, add, delete, limits, and solve (#4302, #4380).

use crate::{
    document::AssemblyDocument,
    document_ops::AssemblyWireState,
    eval::ComponentSnapshotRegistry,
    positioning::{
        Change, GeometrySource, HEALTHY, assess, constraint_relation, extras::ConstraintExtras,
        settle,
    },
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_relation_kinds::{ConstraintDraft, draft, driven_value},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch read-only queries for constraints and constraint health.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_LIST => encode_json(&ConstraintsResult {
            constraints: Some(doc.wire_state().constraints.clone()),
        }),
        METHOD_ASSEMBLY_CONSTRAINTS_HEALTH => {
            assess(doc, components).and_then(|health| encode_json(&health))
        }
        _ => return None,
    })
}

/// Dispatch mutating constraint commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE => handle_delete(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS => handle_limits(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE => handle_value(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE => handle_solve(doc, components),
        _ => {
            let draft = draft(doc, components, method, json)?;
            draft.and_then(|draft| add_constraint(doc, components, draft))
        }
    })
}

/// Solve again, for example after an add-in changed a component, and tell the health.
fn handle_solve(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
) -> Result<String, DomainError> {
    settle(doc, components, &Change::default())?;
    encode_json(&assess(doc, components)?)
}

/// Store a constraint only when its geometry exists and the kind can use it.
fn add_constraint(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    draft: ConstraintDraft,
) -> Result<String, DomainError> {
    if !draft.value.is_finite() {
        let msg = format!("finite numeric offset/angle, got {}", draft.value);
        return Err(wire_err(&draft.kind, msg));
    }
    let extras = ConstraintExtras {
        sequence: doc.wire_state().next_sequence,
        ..draft.extras.clone()
    };
    let constraint = record(doc.wire_state(), draft);
    constraint_relation(&GeometrySource::new(doc, components), &constraint, &extras)?;
    store_constraint(doc, constraint.clone(), extras);
    encode_json(&ConstraintResult { constraint })
}

fn store_constraint(
    doc: &mut AssemblyDocument,
    constraint: AssemblyConstraintInfo,
    extras: ConstraintExtras,
) {
    doc.mutate_wire_state(|state| {
        state.next_constraint_id = constraint.id.saturating_add(1);
        state.next_sequence = extras.sequence.saturating_add(1);
        state.constraint_extras.insert(constraint.id, extras);
        state.constraints.push(constraint);
    });
}

fn record(state: &AssemblyWireState, draft: ConstraintDraft) -> AssemblyConstraintInfo {
    let alike = state.constraints.iter().filter(|c| c.type_ == draft.kind);
    AssemblyConstraintInfo {
        id: state.next_constraint_id,
        name: format!("{}:{}", draft.prefix, alike.count() + 1),
        type_: draft.kind,
        a: draft.a,
        b: draft.b,
        value: draft.value,
        solution: draft.solution.into(),
        limits: None,
        health: HEALTHY.into(),
        suppressed: false,
    }
}

fn handle_delete(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteAssemblyConstraintArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_DELETE, json)?;
    let _ = find(doc, args.id, METHOD_ASSEMBLY_CONSTRAINTS_DELETE)?;
    let left = doc.mutate_wire_state(|state| {
        state.constraints.retain(|row| row.id != args.id);
        let _ = state.constraint_extras.remove(&args.id);
        state.constraints.clone()
    });
    encode_json(&ConstraintsResult {
        constraints: Some(left),
    })
}

/// The solver runs after the command, thus the reply has the health with the new value.
fn handle_value(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetConstraintValueArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE, json)?;
    let mut constraint = find(doc, args.id, METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE)?.clone();
    constraint.value = driven_value(&constraint.type_, args.value)?;
    store(doc, constraint)
}

fn handle_limits(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetConstraintLimitsArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS, json)?;
    validate_limits(&args.limits)?;
    let mut constraint = find(doc, args.id, METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS)?.clone();
    constraint.limits = Some(Box::new(args.limits));
    store(doc, constraint)
}

/// Put a changed constraint in the place of the one with its identity.
fn store(
    doc: &mut AssemblyDocument,
    constraint: AssemblyConstraintInfo,
) -> Result<String, DomainError> {
    doc.mutate_wire_state(|state| {
        let rows = state.constraints.iter_mut();
        rows.filter(|row| row.id == constraint.id)
            .for_each(|row| row.clone_from(&constraint));
    });
    encode_json(&ConstraintResult { constraint })
}

fn validate_limits(limits: &ConstraintLimits) -> Result<(), DomainError> {
    if limits.has_min && limits.has_max && limits.min > limits.max {
        return Err(wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
            format!("min <= max, got {} > {}", limits.min, limits.max),
        ));
    }
    Ok(())
}

fn find<'a>(
    doc: &'a AssemblyDocument,
    id: u64,
    method: &str,
) -> Result<&'a AssemblyConstraintInfo, DomainError> {
    let mut rows = doc.wire_state().constraints.iter();
    rows.find(|row| row.id == id)
        .ok_or_else(|| wire_err(method, format!("existing constraint id, got {id}")))
}
