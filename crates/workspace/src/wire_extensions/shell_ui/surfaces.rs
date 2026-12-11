// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `dockableWindows.*`,
//! `taskPanel.*`, `miniToolbar.*`, and `dialogs.*` (#4217).

use super::surfaces_ext::{
    append_dockable_log, normalize_task_panel, patch_dockable_controls, validate_modal_spec,
};
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};

/// Dockable-window surface methods wired on `FileHost`.
pub const DOCKABLE_WINDOW_METHODS: [&str; 8] = [
    METHOD_DOCKABLE_WINDOWS_SET,
    METHOD_DOCKABLE_WINDOWS_SET_VISIBLE,
    METHOD_DOCKABLE_WINDOWS_SET_VALUE,
    METHOD_DOCKABLE_WINDOWS_SET_REFERENCES,
    METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS,
    METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
    METHOD_DOCKABLE_WINDOWS_DELETE,
    METHOD_DOCKABLE_WINDOWS_LIST,
];

/// Modal task-panel methods wired on `FileHost`.
pub const TASK_PANEL_METHODS: [&str; 3] = [
    METHOD_TASK_PANEL_SHOW,
    METHOD_TASK_PANEL_UPDATE,
    METHOD_TASK_PANEL_CLOSE,
];

/// In-canvas mini-toolbar methods wired on `FileHost`.
pub const MINI_TOOLBAR_METHODS: [&str; 4] = [
    METHOD_MINI_TOOLBAR_SET,
    METHOD_MINI_TOOLBAR_UPDATE,
    METHOD_MINI_TOOLBAR_REMOVE,
    METHOD_MINI_TOOLBAR_LIST,
];

/// Host file/web/modal dialog methods wired on `FileHost`.
pub const DIALOG_METHODS: [&str; 7] = [
    METHOD_DIALOGS_SHOW_FILE_DIALOG,
    METHOD_DIALOGS_SHOW_WEB_DIALOG,
    METHOD_DIALOGS_CLOSE_WEB_DIALOG,
    METHOD_DIALOGS_LIST_WEB_VIEWS,
    METHOD_DIALOGS_SHOW_MODAL,
    METHOD_DIALOGS_UPDATE_MODAL,
    METHOD_DIALOGS_CLOSE_MODAL,
];

/// Headless state for dockable windows, task panels, mini-toolbars, and dialogs.
#[derive(Default)]
pub(crate) struct SurfacesState {
    dockable_windows: Vec<DockableWindowSpec>,
    task_panels: Vec<TaskPanelSpec>,
    mini_toolbars: Vec<MiniToolbarSpec>,
    file_dialogs: Vec<ShowFileDialogArgs>,
    web_dialogs: Vec<WebDialogSpec>,
    modal_dialogs: Vec<ModalDialogSpec>,
}

