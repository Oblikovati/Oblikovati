// SPDX-License-Identifier: GPL-2.0-only
//! Document file-reference and `files.*` wire handlers for [`crate::WorkspaceHost`].

use super::{
    assembly_drawing::set_drawing_model, decode_wire_arguments, documents::resolve_doc_id,
    encode_wire_reply,
};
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
    let refs = collect_raw_refs(doc)
        .into_iter()
        .map(|target| doc_file_ref_info(ws, id, target))
        .collect();
    encode_wire_reply(&ListDocumentFileReferencesResult {
        references: Some(refs),
    })
}

fn doc_file_ref_info(
    ws: &WorkspaceState,
    id: DocumentId,
    target: String,
) -> DocumentFileReferenceInfo {
    let was_replaced = is_replaced(ws, id, &target);
    let found = doc_path_exists(ws, &target);
    DocumentFileReferenceInfo {
        display_name: file_basename(&target),
        full_file_name: target,
        status: ref_status(was_replaced, found),
        document_found: found,
        different_document: false,
    }
}

pub(super) fn files_get(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetFileArgs = decode_wire_arguments(METHOD_FILES_GET, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    encode_wire_reply(&build_file_info(ws, args.full_file_name, &docs))
}

fn opt_guid(g: Option<impl std::fmt::Display>) -> String {
    g.map_or_else(String::new, |v| v.to_string())
}

fn build_file_info(ws: &WorkspaceState, full_file_name: String, docs: &[DocumentId]) -> FileInfo {
    let identity = ws.document(docs[0]).expect("matched doc").identity();
    let referenced = docs
        .iter()
        .any(|&id| !ws.dependencies().transitive_consumers(id).is_empty());
    FileInfo {
        full_file_name,
        internal_name: identity.internal_name.to_string(),
        revision_id: opt_guid(identity.revision_id),
        database_revision_id: opt_guid(identity.database_revision_id),
        save_counter: identity.save_counter as i64,
        version_created: identity.version_created.clone(),
        version_saved: identity.version_saved.clone(),
        loaded: true,
        referenced,
        documents: Some(docs.iter().map(|id| id.raw()).collect()),
    }
}

pub(super) fn files_list_refs(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetFileArgs = decode_wire_arguments(METHOD_FILES_LIST_REFERENCES, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    let refs = build_file_refs(ws, docs[0]);
    encode_wire_reply(&ListFileReferencesResult {
        references: Some(refs),
    })
}

pub(super) fn files_replace_ref(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ReplaceFileReferenceArgs =
        decode_wire_arguments(METHOD_FILES_REPLACE_REFERENCE, request)?;
    let docs = matching_file_docs(ws, &args.full_file_name)?;
    validate_replace_ref(&build_file_refs(ws, docs[0]), &args)?;
    replace_reference(ws, docs[0], [&args.requested_name, &args.new_file_name])?;
    ws.aux
        .host_ext
        .replaced_refs
        .insert((docs[0], args.new_file_name.clone()));
    encode_wire_reply(&find_updated_ref(ws, docs[0], &args.new_file_name)?)
}

fn find_updated_ref(
    ws: &WorkspaceState,
    doc_id: DocumentId,
    new_name: &str,
) -> Result<FileReferenceInfo, Error> {
    build_file_refs(ws, doc_id)
        .into_iter()
        .find(|r| same_file_path(&r.full_file_name, new_name))
        .ok_or_else(|| {
            Error(format!(
                "files.replaceReference: updated {new_name:?} not found"
            ))
        })
}

fn validate_replace_ref(
    current: &[FileReferenceInfo],
    args: &ReplaceFileReferenceArgs,
) -> Result<(), Error> {
    if !current
        .iter()
        .any(|r| same_file_path(&r.full_file_name, &args.requested_name))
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
    Ok(())
}

fn build_file_refs(ws: &WorkspaceState, id: DocumentId) -> Vec<FileReferenceInfo> {
    let Some(doc) = ws.document(id) else {
        return Vec::new();
    };
    collect_raw_refs(doc)
        .into_iter()
        .map(|resolved| file_ref_info(ws, id, resolved))
        .collect()
}

fn file_ref_info(ws: &WorkspaceState, id: DocumentId, resolved: String) -> FileReferenceInfo {
    let was_replaced = is_replaced(ws, id, &resolved);
    let exists = doc_path_exists(ws, &resolved);
    FileReferenceInfo {
        full_file_name: resolved.clone(),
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
}

fn is_replaced(ws: &WorkspaceState, id: DocumentId, target: &str) -> bool {
    let mut repaired = ws.aux.host_ext.replaced_refs.iter();
    repaired.any(|(owner, name)| *owner == id && same_file_path(name, target))
}

/// Point each use of the old file at the new one, as one step that the person can undo.
fn replace_reference(
    ws: &mut WorkspaceState,
    id: DocumentId,
    [old, new]: [&str; 2],
) -> Result<(), Error> {
    if ws
        .document(id)
        .is_some_and(|doc| doc.as_drawing().is_some())
    {
        return replace_drawing_reference(ws, id, new);
    }
    replace_assembly_reference(ws, id, old, new)
}

fn replace_assembly_reference(
    ws: &mut WorkspaceState,
    id: DocumentId,
    old: &str,
    new: &str,
) -> Result<(), Error> {
    let edited = ws.edit_assembly(id, "Replace Reference", |assembly| {
        let uses: Vec<u64> = assembly
            .occurrences()
            .iter()
            .filter(|one| same_file_path(&one.component, old))
            .map(|one| one.session_id)
            .collect();
        uses.into_iter()
            .try_for_each(|occurrence| assembly.replace_occurrence(occurrence, new))
    });
    edited.map(|_| ()).map_err(|cause| Error(cause.to_string()))
}

fn replace_drawing_reference(
    ws: &mut WorkspaceState,
    id: DocumentId,
    new: &str,
) -> Result<(), Error> {
    let args = encode_wire_reply(&SetModelReferenceArgs {
        full_document_name: new.to_owned(),
    })?;
    set_drawing_model(ws, id, &String::from_utf8_lossy(&args))
}

fn collect_raw_refs(doc: &OpenDocument) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    if let Some(asm) = doc.as_assembly() {
        for occ in asm.document().occurrences() {
            let path = occ.component.trim();
            if !path.is_empty() && !names.iter().any(|n| same_file_path(n, path)) {
                names.push(path.to_owned());
            }
        }
    }
    if let Some(drw) = doc.as_drawing() {
        let mref = drw.document().model_reference().trim();
        if !mref.is_empty() && !names.iter().any(|n| same_file_path(n, mref)) {
            names.push(mref.to_owned());
        }
    }
    names
}

fn doc_path_exists(ws: &WorkspaceState, target: &str) -> bool {
    ws.documents()
        .values()
        .any(|document| is_file_of(document, target))
        || Path::new(target).exists()
}

/// Two paths are equal by their parts: Windows accepts `C:/work` and `C:\work` for one folder.
fn same_file_path(a: &str, b: &str) -> bool {
    let normalize = |raw: &str| {
        let trimmed = raw.trim();
        if trimmed.contains('\\') {
            Path::new(&trimmed.replace('\\', "/")).to_path_buf()
        } else {
            Path::new(trimmed).to_path_buf()
        }
    };
    normalize(a) == normalize(b)
}

fn is_file_of(document: &OpenDocument, named: &str) -> bool {
    document.path().is_some_and(|path| {
        path == Path::new(named) || path.to_str().is_some_and(|s| same_file_path(s, named))
    })
}

fn matching_file_docs(ws: &WorkspaceState, full_name: &str) -> Result<Vec<DocumentId>, Error> {
    let docs: Vec<DocumentId> = ws
        .documents()
        .iter()
        .filter(|(_, document)| is_file_of(document, full_name))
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
