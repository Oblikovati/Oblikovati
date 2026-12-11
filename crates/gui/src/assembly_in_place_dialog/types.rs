// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for Assembly Create In-Place Component and Occurrence Properties.
use crate::GuiOccurrencePath;
use crate::declarative::view_models::assembly_dialogs::{
    GuiInPlaceComponentKind as InPlaceComponentKind,
    GuiInPlaceReturnAvailability as InPlaceReturnAvailability,
};

/// Actions emitted by Create In-Place Component, browser context menu, Return, and Properties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiAssemblyInPlaceAction {
    Open,
    CreateVirtual {
        name: String,
        default_bom: String,
    },
    StartFileBacked {
        name: String,
        template_path: String,
        template_kind: InPlaceComponentKind,
        location: String,
        default_bom: String,
        constrain_to_plane: bool,
    },
    PickBasePlane {
        plane_label: String,
    },
    CancelBasePlane,
    EnterInPlaceEdit {
        path: GuiOccurrencePath,
    },
    ReturnToParent,
    ReturnToTop,
    SetOccurrenceBomStructure {
        path: GuiOccurrencePath,
        structure: String,
    },
    OpenOccurrenceProperties {
        path: GuiOccurrencePath,
    },
    CloseOccurrenceProperties,
}

impl GuiAssemblyInPlaceAction {
    /// Whether this in-place assembly action can execute in `state` (#3960).
    /// Example: `assert!(!GuiAssemblyInPlaceAction::ReturnToTop.enabled(&state));`
    pub fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        let base = state.document.is_some()
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
            && !state.transaction_open;
        if !base {
            return false;
        }
        let availability = state
            .assembly_in_place
            .as_ref()
            .map(GuiAssemblyInPlaceState::return_availability)
            .unwrap_or_default();
        match self {
            Self::ReturnToParent => availability.can_return_to_parent(),
            Self::ReturnToTop => availability.can_return_to_top(),
            _ => true,
        }
    }
}

/// Active in-place editing context for a child occurrence inside the parent assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiInPlaceEditState {
    pub path: GuiOccurrencePath,
    pub occurrence_name: String,
    pub kind: InPlaceComponentKind,
    pub target_document: Option<u64>,
}

/// Snapshot projected by the owner for the tabbed Occurrence Properties dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiOccurrencePropertiesSnapshot {
    pub path: GuiOccurrencePath,
    pub name: String,
    pub part_number: String,
    pub bom_structure_display: String,
    pub virtual_: bool,
    pub suppressed: bool,
    pub material: String,
    pub mass: String,
    pub area: String,
    pub volume: String,
    pub center_of_gravity: [String; 3],
    pub principal_moments: [String; 3],
}

/// Owner-published in-place component creation, editing, and properties state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiAssemblyInPlaceState {
    pub picking_base_plane: bool,
    pub editing_occurrence: Option<GuiInPlaceEditState>,
    pub edit_stack: Vec<GuiInPlaceEditState>,
    pub expanded_occurrences: Vec<String>,
    pub occurrence_properties: Option<GuiOccurrencePropertiesSnapshot>,
}

impl GuiAssemblyInPlaceState {
    /// Current nested in-place edit depth (`0` when at the top-level assembly).
    pub fn edit_depth(&self) -> usize {
        if !self.edit_stack.is_empty() {
            self.edit_stack.len()
        } else if let Some(edit) = &self.editing_occurrence {
            edit.path.len().max(1)
        } else {
            0
        }
    }

    /// Return target availability for the current in-place edit depth.
    pub fn return_availability(&self) -> InPlaceReturnAvailability {
        InPlaceReturnAvailability::for_depth(self.edit_depth())
    }
}
