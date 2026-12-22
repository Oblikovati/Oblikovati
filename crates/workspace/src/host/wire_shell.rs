// SPDX-License-Identifier: GPL-2.0-only
//! WorkspaceHost bridge for keymap, marking menu, ribbon, scene gizmos, UI commands, and tabs (#4308).

use super::encode_wire_reply;
use crate::{
    session::OpenDocument, wire_extensions::WorkspaceWireExtensions,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    Error,
    types::{
        DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentId, DocumentKind};

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_RIBBON_LIST {
        return Some(ribbon_list(ws));
    }
    if WorkspaceWireExtensions::KEYMAP_METHODS.contains(&method) {
        return Some(dispatch_keymap(ws, method, request));
    }
    if WorkspaceWireExtensions::MARKING_MENU_METHODS.contains(&method) {
        return Some(dispatch_marking_menu(ws, method, request));
    }
    if let Some(reply) = try_ui_commands(ws, method, request) {
        return Some(reply);
    }
    try_scene_gizmos(ws, method, request)
}

fn ribbon_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc_type = ws.active_document().map(|doc| api_doc_type(doc.kind()));
    let key = WorkspaceWireExtensions::ribbon_key_for_document(doc_type);
    encode_wire_reply(&WorkspaceWireExtensions::list_ribbon(key))
}

fn api_doc_type(kind: DocumentKind) -> DocumentType {
    match kind {
        DocumentKind::Part => DOCUMENT_PART,
        DocumentKind::Assembly => DOCUMENT_ASSEMBLY,
        DocumentKind::Drawing => DOCUMENT_DRAWING,
        DocumentKind::Presentation => DOCUMENT_PRESENTATION,
    }
}

fn dispatch_keymap(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut candidate = ws.preferences.keymap.clone();
    let reply = WorkspaceWireExtensions::apply_keymap(&mut candidate, method, request)?;
    if method != METHOD_KEYMAP_LIST && method != METHOD_KEYMAP_EXPORT {
        ws.preferences.keymap = candidate;
    }
    Ok(reply)
}

fn dispatch_marking_menu(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut candidate = ws.preferences.marking_menus.clone();
    let reply = WorkspaceWireExtensions::apply_marking_menu(&mut candidate, method, request)?;
    if method == METHOD_UI_SET_MARKING_MENU {
        ws.preferences.marking_menus = candidate;
    }
    Ok(reply)
}

fn try_ui_commands(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let builtin = ws.repl.catalog().list().commands.unwrap_or_default();
    let in_tx = ws
        .active_document()
        .is_some_and(OpenDocument::in_transaction);
    let list_builtin = || Ok(builtin.clone());
    let query_tx = || in_tx;
    ws.wire_extensions
        .dispatch_ui_commands(&list_builtin, &query_tx, method, request)
}

fn try_scene_gizmos(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let tabs_snapshot: Vec<ViewTabInfo> = ws
        .documents
        .iter()
        .map(|(&id, doc)| ViewTabInfo {
            document: id.raw(),
            title: doc.display_name().to_owned(),
            active: ws.active_document_id() == Some(id),
            dirty: doc.is_dirty(),
        })
        .collect();
    let mut pending_activate: Option<u64> = None;
    let mut pending_close: Option<(u64, bool)> = None;
    let list_tabs = || Ok(tabs_snapshot.clone());
    let mut activate_tab = |doc_id: u64| -> Result<(), Error> {
        if !tabs_snapshot.iter().any(|t| t.document == doc_id) {
            return Err(Error(format!(
                "windows.activateTab: no open document with id {doc_id}"
            )));
        }
        pending_activate = Some(doc_id);
        Ok(())
    };
    let mut close_tab = |doc_id: u64, force: bool| -> Result<(), Error> {
        if !tabs_snapshot.iter().any(|t| t.document == doc_id) {
            return Err(Error(format!(
                "windows.closeTab: no open document with id {doc_id}"
            )));
        }
        pending_close = Some((doc_id, force));
        Ok(())
    };
    let reply = ws.wire_extensions.dispatch_scene_gizmos(
        &list_tabs,
        &mut activate_tab,
        &mut close_tab,
        method,
        request,
    )?;
    if let Some(raw_id) = pending_activate {
        let id = DocumentId::new(raw_id).map_err(|e| Error(e.to_string()));
        return Some(id.and_then(|doc_id| {
            ws.set_active_document(doc_id)
                .map_err(|e| Error(e.to_string()))?;
            reply
        }));
    }
    if let Some((raw_id, force)) = pending_close {
        let id = DocumentId::new(raw_id).map_err(|e| Error(e.to_string()));
        return Some(id.and_then(|doc_id| {
            ws.close_document(doc_id, force)
                .map_err(|e| Error(e.to_string()))?;
            reply
        }));
    }
    Some(reply)
}
