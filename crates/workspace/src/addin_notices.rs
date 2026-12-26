// SPDX-License-Identifier: GPL-2.0-only
//! What an add-in leaves behind when it stops, and that only the owner of the documents can remove
//! (#4389, #4411).

use crate::{GraphicsOwners, Workspace};
use oblikovati_api::wire::{
    METHOD_BALLOON_TIP_REGISTER, METHOD_DIALOGS_SHOW_FILE_DIALOG, METHOD_PROMPTS_SHOW,
};
use oblikovati_storage::DocumentFiles;
use serde_json::Value;

/// A question or a tip that stays open until a person answers it. The contract has no method that
/// closes it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AddInNotice {
    FileDialog(String),
    Prompt(String),
    BalloonTip(String),
}

impl AddInNotice {
    /// The notice that an accepted call opens; `None` for a method that opens no notice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::AddInNotice;
    /// let shown = AddInNotice::shown_by("prompts.show", &serde_json::json!({"id": "save"}));
    /// assert_eq!(shown, Some(AddInNotice::Prompt("save".into())));
    /// ```
    pub fn shown_by(method: &str, request: &Value) -> Option<Self> {
        let kind = match method {
            METHOD_DIALOGS_SHOW_FILE_DIALOG => Self::FileDialog,
            METHOD_PROMPTS_SHOW => Self::Prompt,
            METHOD_BALLOON_TIP_REGISTER => Self::BalloonTip,
            _ => return None,
        };
        request["id"].as_str().map(str::to_owned).map(kind)
    }
}

/// The graphics and the notices of the add-ins that stopped.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct AddInLeavings {
    pub graphics: GraphicsOwners<String>,
    pub notices: Vec<AddInNotice>,
}

impl AddInLeavings {
    /// True when the stopped add-ins left nothing.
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
        for notice in &left.notices {
            self.state.wire_extensions.panels.forget_notice(notice);
        }
    }
}
