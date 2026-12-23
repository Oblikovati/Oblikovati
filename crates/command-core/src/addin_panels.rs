// SPDX-License-Identifier: GPL-2.0-only
//! The panels that an add-in declares, and what a person does in them (#4411).
//!
//! The workspace keeps the panels and the window draws them. Both use these types, thus a control
//! that the window draws has the same names as in the contract.

use oblikovati_api::wire::{DockableWindowSpec, ModalDialogSpec, TaskPanelSpec};

/// All panels of the add-ins that the window can draw, in their order of creation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddInPanelSpecs {
    pub windows: Vec<DockableWindowSpec>,
    pub task_panels: Vec<TaskPanelSpec>,
    pub modals: Vec<ModalDialogSpec>,
}

/// One control of one panel. The panel ID names a dockable window, a task panel, or a modal dialog.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AddInControlId {
    pub panel: String,
    pub control: String,
}

/// A button of a modal dialog that does not close it, or a change of its page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddInModalAction {
    Apply,
    Reset,
    PageChanged,
}

impl AddInModalAction {
    /// The name of the action in `modalDialog.action`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::AddInModalAction;
    /// assert_eq!(AddInModalAction::PageChanged.wire_name(), "pageChanged");
    /// ```
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::Apply => "apply",
            Self::Reset => "reset",
            Self::PageChanged => "pageChanged",
        }
    }
}

/// What a person did in a panel of an add-in.
#[derive(Clone, Debug, PartialEq)]
pub enum AddInPanelEvent {
    /// A new value of an editable control, a row of a table, or a node of a tree.
    ValueChanged {
        at: AddInControlId,
        value: String,
    },
    /// Put the selected objects of the model into a reference list.
    SelectionAdded {
        at: AddInControlId,
    },
    ReferenceRemoved {
        at: AddInControlId,
        reference: String,
    },
    ReferencesCleared {
        at: AddInControlId,
    },
    WindowClosed {
        window: String,
    },
    BreadcrumbClicked {
        window: String,
        breadcrumb: String,
    },
    /// Show the help page of a panel in the web browser.
    HelpRequested {
        context: String,
    },
    TaskPanelApplied {
        panel: String,
    },
    TaskPanelClosed {
        panel: String,
        accepted: bool,
    },
    ModalAction {
        dialog: String,
        action: AddInModalAction,
        page: String,
    },
    ModalClosed {
        dialog: String,
        accepted: bool,
    },
}
