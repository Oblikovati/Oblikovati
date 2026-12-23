// SPDX-License-Identifier: GPL-2.0-only
//! Session state and wire handlers for `miniToolbar.*` and for the file and web dialogs of
//! `dialogs.*` (#4217).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};

/// In-canvas mini-toolbar methods.
pub const MINI_TOOLBAR_METHODS: [&str; 4] = [
    METHOD_MINI_TOOLBAR_SET,
    METHOD_MINI_TOOLBAR_UPDATE,
    METHOD_MINI_TOOLBAR_REMOVE,
    METHOD_MINI_TOOLBAR_LIST,
];

/// Host file and web dialog methods.
pub const DIALOG_METHODS: [&str; 4] = [
    METHOD_DIALOGS_SHOW_FILE_DIALOG,
    METHOD_DIALOGS_SHOW_WEB_DIALOG,
    METHOD_DIALOGS_CLOSE_WEB_DIALOG,
    METHOD_DIALOGS_LIST_WEB_VIEWS,
];

/// State of the mini-toolbars and of the file and web dialogs.
#[derive(Default)]
pub(crate) struct SurfacesState {
    mini_toolbars: Vec<MiniToolbarSpec>,
    file_dialogs: Vec<ShowFileDialogArgs>,
    web_dialogs: Vec<WebDialogSpec>,
}

impl SurfacesState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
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
            _ => None,
        }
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
}
