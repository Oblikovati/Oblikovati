// SPDX-License-Identifier: GPL-2.0-only
//! `selectionSets.*` without `select`, because the workspace has the selection.

use super::Reply;
use crate::{
    document::{PartDocument, SelectionSet, SelectionSets},
    eval::PartEvaluationService,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    locators::{body_of_key, keyed_bodies},
};
use oblikovati_api::wire::{
    METHOD_SELECTION_SETS_CREATE as CREATE, METHOD_SELECTION_SETS_DELETE as DELETE,
    METHOD_SELECTION_SETS_DUPLICATE as DUPLICATE, METHOD_SELECTION_SETS_SET_EXCLUSIVE as EXCLUSIVE,
    METHOD_SELECTION_SETS_SET_MEMBERS as MEMBERS, OKResult, SelectionSet as SetInfo,
    SelectionSetNameArgs, SelectionSetResult, SelectionSetsCreateArgs, SelectionSetsResult,
    SelectionSetsSetExclusiveArgs, SelectionSetsSetMembersArgs,
};
use oblikovati_foundation::DomainError;

/// Change the sets and reply with the set that has the name from `change`.
fn changed_set(
    doc: &mut PartDocument,
    change: impl FnOnce(&mut SelectionSets) -> Result<String, DomainError>,
) -> Reply {
    let name = doc.change_named_sets(change)?;
    let set = doc.named_sets().get(&name).map(SetInfo::from);
    let set = set.ok_or_else(|| wire_err(format!("name {name:?}"), "a selection set"))?;
    encode_json(&SelectionSetResult { set })
}

fn no_repeat(keys: &[String]) -> Result<(), DomainError> {
    let mut places = keys.iter().enumerate();
    let Some((_, key)) = places.find(|(at, key)| keys[..*at].contains(key)) else {
        return Ok(());
    };
    Err(wire_err(format!("members {key:?}"), "each body one time"))
}

/// The keys as the list of bodies has them. A set without a body has no function, thus an empty
/// list is refused, as in the window.
fn checked_members(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: Option<Vec<String>>,
) -> Result<Vec<String>, DomainError> {
    let keys = keys.unwrap_or_default();
    if keys.is_empty() {
        return Err(wire_err("members []", "one or more keys of bodies"));
    }
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let mut members = Vec::new();
    for key in &keys {
        members.push(body_of_key(&bodies, "members", key)?.key.clone());
    }
    no_repeat(&members)?;
    Ok(members)
}

pub(super) fn list_sets(doc: &PartDocument) -> Reply {
    encode_json(&SelectionSetsResult {
        sets: Some(doc.selection_sets()),
    })
}

pub(super) fn create_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Reply {
    let args: SelectionSetsCreateArgs = decode_json(CREATE, json)?;
    let set = SelectionSet {
        name: args.name.trim().to_owned(),
        exclusive: args.exclusive,
        members: checked_members(doc, eval, args.members)?,
    };
    changed_set(doc, |sets| sets.add(set))
}

pub(super) fn set_members(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Reply {
    let args: SelectionSetsSetMembersArgs = decode_json(MEMBERS, json)?;
    let members = checked_members(doc, eval, args.members)?;
    changed_set(doc, |sets| {
        sets.assign(&args.name, members)?;
        Ok(args.name)
    })
}

pub(super) fn set_exclusive(doc: &mut PartDocument, json: &str) -> Reply {
    let args: SelectionSetsSetExclusiveArgs = decode_json(EXCLUSIVE, json)?;
    changed_set(doc, |sets| {
        sets.set_exclusive(&args.name, args.exclusive)?;
        Ok(args.name)
    })
}

pub(super) fn duplicate_set(doc: &mut PartDocument, json: &str) -> Reply {
    let args: SelectionSetNameArgs = decode_json(DUPLICATE, json)?;
    changed_set(doc, |sets| sets.duplicate(&args.name))
}

pub(super) fn delete_set(doc: &mut PartDocument, json: &str) -> Reply {
    let args: SelectionSetNameArgs = decode_json(DELETE, json)?;
    doc.change_named_sets(|sets| sets.delete(&args.name))?;
    encode_json(&OKResult { ok: true })
}
