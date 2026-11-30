// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `browser.listPanes`, `browser.setPane`, and `browser.deletePane`.
use super::*;

pub(super) fn list_panes(panes: &[BrowserPaneSpec]) -> Result<Vec<u8>, Error> {
    encode(&ListBrowserPanesResult {
        panes: Some(panes.to_vec()),
    })
}

pub(super) fn set_pane(
    panes: &mut Vec<BrowserPaneSpec>,
    request: SetBrowserPaneArgs,
) -> Result<Vec<u8>, Error> {
    if request.pane.id.trim().is_empty() {
        return Err(Error("browser.setPane: pane id must not be empty".into()));
    }
    if request.pane.title.trim().is_empty() {
        return Err(Error(
            "browser.setPane: pane title must not be empty".into(),
        ));
    }
    if let Some(existing) = panes.iter_mut().find(|p| p.id == request.pane.id) {
        *existing = request.pane;
    } else {
        panes.push(request.pane);
    }
    encode(&OKResult { ok: true })
}

pub(super) fn delete_pane(
    panes: &mut Vec<BrowserPaneSpec>,
    request: DeleteBrowserPaneArgs,
) -> Result<Vec<u8>, Error> {
    let pos = panes
        .iter()
        .position(|p| p.id == request.id)
        .ok_or_else(|| {
            Error(format!(
                "browser.deletePane: no pane with id {:?}",
                request.id
            ))
        })?;
    panes.remove(pos);
    encode(&OKResult { ok: true })
}
