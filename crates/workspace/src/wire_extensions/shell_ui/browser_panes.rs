// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `browser.listPanes`, `browser.setPane`, and `browser.deletePane`.

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};

/// Add-in browser pane methods wired on `WorkspaceHost` and `FileHost`.
pub(crate) const BROWSER_METHODS: [&str; 3] = [
    METHOD_BROWSER_LIST_PANES,
    METHOD_BROWSER_SET_PANE,
    METHOD_BROWSER_DELETE_PANE,
];

/// Headless add-in browser pane registry state.
#[derive(Default)]
pub(crate) struct BrowserPanesState {
    panes: Vec<BrowserPaneSpec>,
}

impl BrowserPanesState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_BROWSER_LIST_PANES => Some(encode(&ListBrowserPanesResult {
                panes: Some(self.panes.clone()),
            })),
            METHOD_BROWSER_SET_PANE => Some(self.set_pane(request)),
            METHOD_BROWSER_DELETE_PANE => Some(self.delete_pane(request)),
            _ => None,
        }
    }

    fn set_pane(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let req: SetBrowserPaneArgs = decode(METHOD_BROWSER_SET_PANE, request)?;
        if req.pane.id.trim().is_empty() {
            return Err(Error("browser.setPane: pane id must not be empty".into()));
        }
        if req.pane.title.trim().is_empty() {
            return Err(Error(
                "browser.setPane: pane title must not be empty".into(),
            ));
        }
        if let Some(existing) = self.panes.iter_mut().find(|p| p.id == req.pane.id) {
            *existing = req.pane;
        } else {
            self.panes.push(req.pane);
        }
        encode(&OKResult { ok: true })
    }

    fn delete_pane(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let req: DeleteBrowserPaneArgs = decode(METHOD_BROWSER_DELETE_PANE, request)?;
        let pos = self
            .panes
            .iter()
            .position(|p| p.id == req.id)
            .ok_or_else(|| Error(format!("browser.deletePane: no pane with id {:?}", req.id)))?;
        self.panes.remove(pos);
        encode(&OKResult { ok: true })
    }
}
