// SPDX-License-Identifier: GPL-2.0-only
//! Take away what an add-in shows when the add-in stops (#4411, #4389).
//!
//! Each add-in has its own C entry of the host, thus a call from each of its threads has an owner.
//! The contract can close a panel by its ID. It can delete graphics only in the active document,
//! and it has no method that closes a question, thus the owner of the documents removes these.

use super::*;
use oblikovati_workspace::{AddInLeavings, AddInNotice, GraphicsOwners};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

/// The methods that show something or take it away. Only their requests are worth a second parse.
const SURFACE_METHODS: [&str; 23] = [
    METHOD_DOCKABLE_WINDOWS_SET,
    METHOD_DOCKABLE_WINDOWS_DELETE,
    METHOD_TASK_PANEL_SHOW,
    METHOD_TASK_PANEL_CLOSE,
    METHOD_DIALOGS_SHOW_MODAL,
    METHOD_DIALOGS_CLOSE_MODAL,
    METHOD_DIALOGS_SHOW_FILE_DIALOG,
    METHOD_MINI_TOOLBAR_SET,
    METHOD_MINI_TOOLBAR_REMOVE,
    METHOD_CLIENT_GRAPHICS_SET_LEGEND,
    METHOD_CLIENT_GRAPHICS_SET,
    METHOD_INTERACTION_GRAPHICS_UPDATE,
    METHOD_BROWSER_SET_PANE,
    METHOD_BROWSER_DELETE_PANE,
    METHOD_TRIAD_SHOW,
    METHOD_TRIAD_HIDE,
    METHOD_MANIPULATORS_SET,
    METHOD_MANIPULATORS_REMOVE,
    METHOD_UI_SET_CONTEXT_MENU,
    METHOD_PROGRESS_BEGIN,
    METHOD_PROGRESS_END,
    METHOD_PROMPTS_SHOW,
    METHOD_BALLOON_TIP_REGISTER,
];

/// How to take away one surface. The value is the same for each add-in that shows the surface.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Removal {
    /// A method of the contract and its JSON arguments.
    Call(&'static str, String),
    /// Only the owner of the documents can close it.
    Notice(AddInNotice),
}

/// What one accepted call did to the surfaces.
enum Change {
    Shown(Removal),
    Gone(Removal),
}

#[derive(Default)]
struct Shown {
    /// The last add-in that showed a surface owns it, thus the end of an earlier one does not
    /// close it.
    owners: BTreeMap<Removal, String>,
    graphics: GraphicsOwners<String>,
}

/// The panels, the questions, and the graphics that the add-ins show.
#[derive(Default)]
pub(super) struct OwnedSurfaces(Mutex<Shown>);

fn by_id(method: &'static str, id: &Value) -> Option<Removal> {
    let known = id.is_string() || id.is_i64();
    known.then(|| Removal::Call(method, json!({ "id": id }).to_string()))
}

/// The surface that `method` shows. The host gives the number of a progress bar in its `reply`.
fn shown_by(method: &str, request: &Value, reply: &[u8]) -> Option<Removal> {
    match method {
        METHOD_DOCKABLE_WINDOWS_SET => {
            by_id(METHOD_DOCKABLE_WINDOWS_DELETE, &request["window"]["id"])
        }
        METHOD_TASK_PANEL_SHOW => by_id(METHOD_TASK_PANEL_CLOSE, &request["panel"]["id"]),
        METHOD_DIALOGS_SHOW_MODAL => by_id(METHOD_DIALOGS_CLOSE_MODAL, &request["dialog"]["id"]),
        METHOD_MINI_TOOLBAR_SET => by_id(METHOD_MINI_TOOLBAR_REMOVE, &request["toolbar"]["id"]),
        METHOD_BROWSER_SET_PANE => by_id(METHOD_BROWSER_DELETE_PANE, &request["pane"]["id"]),
        METHOD_MANIPULATORS_SET => by_id(METHOD_MANIPULATORS_REMOVE, &request["id"]),
        METHOD_TRIAD_SHOW => Some(Removal::Call(METHOD_TRIAD_HIDE, "{}".into())),
        METHOD_PROGRESS_BEGIN => {
            let reply: Value = serde_json::from_slice(reply).unwrap_or_default();
            by_id(METHOD_PROGRESS_END, &reply["id"])
        }
        _ => AddInNotice::shown_by(method, request).map(Removal::Notice),
    }
}

