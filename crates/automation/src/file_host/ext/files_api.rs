// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `files.get`, `files.listReferences`, and `files.replaceReference`.
use super::*;
use oblikovati_api::types::{
    LOCATION_LOCAL, REFERENCE_MISSING, REFERENCE_REPLACED, REFERENCE_UP_TO_DATE,
};
use std::path::Path;

pub(super) fn get<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: GetFileArgs,
) -> Result<Vec<u8>, Error> {
    let docs = matching_documents(files, &request.full_file_name)?;
    let primary = docs[0];
    let identity = files
        .workspace()
        .identity(primary)
        .map_err(|cause| Error(cause.to_string()))?;
    let referenced = docs
        .iter()
        .any(|&doc_id| files.has_reference_dependents(doc_id));
    encode(&FileInfo {
        full_file_name: request.full_file_name,
        internal_name: identity.internal_name.to_string(),
        revision_id: identity
            .revision_id
            .map(|id| id.to_string())
            .unwrap_or_default(),
        database_revision_id: identity
            .database_revision_id
            .map(|id| id.to_string())
            .unwrap_or_default(),
        save_counter: identity.save_counter as i64,
        version_created: identity.version_created.clone(),
        version_saved: identity.version_saved.clone(),
        loaded: true,
        referenced,
        documents: Some(docs),
    })
}

pub(super) fn list_references<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    replaced: &BTreeMap<(String, String), String>,
    request: GetFileArgs,
) -> Result<Vec<u8>, Error> {
    let docs = matching_documents(files, &request.full_file_name)?;
    let refs = build_file_references(files, &request.full_file_name, docs[0], replaced)?;
    encode(&ListFileReferencesResult {
        references: Some(refs),
    })
}

pub(super) fn replace_reference<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    replaced: &mut BTreeMap<(String, String), String>,
    request: ReplaceFileReferenceArgs,
) -> Result<Vec<u8>, Error> {
    let docs = matching_documents(files, &request.full_file_name)?;
    let current = build_file_references(files, &request.full_file_name, docs[0], replaced)?;
    if !current
        .iter()
        .any(|r| r.full_file_name == request.requested_name)
    {
        return Err(Error(format!(
            "files.replaceReference: file {:?} holds no reference named {:?}",
            request.full_file_name, request.requested_name
        )));
    }
    if request.new_file_name.trim().is_empty() {
        return Err(Error(
            "files.replaceReference: newFileName must not be empty".into(),
        ));
    }
    replaced.insert(
        (
            request.full_file_name.clone(),
            request.requested_name.clone(),
        ),
        request.new_file_name.clone(),
    );
    let updated = build_file_references(files, &request.full_file_name, docs[0], replaced)?;
    let entry = updated
        .into_iter()
        .find(|r| {
            r.resolved_file_name == request.new_file_name
                || r.full_file_name == request.new_file_name
        })
        .ok_or_else(|| {
            Error(format!(
                "files.replaceReference: updated reference {:?} not found",
                request.new_file_name
            ))
        })?;
    encode(&entry)
}

fn matching_documents<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    full_file_name: &str,
) -> Result<Vec<u64>, Error> {
    let docs: Vec<u64> = files
        .workspace()
        .documents()
        .iter()
        .copied()
        .filter(|&id| {
            files
                .path(id)
                .ok()
                .is_some_and(|p| p.to_string_lossy() == full_file_name)
        })
        .collect();
    if docs.is_empty() {
        return Err(Error(format!(
            "files: no open file named {full_file_name:?}"
        )));
    }
    Ok(docs)
}

fn build_file_references<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner_file: &str,
    doc_id: u64,
    replaced: &BTreeMap<(String, String), String>,
) -> Result<Vec<FileReferenceInfo>, Error> {
    let session = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let snapshot = session.snapshot();
    let mut raw_names: Vec<String> = Vec::new();
    if let Some(occurrences) = &snapshot.assembly {
        for occ in occurrences {
            if !occ.component.is_empty() && !raw_names.contains(&occ.component) {
                raw_names.push(occ.component.clone());
            }
        }
    }
    for table in snapshot.parameters.derived_tables() {
        if !table.source_document.is_empty() && !raw_names.contains(&table.source_document) {
            raw_names.push(table.source_document.clone());
        }
    }
    let out = raw_names
        .into_iter()
        .map(|orig| {
            let new_target = replaced
                .get(&(owner_file.to_string(), orig.clone()))
                .cloned();
            let was_replaced = new_target.is_some();
            let resolved = new_target.unwrap_or_else(|| orig.clone());
            let exists = files.workspace().documents().iter().any(|&id| {
                files
                    .path(id)
                    .ok()
                    .is_some_and(|p| p.to_string_lossy() == resolved)
            }) || Path::new(&resolved).exists();
            let status = if was_replaced {
                REFERENCE_REPLACED
            } else if exists {
                REFERENCE_UP_TO_DATE
            } else {
                REFERENCE_MISSING
            };
            FileReferenceInfo {
                full_file_name: if was_replaced { resolved.clone() } else { orig },
                relative_file_name: Path::new(&resolved)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&resolved)
                    .to_string(),
                library_name: String::new(),
                location_type: LOCATION_LOCAL,
                resolved_file_name: resolved,
                referenced_internal_name: String::new(),
                save_counter: 0,
                status,
                missing: !exists,
                replaced: was_replaced,
                location_different: was_replaced,
                internal_name_different: false,
            }
        })
        .collect();
    Ok(out)
}
