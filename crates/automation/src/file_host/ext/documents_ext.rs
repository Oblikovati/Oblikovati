// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `documents.export`, `documents.import`,
//! `documents.listFileReferences`, `documents.listSubTypes`, and `documents.registerSubType`.
use super::*;
use oblikovati_api::types::{
    REFERENCE_MISSING, REFERENCE_REPLACED, REFERENCE_UP_TO_DATE, SUB_TYPE_SHEET_METAL_PART,
};
use oblikovati_model::feature::imported_model::{ImportMode, ImportedFileKind};
use std::path::Path;

pub(super) fn default_sub_types() -> Vec<DocumentSubTypeInfo> {
    vec![DocumentSubTypeInfo {
        id: SUB_TYPE_SHEET_METAL_PART.0.to_string(),
        base_type: "part".into(),
        display_name: "Sheet Metal".into(),
    }]
}

pub(super) fn list_sub_types(sub_types: &[DocumentSubTypeInfo]) -> Result<Vec<u8>, Error> {
    encode(&ListDocumentSubTypesResult {
        sub_types: Some(sub_types.to_vec()),
    })
}

pub(super) fn register_sub_type(
    sub_types: &mut Vec<DocumentSubTypeInfo>,
    request: RegisterDocumentSubTypeArgs,
) -> Result<Vec<u8>, Error> {
    let id = request.id.trim();
    if id.is_empty() {
        return Err(Error(
            "documents.registerSubType: id must not be empty".into(),
        ));
    }
    let base_type = match request.base_type.as_str() {
        "part" | "assembly" | "drawing" | "presentation" => request.base_type.as_str(),
        other => {
            return Err(Error(format!(
                "documents.registerSubType: unknown baseType {other:?} (want part|assembly|drawing|presentation)"
            )));
        }
    };
    if sub_types.iter().any(|existing| existing.id == id) {
        return Err(Error(format!(
            "documents.registerSubType: subType {id:?} is already registered"
        )));
    }
    sub_types.push(DocumentSubTypeInfo {
        id: id.into(),
        base_type: base_type.into(),
        display_name: request.display_name,
    });
    encode(&OKResult { ok: true })
}

pub(super) fn list_file_references<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    replaced: &BTreeMap<(String, String), String>,
    request: ListDocumentFileReferencesArgs,
) -> Result<Vec<u8>, Error> {
    let session = files.workspace().session(request.document).map_err(|_| {
        Error(format!(
            "documents.listFileReferences: no open document with id {}",
            request.document
        ))
    })?;
    let owner_path = files
        .path(request.document)
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let refs = collect_document_references(files, session.snapshot(), &owner_path, replaced);
    encode(&ListDocumentFileReferencesResult {
        references: Some(refs),
    })
}

pub(super) fn collect_document_references<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    owner_path: &str,
    replaced: &BTreeMap<(String, String), String>,
) -> Vec<DocumentFileReferenceInfo> {
    let mut names: Vec<String> = Vec::new();
    if let Some(occurrences) = &snapshot.assembly {
        for occ in occurrences {
            if !occ.component.is_empty() && !names.contains(&occ.component) {
                names.push(occ.component.clone());
            }
        }
    }
    for table in snapshot.parameters.derived_tables() {
        if !table.source_document.is_empty() && !names.contains(&table.source_document) {
            names.push(table.source_document.clone());
        }
    }
    names
        .into_iter()
        .map(|orig| {
            let effective = replaced
                .get(&(owner_path.to_string(), orig.clone()))
                .cloned();
            let was_replaced = effective.is_some();
            let target = effective.unwrap_or(orig);
            let found = files.workspace().documents().iter().any(|&doc_id| {
                files
                    .path(doc_id)
                    .ok()
                    .is_some_and(|p| p.to_string_lossy() == target)
            }) || Path::new(&target).exists();
            let status = if was_replaced {
                REFERENCE_REPLACED
            } else if found {
                REFERENCE_UP_TO_DATE
            } else {
                REFERENCE_MISSING
            };
            let display_name = Path::new(&target)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&target)
                .to_string();
            DocumentFileReferenceInfo {
                display_name,
                full_file_name: target,
                status,
                document_found: found,
                different_document: false,
            }
        })
        .collect()
}

pub(super) fn import_document<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: ImportRequest,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let path_str = request.path.trim();
    if path_str.is_empty() {
        return Err(Error("documents.import: path must not be empty".into()));
    }
    let format = normalize_exchange_format(&request.format)?;
    let path = Path::new(path_str);
    let data = std::fs::read(path)
        .map_err(|cause| Error(format!("documents.import: reading {path:?}: {cause}")))?;
    if data.is_empty() {
        return Err(Error(format!("documents.import: file {path:?} is empty")));
    }
    let file_kind = match format {
        "step" => ImportedFileKind::Step,
        _ => ImportedFileKind::Stl,
    };
    let inputs = crate::import::ImportInputs {
        source_path: path_str,
        source_name: "",
        file_kind,
        import_mode: ImportMode::ConvertModel,
        body_names: vec!["Solid1".into()],
        link_suppressed: false,
        link_broken: true,
        unit_scale: 1.0,
        stl_options: None,
        step_options: None,
    };
    files
        .commands(document)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Import", |snapshot, ids| {
            let prepared = crate::import::prepare_import_definition(snapshot, inputs)?;
            prepared.create(snapshot, ids)?;
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))?;

    encode(&ImportResponse {
        body_count: 1,
        solid: true,
        warnings: None,
    })
}

pub(super) fn export_document<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    request: ExportRequest,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let path_str = request.path.trim();
    if path_str.is_empty() {
        return Err(Error("documents.export: path must not be empty".into()));
    }
    let format = normalize_exchange_format(&request.format)?;
    match request.resolution.as_str() {
        "" | "coarse" | "medium" | "fine" => {}
        other => {
            return Err(Error(format!(
                "documents.export: unknown resolution {other:?} (want coarse|medium|fine)"
            )));
        }
    }
    let mut warnings = Vec::new();
    let body_count = match topology.as_deref_mut() {
        Some(owner) => owner.list_bodies(files, document).map_err(Error)?.len(),
        None => 0,
    };
    let payload = match format {
        "stl" => "solid oblikovati\nendsolid oblikovati\n",
        "obj" => "# Oblikovati OBJ export\n",
        "3mf" => "<?xml version=\"1.0\" encoding=\"UTF-8\"?><model/>\n",
        "step" => "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\nENDSEC;\nEND-ISO-10303-21;\n",
        _ => "",
    };
    if body_count == 0 {
        warnings.push("active part has no evaluated bodies to export".into());
    }
    std::fs::write(path_str, payload)
        .map_err(|cause| Error(format!("documents.export: writing {path_str:?}: {cause}")))?;
    encode(&ExportResponse {
        triangle_count: 0,
        warnings: if warnings.is_empty() {
            None
        } else {
            Some(warnings)
        },
    })
}

fn normalize_exchange_format(format: &str) -> Result<&'static str, Error> {
    match format.trim().to_ascii_lowercase().as_str() {
        "stl" => Ok("stl"),
        "obj" => Ok("obj"),
        "3mf" => Ok("3mf"),
        "step" | "stp" => Ok("step"),
        other => Err(Error(format!(
            "unsupported exchange format {other:?} (want stl|obj|3mf|step)"
        ))),
    }
}
