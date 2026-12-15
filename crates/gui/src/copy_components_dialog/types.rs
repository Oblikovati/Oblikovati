// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and actions for Assembly Copy Components.
use crate::declarative::view_models::GuiCopyComponentStatus as CopyComponentStatus;
use crate::{GuiCommandState, GuiOccurrencePath};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

/// Active stage of the Copy Components command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCopyComponentsStage {
    #[default]
    Status,
    FileNames,
    Placing,
}

/// One selected occurrence row in Copy Components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyComponentsRow {
    pub path: GuiOccurrencePath,
    pub occurrence_name: String,
    pub source_stem: String,
    pub status: CopyComponentStatus,
    pub output_base_name: String,
    pub display_name: String,
}

/// Owner-published snapshot of an active Copy Components session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyComponentsState {
    pub document: u64,
    pub assembly_name: String,
    pub stage: GuiCopyComponentsStage,
    pub rows: Vec<GuiCopyComponentsRow>,
    pub focused_row: Option<usize>,
    pub copy_relationships: bool,
    pub ground_new_components: bool,
    pub reuse_standard_content: bool,
    pub additional_options_expanded: bool,
    pub file_name_rule: String,
    pub display_name_rule: String,
    pub increment_enabled: bool,
    pub increment_checked: bool,
    pub create_new_assembly: bool,
    pub proposed_assembly_name: String,
    pub placement_preview_active: bool,
}

impl GuiCopyComponentsState {
    /// True when at least one selected row is marked Copy or Reuse.
    pub fn can_advance_to_file_names(&self) -> bool {
        self.rows
            .iter()
            .any(|row| row.status != CopyComponentStatus::Exclude)
    }

    /// Active row index targeted by the status controls.
    pub fn active_row_index(&self) -> Option<usize> {
        self.focused_row
            .filter(|&i| i < self.rows.len())
            .or_else(|| self.rows.len().checked_sub(1))
    }
}

/// Actions emitted by the Assemble > Pattern > Copy button and Copy Components dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiCopyComponentsAction {
    Open,
    Cancel,
    Next,
    ReturnToSelection,
    AcceptFileNames,
    FocusRow(usize),
    SetRowStatus {
        index: usize,
        status: CopyComponentStatus,
    },
    SetCopyRelationships(bool),
    SetGroundNewComponents(bool),
    SetAdditionalOptionsExpanded(bool),
    SetReuseStandardContent(bool),
    SetFileNameRule(String),
    SetDisplayNameRule(String),
    SetCreateNewAssembly(bool),
    AddFlushRelationship {
        path: GuiOccurrencePath,
        plane: String,
        offset: f64,
    },
}

impl GuiCopyComponentsAction {
    /// Whether this action is currently enabled for the active document state.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        if state.transaction_open
            || state.document.is_none()
            || state.document_type != Some(DOCUMENT_ASSEMBLY)
            || state.active_express()
        {
            return false;
        }
        match self {
            Self::Open | Self::AddFlushRelationship { .. } => true,
            Self::Next => state
                .copy_components
                .as_ref()
                .is_some_and(GuiCopyComponentsState::can_advance_to_file_names),
            _ => state.copy_components.is_some(),
        }
    }
}
