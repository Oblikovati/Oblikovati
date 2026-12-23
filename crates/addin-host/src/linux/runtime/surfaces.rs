// SPDX-License-Identifier: GPL-2.0-only
//! Take away the panels of an add-in when the add-in stops (#4411).
//!
//! The C ABI does not name the add-in that makes a call. A call on the native thread belongs to the
//! add-in that runs there. A call from another thread of an add-in has no known owner, thus its
//! panel stays until the add-in or the person closes it.

use super::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    sync::{Mutex, PoisonError},
};

/// How to take away one panel.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Removal {
    owner: String,
    method: &'static str,
    panel: String,
}

/// The panels that the add-ins opened from the native thread.
#[derive(Default)]
pub(super) struct OwnedSurfaces(Mutex<BTreeSet<Removal>>);

/// The field that holds the panel in the request, and the method that takes the panel away.
fn opposite(method: &str) -> Option<(&'static str, &'static str)> {
    match method {
        METHOD_DOCKABLE_WINDOWS_SET => Some(("window", METHOD_DOCKABLE_WINDOWS_DELETE)),
        METHOD_TASK_PANEL_SHOW => Some(("panel", METHOD_TASK_PANEL_CLOSE)),
        METHOD_DIALOGS_SHOW_MODAL => Some(("dialog", METHOD_DIALOGS_CLOSE_MODAL)),
        _ => None,
    }
}

impl OwnedSurfaces {
    /// Remember that `owner` opened the panel of an accepted call.
    pub(super) fn note(&self, owner: &str, method: &str, request: &[u8]) {
        let Some((field, removal)) = opposite(method) else {
            return;
        };
        let request: Value = serde_json::from_slice(request).unwrap_or_default();
        if let Some(panel) = request[field]["id"].as_str() {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(Removal {
                    owner: owner.to_owned(),
                    method: removal,
                    panel: panel.to_owned(),
                });
        }
    }

    /// Take away all panels of `owner`. The desktop must still answer calls.
    pub(super) fn remove(&self, owner: &str, host: &impl Caller) {
        let mut surfaces = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let all = std::mem::take(&mut *surfaces);
        let (own, others): (BTreeSet<_>, BTreeSet<_>) =
            all.into_iter().partition(|one| one.owner == owner);
        *surfaces = others;
        drop(surfaces);
        for surface in own {
            let request = json!({"id": surface.panel}).to_string();
            // The add-in or the person can have closed the panel, thus a refusal is normal.
            let _ = host.call(surface.method, request.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests;
