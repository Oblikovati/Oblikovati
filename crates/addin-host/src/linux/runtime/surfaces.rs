// SPDX-License-Identifier: GPL-2.0-only
//! Take away the panels and the graphics of an add-in when the add-in stops (#4411, #4389).
//!
//! Each add-in has its own C entry of the host, thus a call from each of its threads has an owner.
//! The contract can close a panel by its ID. It can delete graphics only in the active document,
//! thus the owner of the documents removes these.

use super::*;
use oblikovati_workspace::GraphicsOwners;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    sync::{Mutex, PoisonError},
};

/// The methods that show something. Only their requests are worth a second parse.
const SHOWING_METHODS: [&str; 11] = [
    METHOD_DOCKABLE_WINDOWS_SET,
    METHOD_TASK_PANEL_SHOW,
    METHOD_DIALOGS_SHOW_MODAL,
    METHOD_MINI_TOOLBAR_SET,
    METHOD_CLIENT_GRAPHICS_SET_LEGEND,
    METHOD_CLIENT_GRAPHICS_SET,
    METHOD_INTERACTION_GRAPHICS_UPDATE,
    METHOD_BROWSER_SET_PANE,
    METHOD_TRIAD_SHOW,
    METHOD_MANIPULATORS_SET,
    METHOD_UI_SET_CONTEXT_MENU,
];

/// How to take away one panel.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Removal {
    owner: String,
    method: &'static str,
    /// The JSON arguments of the method.
    request: String,
}

#[derive(Default)]
struct Shown {
    panels: BTreeSet<Removal>,
    graphics: GraphicsOwners<String>,
}

/// The panels and the graphics that the add-ins show.
#[derive(Default)]
pub(super) struct OwnedSurfaces(Mutex<Shown>);

/// The call that takes away what `method` shows; `None` for a method that shows nothing.
fn opposite(method: &str, request: &Value) -> Option<(&'static str, Value)> {
    let (removal, id) = match method {
        METHOD_DOCKABLE_WINDOWS_SET => (METHOD_DOCKABLE_WINDOWS_DELETE, &request["window"]["id"]),
        METHOD_TASK_PANEL_SHOW => (METHOD_TASK_PANEL_CLOSE, &request["panel"]["id"]),
        METHOD_DIALOGS_SHOW_MODAL => (METHOD_DIALOGS_CLOSE_MODAL, &request["dialog"]["id"]),
        METHOD_MINI_TOOLBAR_SET => (METHOD_MINI_TOOLBAR_REMOVE, &request["toolbar"]["id"]),
        METHOD_BROWSER_SET_PANE => (METHOD_BROWSER_DELETE_PANE, &request["pane"]["id"]),
        METHOD_MANIPULATORS_SET => (METHOD_MANIPULATORS_REMOVE, &request["id"]),
        METHOD_UI_SET_CONTEXT_MENU => {
            let (addin, kind) = (request["addin"].as_str()?, request["kind"].as_str()?);
            let empty = json!({"addin": addin, "kind": kind, "items": []});
            return Some((METHOD_UI_SET_CONTEXT_MENU, empty));
        }
        METHOD_TRIAD_SHOW => return Some((METHOD_TRIAD_HIDE, json!({}))),
        _ => return None,
    };
    Some((removal, json!({"id": id.as_str()?})))
}

impl OwnedSurfaces {
    /// Remember that `owner` made the panel or the graphics of an accepted call.
    pub(super) fn note(&self, owner: &str, method: &str, request: &[u8]) {
        if !SHOWING_METHODS.contains(&method) {
            return;
        }
        let request: Value = serde_json::from_slice(request).unwrap_or_default();
        let mut shown = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        shown.graphics.note(owner.to_owned(), method, &request);
        let Some((method, request)) = opposite(method, &request) else {
            return;
        };
        shown.panels.insert(Removal {
            owner: owner.to_owned(),
            method,
            request: request.to_string(),
        });
    }

    /// Take away all panels of `owner` and return its graphics. The desktop must still answer
    /// calls.
    pub(super) fn remove(&self, owner: &str, host: &impl Caller) -> GraphicsOwners<String> {
        let mut shown = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let left = shown.graphics.take(&[owner.to_owned()]);
        let all = std::mem::take(&mut shown.panels);
        let (own, others): (BTreeSet<_>, BTreeSet<_>) =
            all.into_iter().partition(|one| one.owner == owner);
        shown.panels = others;
        drop(shown);
        for panel in own {
            // The add-in or the person can have closed the panel, thus a refusal is normal.
            let _ = host.call(panel.method, panel.request.as_bytes());
        }
        left
    }
}

#[cfg(test)]
mod tests;
