// SPDX-License-Identifier: GPL-2.0-only
//! Which actions the application offers. Each domain has its own rules; this file only finds the
//! domain of an action.

mod assembly;
mod commands;
mod document;
mod domain;
mod drawing;
mod extrude;
mod part;
mod settings;
mod sketch;
mod view;
mod windows;

use crate::{GuiCommandState, GuiShellAction};
use domain::ActionDomain;
pub use drawing::drawing_command_needs_model;
pub use part::BASE_FEATURE_KIND;

impl GuiShellAction {
    /// Preserve Go empty-stack enablement; example: `GuiShellAction::Undo.enabled(&state)`.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        self.rule(state).unwrap_or(false)
    }

    /// The answer of the domain of this action; `None` when the domain has no rule for it, which
    /// a test refuses for each action.
    pub(super) fn rule(&self, state: &GuiCommandState) -> Option<bool> {
        match ActionDomain::of(self) {
            ActionDomain::Commands => commands::offers(self, state),
            ActionDomain::Settings => settings::offers(self, state),
            ActionDomain::Document => document::offers(self, state),
            ActionDomain::Windows => windows::offers(self, state),
            ActionDomain::View => view::offers(self, state),
            ActionDomain::Part => part::offers(self, state),
            ActionDomain::Sketch => sketch::offers(self, state),
            ActionDomain::Assembly => assembly::offers(self, state),
            ActionDomain::Drawing => drawing::offers(self, state),
        }
    }
}

/// The document `id` is in front.
fn in_front(state: &GuiCommandState, id: u64) -> bool {
    state.document == Some(id)
}

/// The document `id` is in front, and no edit is open.
fn takes_edits(state: &GuiCommandState, id: u64) -> bool {
    in_front(state, id) && !state.transaction_open
}

fn is_type(state: &GuiCommandState, wanted: oblikovati_api::types::DocumentType) -> bool {
    state.document_type == Some(wanted)
}