impl SurfacesState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_DOCKABLE_WINDOWS_SET => Some(self.set_dockable_window(request)),
            METHOD_DOCKABLE_WINDOWS_SET_VISIBLE => Some(self.set_dockable_window_visible(request)),
            METHOD_DOCKABLE_WINDOWS_SET_VALUE => Some(self.set_dockable_window_value(request)),
            METHOD_DOCKABLE_WINDOWS_SET_REFERENCES => {
                Some(self.set_dockable_window_references(request))
            }
            METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS => {
                Some(self.patch_dockable_window_controls(request))
            }
            METHOD_DOCKABLE_WINDOWS_APPEND_LOG => Some(self.append_dockable_window_log(request)),
            METHOD_DOCKABLE_WINDOWS_DELETE => Some(self.delete_dockable_window(request)),
            METHOD_DOCKABLE_WINDOWS_LIST => Some(encode(&ListDockableWindowsResult {
                windows: Some(self.dockable_windows.clone()),
            })),
            METHOD_TASK_PANEL_SHOW => Some(self.show_task_panel(request)),
            METHOD_TASK_PANEL_UPDATE => Some(self.update_task_panel(request)),
            METHOD_TASK_PANEL_CLOSE => Some(self.close_task_panel(request)),
            METHOD_MINI_TOOLBAR_SET => Some(self.set_mini_toolbar(request)),
            METHOD_MINI_TOOLBAR_UPDATE => Some(self.update_mini_toolbar(request)),
            METHOD_MINI_TOOLBAR_REMOVE => Some(self.remove_mini_toolbar(request)),
            METHOD_MINI_TOOLBAR_LIST => Some(encode(&ListMiniToolbarsResult {
                toolbars: Some(self.mini_toolbars.clone()),
            })),
            METHOD_DIALOGS_SHOW_FILE_DIALOG => Some(self.show_file_dialog(request)),
            METHOD_DIALOGS_SHOW_WEB_DIALOG => Some(self.show_web_dialog(request)),
            METHOD_DIALOGS_CLOSE_WEB_DIALOG => Some(self.close_web_dialog(request)),
            METHOD_DIALOGS_LIST_WEB_VIEWS => Some(encode(&ListWebViewsResult {
                views: Some(self.web_dialogs.clone()),
            })),
            METHOD_DIALOGS_SHOW_MODAL => Some(self.show_modal_dialog(request)),
            METHOD_DIALOGS_UPDATE_MODAL => Some(self.update_modal_dialog(request)),
            METHOD_DIALOGS_CLOSE_MODAL => Some(self.close_modal_dialog(request)),
            _ => None,
        }
    }

    fn set_dockable_window(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetDockableWindowArgs = decode(METHOD_DOCKABLE_WINDOWS_SET, request)?;
        if args.window.id.trim().is_empty() || args.window.title.trim().is_empty() {
            return Err(Error(
                "dockableWindows.set: id and title are required".into(),
            ));
        }
        if let Some(existing) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == args.window.id)
        {
            *existing = args.window;
        } else {
            self.dockable_windows.push(args.window);
        }
        encode(&OKResult { ok: true })
    }

    fn set_dockable_window_visible(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetDockableWindowVisibleArgs =
            decode(METHOD_DOCKABLE_WINDOWS_SET_VISIBLE, request)?;
        let window = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == args.id)
            .ok_or_else(|| {
                Error(format!(
                    "dockableWindows.setVisible: unknown dockable window {:?}",
                    args.id
                ))
            })?;
        window.visible = args.visible;
        encode(&OKResult { ok: true })
    }

    fn set_dockable_window_value(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetDockableWindowValueArgs = decode(METHOD_DOCKABLE_WINDOWS_SET_VALUE, request)?;
        if let Some(window) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == args.window_id)
            && let Some(controls) = window.controls.as_mut()
        {
            update_control_value(controls, &args.control_id, &args.value);
        }
        encode(&OKResult { ok: true })
    }

    fn set_dockable_window_references(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetDockableWindowReferencesArgs =
            decode(METHOD_DOCKABLE_WINDOWS_SET_REFERENCES, request)?;
        let rows: Vec<PanelReferenceRow> = args
            .refs
            .unwrap_or_default()
            .into_iter()
            .map(|ref_id| PanelReferenceRow {
                label: ref_id.clone(),
                ref_: ref_id,
            })
            .collect();
        if let Some(window) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == args.window_id)
            && let Some(controls) = window.controls.as_mut()
        {
            update_control_refs(controls, &args.control_id, &rows);
        }
        encode(&OKResult { ok: true })
    }

    fn patch_dockable_window_controls(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: PatchDockableWindowControlsArgs =
            decode(METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, request)?;
        patch_dockable_controls(&mut self.dockable_windows, args)?;
        encode(&OKResult { ok: true })
    }

    fn append_dockable_window_log(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: AppendDockableWindowLogArgs =
            decode(METHOD_DOCKABLE_WINDOWS_APPEND_LOG, request)?;
        append_dockable_log(&mut self.dockable_windows, args)?;
        encode(&OKResult { ok: true })
    }

    fn delete_dockable_window(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DeleteDockableWindowArgs = decode(METHOD_DOCKABLE_WINDOWS_DELETE, request)?;
        let before = self.dockable_windows.len();
        self.dockable_windows.retain(|item| item.id != args.id);
        if self.dockable_windows.len() == before {
            return Err(Error(format!(
                "dockableWindows.delete: unknown dockable window {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn show_task_panel(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut args: ShowTaskPanelArgs = decode(METHOD_TASK_PANEL_SHOW, request)?;
        if args.panel.id.trim().is_empty() || args.panel.title.trim().is_empty() {
            return Err(Error("taskPanel.show: id and title are required".into()));
        }
        normalize_task_panel(&mut args.panel);
        if let Some(existing) = self
            .task_panels
            .iter_mut()
            .find(|item| item.id == args.panel.id)
        {
            *existing = args.panel;
        } else {
            self.task_panels.push(args.panel);
        }
        encode(&OKResult { ok: true })
    }

    fn update_task_panel(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut args: UpdateTaskPanelArgs = decode(METHOD_TASK_PANEL_UPDATE, request)?;
        if args.panel.id.trim().is_empty() {
            return Err(Error("taskPanel.update: id is required".into()));
        }
        normalize_task_panel(&mut args.panel);
        let existing = self
            .task_panels
            .iter_mut()
            .find(|item| item.id == args.panel.id)
            .ok_or_else(|| {
                Error(format!(
                    "taskPanel.update: unknown task panel {:?}",
                    args.panel.id
                ))
            })?;
        if args.panel.title.trim().is_empty() {
            args.panel.title = existing.title.clone();
        }
        *existing = args.panel;
        encode(&OKResult { ok: true })
    }

    fn close_task_panel(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: CloseTaskPanelArgs = decode(METHOD_TASK_PANEL_CLOSE, request)?;
        let before = self.task_panels.len();
        self.task_panels.retain(|item| item.id != args.id);
        if self.task_panels.len() == before {
            return Err(Error(format!(
                "taskPanel.close: unknown task panel {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn set_mini_toolbar(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetMiniToolbarArgs = decode(METHOD_MINI_TOOLBAR_SET, request)?;
        if args.toolbar.id.trim().is_empty() {
            return Err(Error("miniToolbar.set: id is required".into()));
        }
        if let Some(existing) = self
            .mini_toolbars
            .iter_mut()
            .find(|item| item.id == args.toolbar.id)
        {
            *existing = args.toolbar;
        } else {
            self.mini_toolbars.push(args.toolbar);
        }
        encode(&OKResult { ok: true })
    }

    fn update_mini_toolbar(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: UpdateMiniToolbarArgs = decode(METHOD_MINI_TOOLBAR_UPDATE, request)?;
        let toolbar = self
            .mini_toolbars
            .iter_mut()
            .find(|item| item.id == args.id)
            .ok_or_else(|| {
                Error(format!(
                    "miniToolbar.update: unknown mini-toolbar {:?}",
                    args.id
                ))
            })?;
        toolbar.controls = args.controls;
        encode(&OKResult { ok: true })
    }

    fn remove_mini_toolbar(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RemoveMiniToolbarArgs = decode(METHOD_MINI_TOOLBAR_REMOVE, request)?;
        let before = self.mini_toolbars.len();
        self.mini_toolbars.retain(|item| item.id != args.id);
        if self.mini_toolbars.len() == before {
            return Err(Error(format!(
                "miniToolbar.remove: unknown mini-toolbar {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn show_file_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ShowFileDialogArgs = decode(METHOD_DIALOGS_SHOW_FILE_DIALOG, request)?;
        if args.id.trim().is_empty() {
            return Err(Error("dialogs.showFileDialog: id is required".into()));
        }
        self.file_dialogs.push(args);
        encode(&OKResult { ok: true })
    }

    fn show_web_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ShowWebDialogArgs = decode(METHOD_DIALOGS_SHOW_WEB_DIALOG, request)?;
        if args.dialog.id.trim().is_empty()
            || args.dialog.title.trim().is_empty()
            || args.dialog.url.trim().is_empty()
        {
            return Err(Error(
                "dialogs.showWebDialog: id, title, and url are required".into(),
            ));
        }
        if let Some(existing) = self
            .web_dialogs
            .iter_mut()
            .find(|item| item.id == args.dialog.id)
        {
            *existing = args.dialog;
        } else {
            self.web_dialogs.push(args.dialog);
        }
        encode(&OKResult { ok: true })
    }

    fn close_web_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: CloseWebDialogArgs = decode(METHOD_DIALOGS_CLOSE_WEB_DIALOG, request)?;
        let before = self.web_dialogs.len();
        self.web_dialogs.retain(|item| item.id != args.id);
        if self.web_dialogs.len() == before {
            return Err(Error(format!(
                "dialogs.closeWebDialog: unknown web dialog {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn show_modal_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut args: ShowModalDialogArgs = decode(METHOD_DIALOGS_SHOW_MODAL, request)?;
        validate_modal_spec(METHOD_DIALOGS_SHOW_MODAL, &mut args.dialog, true)?;
        if let Some(existing) = self
            .modal_dialogs
            .iter_mut()
            .find(|item| item.id == args.dialog.id)
        {
            *existing = args.dialog;
        } else {
            self.modal_dialogs.push(args.dialog);
        }
        encode(&OKResult { ok: true })
    }

    fn update_modal_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut args: UpdateModalDialogArgs = decode(METHOD_DIALOGS_UPDATE_MODAL, request)?;
        validate_modal_spec(METHOD_DIALOGS_UPDATE_MODAL, &mut args.dialog, false)?;
        let existing = self
            .modal_dialogs
            .iter_mut()
            .find(|item| item.id == args.dialog.id)
            .ok_or_else(|| {
                Error(format!(
                    "dialogs.updateModal: unknown modal dialog {:?}",
                    args.dialog.id
                ))
            })?;
        if args.dialog.title.trim().is_empty() {
            args.dialog.title = existing.title.clone();
        }
        *existing = args.dialog;
        encode(&OKResult { ok: true })
    }

    fn close_modal_dialog(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: CloseModalDialogArgs = decode(METHOD_DIALOGS_CLOSE_MODAL, request)?;
        let before = self.modal_dialogs.len();
        self.modal_dialogs.retain(|item| item.id != args.id);
        if self.modal_dialogs.len() == before {
            return Err(Error(format!(
                "dialogs.closeModal: unknown modal dialog {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }
}

fn update_control_value(controls: &mut [PanelControlSpec], control_id: &str, value: &str) {
    for control in controls {
        if control.id == control_id {
            control.value = value.into();
        }
        if let Some(children) = control.children.as_mut() {
            update_control_value(children, control_id, value);
        }
    }
}

fn update_control_refs(
    controls: &mut [PanelControlSpec],
    control_id: &str,
    rows: &[PanelReferenceRow],
) {
    for control in controls {
        if control.id == control_id {
            control.rows = (!rows.is_empty()).then(|| rows.to_vec());
        }
        if let Some(children) = control.children.as_mut() {
            update_control_refs(children, control_id, rows);
        }
    }
}
