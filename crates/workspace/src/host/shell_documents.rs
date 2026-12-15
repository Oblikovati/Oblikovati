// SPDX-License-Identifier: GPL-2.0-only
//! Document-level shell extensions: close-all, batch-save, save-copy-as, properties,
//! display settings, and sketch settings wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::SketchSettings, wire::*};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_CLOSE_ALL,
    METHOD_DOCUMENTS_BATCH_SAVE,
    METHOD_DOCUMENTS_SAVE_COPY_AS,
    METHOD_DOCUMENTS_LIST_PROPERTIES,
    METHOD_DOCUMENTS_GET_PROPERTY,
    METHOD_DOCUMENTS_SET_PROPERTY,
    METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_CLOSE_ALL => close_all(&mut ws.state, request),
        METHOD_DOCUMENTS_BATCH_SAVE => batch_save(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE_COPY_AS => save_copy_as(ws, guids, version, request),
        METHOD_DOCUMENTS_LIST_PROPERTIES => list_properties(&ws.state, request),
        METHOD_DOCUMENTS_GET_PROPERTY => get_property(&ws.state, request),
        METHOD_DOCUMENTS_SET_PROPERTY => set_property(&mut ws.state, request),
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS => get_display_settings(&ws.state, request),
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS => set_display_settings(&mut ws.state, request),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => get_sketch_settings(&ws.state, request),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => set_sketch_settings(&mut ws.state, request),
        _ => return None,
    })
}

fn close_all(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseAllDocumentsArgs = decode_wire_arguments(METHOD_DOCUMENTS_CLOSE_ALL, request)?;
    let ids: Vec<DocumentId> = ws.documents.keys().copied().collect();
    let mut closed = 0_i64;
    for id in ids {
        ws.close_document(id, args.force)
            .map_err(|e| Error(e.to_string()))?;
        closed += 1;
    }
    encode_wire_reply(&CloseDocumentsResult {
        closed,
        warnings: None,
    })
}

fn batch_save<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BatchSaveArgs = decode_wire_arguments(METHOD_DOCUMENTS_BATCH_SAVE, request)?;
    let mut results = Vec::new();
    let mut saved = 0_i64;
    for item in args.items.unwrap_or_default() {
        let res = save_batch_item(ws, guids, version, &item);
        if res.ok {
            saved += 1;
        }
        results.push(res);
    }
    encode_wire_reply(&BatchSaveResult {
        saved,
        results: Some(results),
    })
}

fn save_batch_item<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    item: &BatchSaveItem,
) -> BatchSaveItemResult {
    let id = match DocumentId::new(item.document) {
        Ok(id) => id,
        Err(err) => return failed_batch_item(item, err.to_string()),
    };
    let outcome = if item.target_file_name.is_empty() {
        ws.save_document(id, version, guids)
    } else {
        ws.save_document_as(id, Path::new(&item.target_file_name), version, guids)
    };
    match outcome {
        Ok(_) => BatchSaveItemResult {
            document: item.document,
            full_document_name: item.target_file_name.clone(),
            ok: true,
            error: String::new(),
            warnings: None,
        },
        Err(err) => failed_batch_item(item, err.to_string()),
    }
}

fn failed_batch_item(item: &BatchSaveItem, error: String) -> BatchSaveItemResult {
    BatchSaveItemResult {
        document: item.document,
        full_document_name: item.target_file_name.clone(),
        ok: false,
        error,
        warnings: None,
    }
}

fn save_copy_as<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveCopyAsArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE_COPY_AS, request)?;
    if args.target_file_name.trim().is_empty() {
        return Err(Error(
            "documents.saveCopyAs: targetFileName must not be empty".into(),
        ));
    }
    let id = resolve_doc_id(&ws.state, args.document, METHOD_DOCUMENTS_SAVE_COPY_AS)?;
    ws.save_document_as(id, Path::new(&args.target_file_name), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&SaveDocumentResult {
        full_document_name: args.target_file_name,
        warnings: None,
    })
}

fn resolve_doc_id(ws: &WorkspaceState, raw: u64, method: &str) -> Result<DocumentId, Error> {
    if raw != 0 {
        let id = DocumentId::new(raw).map_err(|e| Error(e.to_string()))?;
        if ws.documents.contains_key(&id) {
            return Ok(id);
        }
        return Err(Error(format!("{method}: unknown document id {raw}")));
    }
    ws.active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))
}

fn list_properties(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListPropertiesArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_PROPERTIES, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENTS_LIST_PROPERTIES)?;
    let props = ws
        .shell
        .document_properties
        .get(&id)
        .map(|map| {
            map.iter()
                .map(|((set, name), value)| PropertyInfo {
                    set: set.clone(),
                    name: name.clone(),
                    value: value.clone(),
                    from_parameter: String::new(),
                })
                .collect()
        })
        .unwrap_or_default();
    encode_wire_reply(&ListPropertiesResult {
        properties: Some(props),
    })
}

fn get_property(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_GET_PROPERTY, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENTS_GET_PROPERTY)?;
    let value = ws
        .shell
        .document_properties
        .get(&id)
        .and_then(|map| map.get(&(args.set.clone(), args.name.clone())))
        .cloned()
        .ok_or_else(|| {
            Error(format!(
                "documents.getProperty: property {:?}.{:?} not found",
                args.set, args.name
            ))
        })?;
    encode_wire_reply(&PropertyResult {
        property: PropertyInfo {
            set: args.set,
            name: args.name,
            value,
            from_parameter: String::new(),
        },
    })
}

fn set_property(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_SET_PROPERTY, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENTS_SET_PROPERTY)?;
    ws.shell
        .document_properties
        .entry(id)
        .or_default()
        .insert((args.set.clone(), args.name.clone()), args.value.clone());
    encode_wire_reply(&PropertyResult {
        property: PropertyInfo {
            set: args.set,
            name: args.name,
            value: args.value,
            from_parameter: String::new(),
        },
    })
}

fn resolve_display_doc(ws: &WorkspaceState, raw: &str, method: &str) -> Result<DocumentId, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ws
            .active_document_id()
            .ok_or_else(|| Error(format!("{method}: no active document")));
    }
    let parsed: u64 = trimmed
        .parse()
        .map_err(|_| Error(format!("{method}: invalid document id {trimmed:?}")))?;
    resolve_doc_id(ws, parsed, method)
}

fn get_display_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_GET_DISPLAY_SETTINGS)?;
    let settings = ws
        .shell
        .document_display_settings
        .get(&id)
        .cloned()
        .unwrap_or_default();
    encode_wire_reply(&settings)
}

fn set_display_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_SET_DISPLAY_SETTINGS)?;
    ws.shell
        .document_display_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&args.settings)
}

fn get_sketch_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENT_GET_SKETCH_SETTINGS)?;
    let settings = ws
        .shell
        .document_sketch_settings
        .get(&id)
        .cloned()
        .unwrap_or_else(SketchSettings::default);
    encode_wire_reply(&SketchSettingsResult { settings })
}

fn set_sketch_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request)?;
    let id = resolve_doc_id(ws, args.document, METHOD_DOCUMENT_SET_SKETCH_SETTINGS)?;
    ws.shell
        .document_sketch_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&SketchSettingsResult {
        settings: args.settings,
    })
}
