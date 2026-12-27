// SPDX-License-Identifier: GPL-2.0-only
//! What an add-in leaves behind when it stops, and that only the owner of the documents can remove
//! (#4389, #4411).

use crate::{GraphicsOwners, Workspace};
use oblikovati_api::wire::{
    METHOD_BALLOON_TIP_REGISTER, METHOD_DIALOGS_SHOW_FILE_DIALOG, METHOD_PROMPTS_SHOW,
};
use oblikovati_storage::DocumentFiles;
use serde_json::Value;
use std::collections::BTreeMap;

/// A question or a tip that stays open until a person answers it. The contract has no method that
/// closes it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum AddInNotice {
    FileDialog(String),
    Prompt(String),
    BalloonTip(String),
}

impl AddInNotice {
    fn shown_by(method: &str, request: &Value) -> Option<Self> {
        let kind = match method {
            METHOD_DIALOGS_SHOW_FILE_DIALOG => Self::FileDialog,
            METHOD_PROMPTS_SHOW => Self::Prompt,
            METHOD_BALLOON_TIP_REGISTER => Self::BalloonTip,
            _ => return None,
        };
        request["id"].as_str().map(str::to_owned).map(kind)
    }
}

/// The graphics and the notices of add-ins, each with the last add-in that showed it. Thus the end
/// of an earlier add-in does not remove them.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct AddInLeavings {
    graphics: GraphicsOwners<String>,
    notices: BTreeMap<AddInNotice, String>,
}

impl AddInLeavings {
    /// Remember who made what an accepted call shows. A notice that no add-in shows (`None`) has no
    /// owner after this. Other methods change nothing.
    ///
    /// # Example
    /// ```
    /// let mut shown = oblikovati_workspace::AddInLeavings::default();
    /// shown.note(Some("cam"), "prompts.show", &serde_json::json!({"id": "save"}));
    /// assert!(shown.take("fea").is_empty());
    /// assert!(!shown.take("cam").is_empty());
    /// ```
    pub fn note(&mut self, owner: Option<&str>, method: &str, request: &Value) {
        if let Some(owner) = owner {
            self.graphics.note(owner.to_owned(), method, request);
        }
        let Some(notice) = AddInNotice::shown_by(method, request) else {
            return;
        };
        match owner {
            Some(owner) => drop(self.notices.insert(notice, owner.to_owned())),
            None => drop(self.notices.remove(&notice)),
        }
    }

    /// Take out what `owner` shows, because this add-in stopped. The result is for
    /// [`Workspace::forget_addin_leavings`].
    ///
    /// # Example
    /// ```
    /// let mut shown = oblikovati_workspace::AddInLeavings::default();
    /// assert!(shown.take("cam").is_empty());
    /// ```
    pub fn take(&mut self, owner: &str) -> Self {
        let all = std::mem::take(&mut self.notices).into_iter();
        let (own, others): (BTreeMap<_, _>, BTreeMap<_, _>) = all.partition(|(_, by)| by == owner);
        self.notices = others;
        Self {
            graphics: self.graphics.take(&[owner.to_owned()]),
            notices: own,
        }
    }

    /// True when no graphics and no notices are here.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_workspace::AddInLeavings::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.graphics.is_empty() && self.notices.is_empty()
    }

    /// Add what one more add-in left.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::AddInLeavings;
    /// let mut left = AddInLeavings::default();
    /// left.extend(AddInLeavings::default());
    /// assert!(left.is_empty());
    /// ```
    pub fn extend(&mut self, other: Self) {
        self.graphics.extend(other.graphics);
        self.notices.extend(other.notices);
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Remove what the stopped add-ins left: their graphics in all open documents, and the
    /// questions and tips whose answer nobody waits for.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{AddInLeavings, MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.forget_addin_leavings(&AddInLeavings::default());
    /// assert_eq!(ws.client_graphics_revision(), 0);
    /// ```
    pub fn forget_addin_leavings(&mut self, left: &AddInLeavings) {
        self.forget_client_graphics(&left.graphics);
        for notice in left.notices.keys() {
            self.state.wire_extensions.panels.forget_notice(notice);
        }
    }
}
