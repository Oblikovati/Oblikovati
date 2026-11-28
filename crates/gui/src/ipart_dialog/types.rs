// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for Create iPart / Edit iPart Table (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_model::ipart_factory::IpartFactory;

/// One document parameter offered on the iPart Author Parameters tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIpartParameterCandidate {
    pub parameter_id: u64,
    pub name: String,
    pub feature_name: Option<String>,
    pub display_value: String,
}

impl GuiIpartParameterCandidate {
    /// Human-readable label shown in the Parameters tab source list.
    /// Example: `"Extrusion1 d0"` for a feature-owned model parameter, `"width"` for a user parameter.
    pub fn source_label(&self) -> String {
        match &self.feature_name {
            Some(feature) => format!("{feature} {}", self.name),
            None => self.name.clone(),
        }
    }
}

/// Actions dispatched by the iPart Author dialog and Manage > Author > Create iPart command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiIpartAction {
    /// Open iPart Author for the active part (creating a draft or editing the committed table).
    Open,
    /// Commit the authored iPart factory table to the document.
    Commit {
        document: u64,
        factory: Box<IpartFactory>,
    },
}

impl GuiIpartAction {
    /// Whether this iPart action is allowed in the current workspace state.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Part
    }
}
