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
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_CONTACT_SETS_CREATE => contact_create(ctx, decode(method, json)?),
        METHOD_CONTACT_SETS_DELETE => contact_delete(ctx, decode(method, json)?),
        METHOD_CONTACT_SETS_ADD_MEMBER => contact_member(ctx, method, json, true),
        METHOD_CONTACT_SETS_REMOVE_MEMBER => contact_member(ctx, method, json, false),
        METHOD_CONTACT_SOLVER_SET_ENABLED => solver_set_enabled(ctx, decode(method, json)?),
        METHOD_DS_JOINTS_ADD | METHOD_DS_JOINTS_SET_IMPOSED_MOTION | METHOD_DS_JOINTS_DELETE => {
            Err(refuse_ds_joints(method))
        }
        _ => Err(err(format!(
            "unsupported assembly contact or DS joint method {method:?}"
        ))),
    }
}

fn contact_member(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    json: &str,
    add: bool,
) -> Result<String, DomainError> {
    contact_edit_member(ctx, decode(method, json)?, add, method)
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
    let info = contact_set_info(&set);
    ctx.state.contact_sets.push(set);
    encode(&ContactSetResult { contact_set: info })
}

fn contact_delete(
    ctx: &mut RepsMutContext<'_>,
    args: ContactSetRef,
) -> Result<String, DomainError> {
    let before = ctx.state.contact_sets.len();
    ctx.state.contact_sets.retain(|cs| cs.id != args.id);
    if ctx.state.contact_sets.len() == before {
        let m = METHOD_CONTACT_SETS_DELETE;
        return Err(err(format!("{m}: no contact set with id {}", args.id)));
    }
    let contact_sets = Some(
        ctx.state
            .contact_sets
            .iter()
            .map(contact_set_info)
            .collect(),
    );
    encode(&ContactSetsResult { contact_sets })
}

fn contact_edit_member(
    ctx: &mut RepsMutContext<'_>,
    args: ContactMemberArgs,
    add: bool,
    method: &str,
) -> Result<String, DomainError> {
    if add {
        require_occurrence(ctx.occurrences, args.occurrence, method)?;
    }
    let set = ctx
        .state
        .contact_sets
        .iter_mut()
        .find(|cs| cs.id == args.set);
    let set = set.ok_or_else(|| err(format!("{method}: no contact set with id {}", args.set)))?;
    update_contact_member(&mut set.members, args.occurrence, add);
    encode(&ContactSetResult {
        contact_set: contact_set_info(set),
    })
}

fn update_contact_member(members: &mut Vec<u64>, occurrence: u64, add: bool) {
    if add {
        if !members.contains(&occurrence) {
            members.push(occurrence);
        }
    } else {
        members.retain(|&id| id != occurrence);
    }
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
