// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3D UI/host/shell `Oblikovati.API` delegation onto `WorkspaceWireExtensions` (#4217, #4308).

pub mod command_line;
pub mod legacy_misc;

use crate::brep_host::TransientBrepStore;
use oblikovati_api::{Error, wire::ViewTabInfo};
use oblikovati_model::{identity::GuidSource, keymap::Keymap};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use oblikovati_workspace::WorkspaceWireExtensions;

/// Thin `FileHost` shell bridge holding only the remaining legacy command-line state.
#[derive(Default)]
pub(crate) struct ShellUiState {
    legacy_misc: legacy_misc::LegacyShellMiscState,
}

impl ShellUiState {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        wire_ext: &mut WorkspaceWireExtensions,
        files: &mut FileWorkspace<O, W, F>,
        source: &mut dyn GuidSource,
        version: &str,
        transient_brep: &mut TransientBrepStore<'_>,
        keymap: Option<&Keymap>,
        has_injected_sketch_prefs: bool,
        has_injected_part_prefs: bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        let reply = wire_ext
            .dispatch_shell_ui_core(method, request)
            .or_else(|| dispatch_ui_commands(wire_ext, files, method, request))
            .or_else(|| dispatch_scene_gizmos(wire_ext, files, source, version, method, request))
            .or_else(|| {
                self.legacy_misc
                    .dispatch(files, transient_brep, keymap, method, request)
            })
            .or_else(|| {
                wire_ext.dispatch_options(
                    has_injected_sketch_prefs,
                    has_injected_part_prefs,
                    method,
                    request,
                )
            });
        if let Some(ref outcome) = reply {
            match outcome {
                Ok(_) => wire_ext.record_log("info", method, true, String::new()),
                Err(err) => wire_ext.record_log("error", method, false, err.0.clone()),
            }
        }
        reply
    }
}

fn dispatch_ui_commands<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    wire_ext: &mut WorkspaceWireExtensions,
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let builtin = || {
        let document = files
            .workspace()
            .active_document()
            .map(|id| files.document_type(id))
            .transpose()
            .map_err(|error| Error(error.to_string()))?;
        let key = WorkspaceWireExtensions::ribbon_key_for_document(document);
        Ok(WorkspaceWireExtensions::list_ribbon_commands(key)
            .commands
            .unwrap_or_default())
    };
    let in_tx = || {
        files
            .workspace()
            .active_document()
            .and_then(|id| files.workspace().session(id).ok())
            .is_some_and(|session| session.in_transaction())
    };
    wire_ext.dispatch_ui_commands(&builtin, &in_tx, method, request)
}

fn dispatch_scene_gizmos<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    wire_ext: &mut WorkspaceWireExtensions,
    files: &mut FileWorkspace<O, W, F>,
    source: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let tabs_snapshot = collect_tabs(files);
    let mut pending_activate: Option<u64> = None;
    let mut pending_close: Option<(u64, bool)> = None;
    let list_tabs = || tabs_snapshot.clone();
    let mut activate_tab = |doc_id: u64| -> Result<(), Error> {
        let Ok(ref tabs) = tabs_snapshot else {
            return Err(Error("windows.activateTab: tab query failed".into()));
        };
        if !tabs.iter().any(|t| t.document == doc_id) {
            return Err(Error(format!(
                "windows.activateTab: no open document with id {doc_id}"
            )));
        }
        pending_activate = Some(doc_id);
        Ok(())
    };
    let mut close_tab = |doc_id: u64, force: bool| -> Result<(), Error> {
        let Ok(ref tabs) = tabs_snapshot else {
            return Err(Error("windows.closeTab: tab query failed".into()));
        };
        if !tabs.iter().any(|t| t.document == doc_id) {
            return Err(Error(format!(
                "windows.closeTab: no open document with id {doc_id}"
            )));
        }
        pending_close = Some((doc_id, force));
        Ok(())
    };
    let reply = wire_ext.dispatch_scene_gizmos(
        &list_tabs,
        &mut activate_tab,
        &mut close_tab,
        method,
        request,
    )?;
    if let Some(doc_id) = pending_activate {
        return Some(
            files
                .activate(doc_id)
                .map_err(|e| Error(e.to_string()))
                .and(reply),
        );
    }
    if let Some((doc_id, force)) = pending_close {
        let outcome = if force {
            files.close_discarding_changes(doc_id)
        } else {
            files.close_saving_changes(doc_id, version, source)
        };
        return Some(outcome.map_err(|e| Error(e.to_string())).and(reply));
    }
    Some(reply)
}

fn collect_tabs<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<ViewTabInfo>, Error> {
    let mut tabs = Vec::new();
    for id in files.workspace().documents() {
        let info = files
            .document_info(*id)
            .map_err(|error| Error(error.to_string()))?;
        tabs.push(ViewTabInfo {
            document: info.id,
            title: info.name,
            active: info.active,
            dirty: info.dirty,
        });
    }
    Ok(tabs)
}
