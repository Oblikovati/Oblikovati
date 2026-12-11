// SPDX-License-Identifier: GPL-2.0-only
//! Document file-reference and `files.*` wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, documents::resolve_doc_id, encode_wire_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{LOCATION_LOCAL, REFERENCE_MISSING, REFERENCE_REPLACED, REFERENCE_UP_TO_DATE},
    wire::*,
};
use oblikovati_foundation::DocumentId;
use std::path::Path;

pub(super) fn list_doc_file_refs(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListDocumentFileReferencesArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_FILE_REFERENCES, request)?;
    let id = resolve_doc_id(ws, args.document)?;
    let doc = ws.document(id).ok_or_else(|| {
        Error(format!(
            "documents.listFileReferences: no open document {id:?}"
        ))
    })?;
    let owner = doc
        .path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let refs = collect_raw_refs(doc)
        .into_iter()
        .map(|orig| {
            let repl = ws
                .host_ext
                .replaced_refs
                .get(&(owner.clone(), orig.clone()))
                .cloned();
            let was_replaced = repl.is_some();
            let target = repl.unwrap_or(orig);
            let found = doc_path_exists(ws, &target);
            DocumentFileReferenceInfo {
                display_name: file_basename(&target),
                full_file_name: target,
                status: ref_status(was_replaced, found),
                document_found: found,
                different_document: false,
            }
        })
        .collect();
    encode_wire_reply(&ListDocumentFileReferencesResult {
        references: Some(refs),
    })
}

pub(super) fn files_get(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetFileArgs = decode_wire_arguments(METHOD_FILES_GET, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    let primary = ws.document(docs[0]).expect("matched doc");
    let identity = primary.identity();
    let referenced = docs
        .iter()
        .any(|&id| !ws.dependencies().transitive_consumers(id).is_empty());
    encode_wire_reply(&FileInfo {
        full_file_name: args.full_file_name,
        internal_name: identity.internal_name.to_string(),
        revision_id: identity
            .revision_id
            .map(|g| g.to_string())
            .unwrap_or_default(),
        database_revision_id: identity
            .database_revision_id
            .map(|g| g.to_string())
            .unwrap_or_default(),
        save_counter: identity.save_counter as i64,
        version_created: identity.version_created.clone(),
        version_saved: identity.version_saved.clone(),
        loaded: true,
        referenced,
        documents: Some(docs.iter().map(|id| id.raw()).collect()),
    })
}

pub(super) fn files_list_refs(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetFileArgs = decode_wire_arguments(METHOD_FILES_LIST_REFERENCES, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    let refs = build_file_refs(ws, &args.full_file_name, docs[0]);
    encode_wire_reply(&ListFileReferencesResult {
        references: Some(refs),
    })
}

pub(super) fn files_replace_ref(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ReplaceFileReferenceArgs =
        decode_wire_arguments(METHOD_FILES_REPLACE_REFERENCE, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    let current = build_file_refs(ws, &args.full_file_name, docs[0]);
    if !current
        .iter()
        .any(|r| r.full_file_name == args.requested_name)
    {
        return Err(Error(format!(
            "files.replaceReference: file {:?} holds no reference named {:?}",
            args.full_file_name, args.requested_name
        )));
    }
    if args.new_file_name.trim().is_empty() {
        return Err(Error(
            "files.replaceReference: newFileName must not be empty".into(),
        ));
    }
    ws.host_ext.replaced_refs.insert(
        (args.full_file_name.clone(), args.requested_name.clone()),
        args.new_file_name.clone(),
    );
    let updated = build_file_refs(ws, &args.full_file_name, docs[0]);
    let entry = updated
        .into_iter()
        .find(|r| {
            r.resolved_file_name == args.new_file_name || r.full_file_name == args.new_file_name
        })
        .ok_or_else(|| {
            Error(format!(
                "files.replaceReference: updated {:?} not found",
                args.new_file_name
            ))
        })?;
    encode_wire_reply(&entry)
}

fn build_file_refs(ws: &WorkspaceState, owner: &str, id: DocumentId) -> Vec<FileReferenceInfo> {
    let Some(doc) = ws.document(id) else {
        return Vec::new();
    };
    collect_raw_refs(doc)
        .into_iter()
        .map(|orig| {
            let repl = ws
                .host_ext
                .replaced_refs
                .get(&(owner.to_owned(), orig.clone()))
                .cloned();
            let was_replaced = repl.is_some();
            let resolved = repl.unwrap_or_else(|| orig.clone());
            let exists = doc_path_exists(ws, &resolved);
            FileReferenceInfo {
                full_file_name: if was_replaced { resolved.clone() } else { orig },
                relative_file_name: file_basename(&resolved),
                library_name: String::new(),
                location_type: LOCATION_LOCAL,
                resolved_file_name: resolved,
                referenced_internal_name: String::new(),
                save_counter: 0,
                status: ref_status(was_replaced, exists),
                missing: !exists,
                replaced: was_replaced,
                location_different: was_replaced,
                internal_name_different: false,
            }
        })
        .collect()
}

fn collect_raw_refs(doc: &OpenDocument) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(asm) = doc.as_assembly() {
        for occ in asm.document().occurrences() {
            let path = occ.component.trim();
            if !path.is_empty() && !names.iter().any(|n| n == path) {
                names.push(path.to_owned());
            }
        }
    }
    if let Some(drw) = doc.as_drawing() {
        let mref = drw.document().model_reference().trim();
        if !mref.is_empty() && !names.iter().any(|n| n == mref) {
            names.push(mref.to_owned());
        }
    }
    names
}

fn doc_path_exists(ws: &WorkspaceState, target: &str) -> bool {
    ws.documents()
        .values()
        .any(|d| d.path().is_some_and(|p| p.to_string_lossy() == target))
        || Path::new(target).exists()
}

fn matching_file_docs(ws: &WorkspaceState, full_name: &str) -> Result<Vec<DocumentId>, Error> {
    let docs: Vec<DocumentId> = ws
        .documents()
        .iter()
        .filter(|(_, d)| d.path().is_some_and(|p| p.to_string_lossy() == full_name))
        .map(|(&id, _)| id)
        .collect();
    if docs.is_empty() {
        return Err(Error(format!("files: no open file named {full_name:?}")));
    }
    Ok(docs)
}

fn ref_status(replaced: bool, exists: bool) -> oblikovati_api::types::ReferenceStatus {
    if replaced {
        REFERENCE_REPLACED
    } else if exists {
        REFERENCE_UP_TO_DATE
    } else {
        REFERENCE_MISSING
    }
}

fn file_basename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_owned()
}
