// SPDX-License-Identifier: GPL-2.0-only
//! The requests for the folders of the layers and for the selection sets (#4405). The window and a
//! request change the document with the same functions.

mod folders;
mod sets;
#[cfg(test)]
mod tests;

use crate::{document::PartDocument, eval::PartEvaluationService};
use oblikovati_api::wire::{
    METHOD_COLLECTION_FOLDERS_CREATE, METHOD_COLLECTION_FOLDERS_DELETE,
    METHOD_COLLECTION_FOLDERS_LIST, METHOD_COLLECTION_FOLDERS_MOVE,
    METHOD_COLLECTION_FOLDERS_SET_PROPERTIES, METHOD_SELECTION_SETS_CREATE,
    METHOD_SELECTION_SETS_DELETE, METHOD_SELECTION_SETS_DUPLICATE, METHOD_SELECTION_SETS_LIST,
    METHOD_SELECTION_SETS_SET_EXCLUSIVE, METHOD_SELECTION_SETS_SET_MEMBERS,
};
use oblikovati_foundation::DomainError;

type Reply = Result<String, DomainError>;

/// The reply to `method`, or nothing when it is not a request of this module.
pub(super) fn try_dispatch_scene_lists(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Reply> {
    try_folder_request(doc, method, json).or_else(|| try_set_request(doc, eval, method, json))
}

fn try_folder_request(doc: &mut PartDocument, method: &str, json: &str) -> Option<Reply> {
    Some(match method {
        METHOD_COLLECTION_FOLDERS_LIST => folders::list_folders(doc),
        METHOD_COLLECTION_FOLDERS_CREATE => folders::create_folder(doc, json),
        METHOD_COLLECTION_FOLDERS_DELETE => folders::delete_folder(doc, json),
        METHOD_COLLECTION_FOLDERS_MOVE => folders::move_rows(doc, json),
        METHOD_COLLECTION_FOLDERS_SET_PROPERTIES => folders::set_folder_properties(doc, json),
        _ => return None,
    })
}

fn try_set_request(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Reply> {
    Some(match method {
        METHOD_SELECTION_SETS_LIST => sets::list_sets(doc),
        METHOD_SELECTION_SETS_CREATE => sets::create_set(doc, eval, json),
        METHOD_SELECTION_SETS_SET_MEMBERS => sets::set_members(doc, eval, json),
        METHOD_SELECTION_SETS_SET_EXCLUSIVE => sets::set_exclusive(doc, json),
        METHOD_SELECTION_SETS_DUPLICATE => sets::duplicate_set(doc, json),
        METHOD_SELECTION_SETS_DELETE => sets::delete_set(doc, json),
        _ => return None,
    })
}
