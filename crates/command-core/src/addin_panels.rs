// SPDX-License-Identifier: GPL-2.0-only
//! The panels that an add-in declares, and what a person does in them (#4411).
//!
//! The workspace keeps the panels and the window draws them. Both use these types, thus a control
//! that the window draws has the same names as in the contract.

use oblikovati_api::wire::{
    BeginProgressArgs, BrowserPaneSpec, DockableWindowSpec, ListErrorsResult, MiniToolbarSpec,
    ModalDialogSpec, RegisterBalloonTipArgs, ShowFileDialogArgs, ShowPromptArgs, TaskPanelSpec,
    UpdateProgressArgs, WorkspaceLayoutSpec,
};

/// All panels of the add-ins that the window can draw, in their order of creation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddInPanelSpecs {
    pub windows: Vec<DockableWindowSpec>,
    pub task_panels: Vec<TaskPanelSpec>,
    pub modals: Vec<ModalDialogSpec>,
    pub mini_toolbars: Vec<MiniToolbarSpec>,
    pub browser_panes: Vec<BrowserPaneSpec>,
    /// The questions that wait for an answer; the first one is the oldest.
    pub prompts: Vec<ShowPromptArgs>,
    pub file_dialogs: Vec<ShowFileDialogArgs>,
    /// How each open progress bar started, and where it is now. The last one is the innermost.
    pub progress: Vec<(BeginProgressArgs, UpdateProgressArgs)>,
    pub balloon_tips: Vec<RegisterBalloonTipArgs>,
    /// The content of the message center while it is open.
    pub messages: Option<ListErrorsResult>,
    /// The places that an add-in wants for the windows and the panes.
    pub layout: WorkspaceLayoutSpec,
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
    /// A new value of a control: "true" or "false", a number, the name of an option, or a text.
    /// A button has no value.
    MiniToolbarChanged {
        toolbar: String,
        control: String,
        value: String,
    },
    /// The person pressed "ok", "apply", or "cancel".
    MiniToolbarCommitted {
        toolbar: String,
        gesture: &'static str,
    },
    /// "select", "double", "expand", "collapse", or "menu" with the item of the menu.
    BrowserNodeUsed {
        pane: String,
        node: String,
        gesture: &'static str,
        menu_item: String,
    },
    PromptAnswered {
        prompt: String,
        answer: String,
        remembered: bool,
    },
    /// The dialog closed; it has no paths when the person cancelled it.
    FilesChosen {
        dialog: String,
        paths: Vec<String>,
    },
    ProgressCancelled {
        bar: i64,
    },
    BalloonTipClicked {
        tip: String,
    },
    /// The person closed a tip, and maybe does not want to see it again.
    BalloonTipClosed {
        tip: String,
        suppressed: bool,
    },
    MessagesClosed,
}
