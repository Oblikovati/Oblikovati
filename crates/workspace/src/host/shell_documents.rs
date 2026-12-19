// SPDX-License-Identifier: GPL-2.0-only
//! Document-level shell extensions: close-all, batch-save, save-copy-as, properties,
//! display settings, and sketch settings wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{SketchSettings, Variant},
    wire::*,
};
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
    match method {
        METHOD_DOCUMENTS_CLOSE_ALL => Some(close_all(&mut ws.state, request)),
        METHOD_DOCUMENTS_BATCH_SAVE => Some(batch_save(ws, guids, version, request)),
        METHOD_DOCUMENTS_SAVE_COPY_AS => Some(save_copy_as(ws, guids, version, request)),
        _ => try_dispatch_state(&mut ws.state, method, request),
    }
}

fn try_dispatch_state(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_LIST_PROPERTIES => list_properties(ws, request),
        METHOD_DOCUMENTS_GET_PROPERTY => get_property(ws, request),
        METHOD_DOCUMENTS_SET_PROPERTY => set_property(ws, request),
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS => get_display_settings(ws, request),
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS => set_display_settings(ws, request),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => get_sketch_settings(ws, request),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => set_sketch_settings(ws, request),
        _ => return None,
    })
}

/// Resolve an optional document id (`0` means active document) for shell wire methods.
pub(super) fn resolve_document_id(
    ws: &WorkspaceState,
    raw: u64,
    method: &str,
) -> Result<DocumentId, Error> {
    if raw != 0 {
        let id = DocumentId::new(raw).map_err(|e| Error(e.to_string()))?;
        if ws.documents.contains_key(&id) {
            return Ok(id);
        }
        return Err(Error(format!(
            "{method}: document id {raw}: expected an open document id"
        )));
    }
    ws.active_document_id().ok_or_else(|| {
        Error(format!(
            "{method}: document id {raw} (no active document): expected an open active document"
        ))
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
    let results: Vec<BatchSaveItemResult> = args
        .items
        .unwrap_or_default()
        .iter()
        .map(|item| save_batch_item(ws, guids, version, item))
        .collect();
    let saved = results.iter().filter(|r| r.ok).count() as i64;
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
    let Ok(id) = DocumentId::new(item.document) else {
        return failed_batch_item(item, format!("document id {}: expected > 0", item.document));
    };
    let outcome = if item.target_file_name.is_empty() {
        ws.save_document(id, version, guids)
    } else {
        ws.save_document_as(id, Path::new(&item.target_file_name), version, guids)
    };
    match outcome {
        Ok(_) => ok_batch_item(item),
        Err(err) => failed_batch_item(item, err.to_string()),
    }
}

fn ok_batch_item(item: &BatchSaveItem) -> BatchSaveItemResult {
    BatchSaveItemResult {
        document: item.document,
        full_document_name: item.target_file_name.clone(),
        ok: true,
        error: String::new(),
        warnings: None,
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
    require_save_copy_target(&args.target_file_name)?;
    let id = resolve_document_id(&ws.state, args.document, METHOD_DOCUMENTS_SAVE_COPY_AS)?;
    ws.save_document_as(id, Path::new(&args.target_file_name), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&SaveDocumentResult {
        full_document_name: args.target_file_name,
        warnings: None,
    })
}

fn require_save_copy_target(target_file_name: &str) -> Result<(), Error> {
    if target_file_name.trim().is_empty() {
        return Err(Error(format!(
            "documents.saveCopyAs: targetFileName {target_file_name:?}: expected non-empty path"
        )));
    }
    Ok(())
}

fn list_properties(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListPropertiesArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_LIST_PROPERTIES, request)?;
    let id = resolve_document_id(ws, args.document, METHOD_DOCUMENTS_LIST_PROPERTIES)?;
    let mut props = builtin_document_properties(ws, id);
    if let Some(map) = ws.shell.stores.document_properties.get(&id) {
        for ((set, name), value) in map {
            props.retain(|p| !(p.set == *set && p.name == *name));
            props.push(property_info(set.clone(), name.clone(), value.clone()));
        }
    }
    encode_wire_reply(&ListPropertiesResult {
        properties: Some(props),
    })
}

fn builtin_document_properties(ws: &WorkspaceState, id: DocumentId) -> Vec<PropertyInfo> {
    let Some(doc) = ws.documents.get(&id) else {
        return Vec::new();
    };
    vec![property_info(
        "Summary".into(),
        "Title".into(),
        Variant {
            value: oblikovati_api::types::VariantValue::String(doc.display_name().to_owned()),
            unit: String::new(),
        },
    )]
}

fn property_info(set: String, name: String, value: Variant) -> PropertyInfo {
    PropertyInfo {
        set,
        name,
        value,
        from_parameter: String::new(),
    }
}

fn get_property(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_GET_PROPERTY, request)?;
    let id = resolve_document_id(ws, args.document, METHOD_DOCUMENTS_GET_PROPERTY)?;
    let value = lookup_property(ws, id, &args.set, &args.name).ok_or_else(|| {
        Error(format!(
            "documents.getProperty: property {:?}.{:?}: expected an existing document property",
            args.set, args.name
        ))
    })?;
    encode_wire_reply(&PropertyResult {
        property: property_info(args.set, args.name, value),
    })
}

fn lookup_property(ws: &WorkspaceState, id: DocumentId, set: &str, name: &str) -> Option<Variant> {
    if let Some(val) = ws
        .shell
        .stores
        .document_properties
        .get(&id)
        .and_then(|map| map.get(&(set.to_owned(), name.to_owned())))
    {
        return Some(val.clone());
    }
    builtin_document_properties(ws, id)
        .into_iter()
        .find(|p| p.set == set && p.name == name)
        .map(|p| p.value)
}

fn set_property(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetPropertyArgs = decode_wire_arguments(METHOD_DOCUMENTS_SET_PROPERTY, request)?;
    let id = resolve_document_id(ws, args.document, METHOD_DOCUMENTS_SET_PROPERTY)?;
    ws.shell
        .stores
        .document_properties
        .entry(id)
        .or_default()
        .insert((args.set.clone(), args.name.clone()), args.value.clone());
    encode_wire_reply(&PropertyResult {
        property: property_info(args.set, args.name, args.value),
    })
}

fn resolve_display_doc(ws: &WorkspaceState, raw: &str, method: &str) -> Result<DocumentId, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ws.active_document_id().ok_or_else(|| {
            Error(format!(
                "{method}: document id {raw:?} (no active document): expected an open active document"
            ))
        });
    }
    let parsed: u64 = trimmed.parse().map_err(|_| {
        Error(format!(
            "{method}: document id {trimmed:?}: expected unsigned integer document id"
        ))
    })?;
    resolve_document_id(ws, parsed, method)
}

fn get_display_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetDisplaySettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, request)?;
    let id = resolve_display_doc(ws, &args.document, METHOD_DOCUMENT_GET_DISPLAY_SETTINGS)?;
    let settings = ws
        .shell
        .stores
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
        .stores
        .document_display_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&args.settings)
}

fn get_sketch_settings(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, request)?;
    let id = resolve_document_id(ws, args.document, METHOD_DOCUMENT_GET_SKETCH_SETTINGS)?;
    let settings = ws
        .shell
        .stores
        .document_sketch_settings
        .get(&id)
        .cloned()
        .unwrap_or_else(SketchSettings::default);
    encode_wire_reply(&SketchSettingsResult { settings })
}

fn set_sketch_settings(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchSettingsArgs =
        decode_wire_arguments(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request)?;
    let id = resolve_document_id(ws, args.document, METHOD_DOCUMENT_SET_SKETCH_SETTINGS)?;
    ws.shell
        .stores
        .document_sketch_settings
        .insert(id, args.settings.clone());
    encode_wire_reply(&SketchSettingsResult {
        settings: args.settings,
    })
}