/// The surface that `method` takes away.
fn closed_by(method: &str, request: &Value) -> Option<Removal> {
    const BY_ID: [&str; 7] = [
        METHOD_DOCKABLE_WINDOWS_DELETE,
        METHOD_TASK_PANEL_CLOSE,
        METHOD_DIALOGS_CLOSE_MODAL,
        METHOD_MINI_TOOLBAR_REMOVE,
        METHOD_BROWSER_DELETE_PANE,
        METHOD_MANIPULATORS_REMOVE,
        METHOD_PROGRESS_END,
    ];
    if method == METHOD_TRIAD_HIDE {
        return Some(Removal::Call(METHOD_TRIAD_HIDE, "{}".into()));
    }
    let method = BY_ID.into_iter().find(|closing| *closing == method)?;
    by_id(method, &request["id"])
}

/// A context menu without items is not there.
fn context_menu(request: &Value) -> Option<Change> {
    let (addin, kind) = (request["addin"].as_str()?, request["kind"].as_str()?);
    let empty = json!({"addin": addin, "kind": kind, "items": []});
    let removal = Removal::Call(METHOD_UI_SET_CONTEXT_MENU, empty.to_string());
    let items = request["items"].as_array();
    Some(match items.is_none_or(Vec::is_empty) {
        true => Change::Gone(removal),
        false => Change::Shown(removal),
    })
}

fn change(method: &str, request: &Value, reply: &[u8]) -> Option<Change> {
    if method == METHOD_UI_SET_CONTEXT_MENU {
        return context_menu(request);
    }
    let shown = shown_by(method, request, reply).map(Change::Shown);
    shown.or_else(|| closed_by(method, request).map(Change::Gone))
}

impl Shown {
    fn note(&mut self, owner: Option<&str>, change: Change) {
        match (change, owner) {
            (Change::Shown(removal), Some(owner)) => {
                self.owners.insert(removal, owner.to_owned());
            }
            // A surface that no add-in shows must stay when an add-in stops.
            (Change::Shown(removal), None) | (Change::Gone(removal), _) => {
                self.owners.remove(&removal);
            }
        }
    }

    fn take(&mut self, owner: &str) -> Vec<Removal> {
        let all = std::mem::take(&mut self.owners).into_iter();
        let (own, others): (BTreeMap<_, _>, BTreeMap<_, _>) = all.partition(|(_, by)| by == owner);
        self.owners = others;
        own.into_keys().collect()
    }
}

impl OwnedSurfaces {
    /// Remember who shows the surface of an accepted call. `owner` is `None` for a call that no
    /// add-in made.
    pub(super) fn note(&self, owner: Option<&str>, method: &str, (request, reply): (&[u8], &[u8])) {
        if !SURFACE_METHODS.contains(&method) {
            return;
        }
        let request: Value = serde_json::from_slice(request).unwrap_or_default();
        let mut shown = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(owner) = owner {
            shown.graphics.note(owner.to_owned(), method, &request);
        }
        if let Some(change) = change(method, &request, reply) {
            shown.note(owner, change);
        }
    }

    /// Take away all panels of `owner` and return what only the owner of the documents can remove.
    /// The desktop must still answer calls.
    pub(super) fn remove(&self, owner: &str, host: &impl Caller) -> AddInLeavings {
        let mut shown = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let graphics = shown.graphics.take(&[owner.to_owned()]);
        let own = shown.take(owner);
        drop(shown);
        let mut notices = Vec::new();
        for removal in own {
            match removal {
                // The person can have closed the panel, thus a refusal is normal.
                Removal::Call(method, request) => drop(host.call(method, request.as_bytes())),
                Removal::Notice(notice) => notices.push(notice),
            }
        }
        AddInLeavings { graphics, notices }
    }
}

#[cfg(test)]
mod tests;
