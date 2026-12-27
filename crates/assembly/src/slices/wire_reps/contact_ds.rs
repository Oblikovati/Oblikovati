// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `contactSets.*` (5), `contactSolver.*` (2), `dsJoints.*` (4) (#4308).

use super::{RepsMutContext, RepsReadContext, decode, encode, err, state::StoredContactSet};
use crate::assembly::AssemblyOccurrenceRecipe;
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

const NO_DS_SOLVER: &str = "a dynamic simulation solver";

fn refuse_ds_joints(method: &str) -> DomainError {
    err(format!(
        "{method}: not supported yet: this operation needs {NO_DS_SOLVER}"
    ))
}

pub(super) fn contact_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&ContactSetsResult {
        contact_sets: Some(
            ctx.state
                .contact_sets
                .iter()
                .map(contact_set_info)
                .collect(),
        ),
    })
}

pub(super) fn solver_status(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&ContactSolverResult {
        solver: ContactSolverInfo {
            enabled: ctx.state.contact_enabled,
            set_count: ctx.state.contact_sets.len() as i64,
        },
    })
}

pub(super) fn ds_list(_ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    Err(refuse_ds_joints(METHOD_DS_JOINTS_LIST))
}

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_CONTACT_SETS_CREATE => contact_create(ctx, decode(method, request_json)?),
        METHOD_CONTACT_SETS_DELETE => contact_delete(ctx, decode(method, request_json)?),
        METHOD_CONTACT_SETS_ADD_MEMBER => {
            contact_edit_member(ctx, decode(method, request_json)?, true, method)
        }
        METHOD_CONTACT_SETS_REMOVE_MEMBER => {
            contact_edit_member(ctx, decode(method, request_json)?, false, method)
        }
        METHOD_CONTACT_SOLVER_SET_ENABLED => solver_set_enabled(ctx, decode(method, request_json)?),
        METHOD_DS_JOINTS_ADD | METHOD_DS_JOINTS_SET_IMPOSED_MOTION | METHOD_DS_JOINTS_DELETE => {
            Err(refuse_ds_joints(method))
        }
        _ => Err(err(format!(
            "unsupported assembly contact or DS joint method {method:?}"
        ))),
    }
}

fn contact_create(
    ctx: &mut RepsMutContext<'_>,
    args: CreateContactSetArgs,
) -> Result<String, DomainError> {
    let id = ctx.state.next_contact_set_id;
    ctx.state.next_contact_set_id = id.saturating_add(1);
    let name = if args.name.trim().is_empty() {
        format!("Contact:{}", ctx.state.contact_sets.len() + 1)
    } else {
        args.name
    };
    let set = StoredContactSet {
        id,
        name,
        members: Vec::new(),
    };
    ctx.state.contact_sets.push(set.clone());
    encode(&ContactSetResult {
        contact_set: contact_set_info(&set),
    })
}

fn contact_delete(
    ctx: &mut RepsMutContext<'_>,
    args: ContactSetRef,
) -> Result<String, DomainError> {
    let before = ctx.state.contact_sets.len();
    ctx.state.contact_sets.retain(|cs| cs.id != args.id);
    if ctx.state.contact_sets.len() == before {
        return Err(err(format!(
            "{METHOD_CONTACT_SETS_DELETE}: no contact set with id {}",
            args.id
        )));
    }
    encode(&ContactSetsResult {
        contact_sets: Some(
            ctx.state
                .contact_sets
                .iter()
                .map(contact_set_info)
                .collect(),
        ),
    })
}

fn contact_edit_member(
    ctx: &mut RepsMutContext<'_>,
    args: ContactMemberArgs,
    add: bool,
    method: &str,
) -> Result<String, DomainError> {
    // A deleted component stays removable, but only a present one can become a member (#4391).
    if add {
        require_occurrence(ctx.occurrences, args.occurrence, method)?;
    }
    let set = ctx
        .state
        .contact_sets
        .iter_mut()
        .find(|cs| cs.id == args.set)
        .ok_or_else(|| err(format!("{method}: no contact set with id {}", args.set)))?;
    if add {
        if !set.members.contains(&args.occurrence) {
            set.members.push(args.occurrence);
        }
    } else {
        set.members.retain(|&id| id != args.occurrence);
    }
    let updated = set.clone();
    encode(&ContactSetResult {
        contact_set: contact_set_info(&updated),
    })
}

fn solver_set_enabled(
    ctx: &mut RepsMutContext<'_>,
    args: ContactSolverEnableArgs,
) -> Result<String, DomainError> {
    ctx.state.contact_enabled = args.enabled;
    encode(&ContactSolverResult {
        solver: ContactSolverInfo {
            enabled: ctx.state.contact_enabled,
            set_count: ctx.state.contact_sets.len() as i64,
        },
    })
}

fn require_occurrence(
    rows: &[AssemblyOccurrenceRecipe],
    id: u64,
    method: &str,
) -> Result<(), DomainError> {
    if rows.iter().any(|row| row.session_id == id) {
        return Ok(());
    }
    Err(err(format!(
        "{method}: no occurrence with id {id} in the assembly"
    )))
}

fn contact_set_info(cs: &StoredContactSet) -> ContactSetInfo {
    ContactSetInfo {
        id: cs.id,
        name: cs.name.clone(),
        members: (!cs.members.is_empty()).then(|| cs.members.clone()),
    }
}
