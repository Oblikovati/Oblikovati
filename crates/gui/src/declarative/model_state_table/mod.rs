// SPDX-License-Identifier: GPL-2.0-only
//! The Model State Table: one row for each model state, one column for each feature, parameter or
//! property that can be different in the states (#4429).

mod columns;
mod draft;
mod grid;
mod menus;
mod messages;
mod panes;
#[cfg(test)]
mod tests;

use super::operation_dialogs::modal_frame::ModalFrame;
use super::view_models::part_views::GuiModelStateMembers;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use columns::ColumnKey;
use draft::TableDraft;
use imgui::{Key, Ui};
use messages::{Message, MessageAnswer};
use oblikovati_api::wire::{
    ModelStateTableRow, ModelStateTableRowRef, ModelStateTableVerification, ModelStateTableView,
    SetModelStateTableArgs,
};

const TITLE: &str = "Model State Table";
const DIALOG_SIZE: [f32; 2] = [760., 480.];
const DIALOG_BUTTON: [f32; 2] = [80., 0.];
const NO_TABLE: &str = "The features and parameters of the model states are not available.";

/// The table that the host shows, and its answer to the last [`GuiModelStateTableRequest::Verify`].
///
/// # Example
/// ```
/// let table = oblikovati_gui::GuiModelStateTable::default();
/// assert!(table.check.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiModelStateTable {
    pub view: ModelStateTableView,
    pub check: Option<ModelStateTableVerification>,
}

/// What the table asks from the host.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiModelStateTableRequest;
/// let ask = GuiModelStateTableRequest::Verify(Box::default());
/// assert_ne!(ask, GuiModelStateTableRequest::Apply(Box::default()));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GuiModelStateTableRequest {
    /// Examine the edited table; the document does not change.
    Verify(Box<SetModelStateTableArgs>),
    /// Adopt the edited table as one change.
    Apply(Box<SetModelStateTableArgs>),
}

/// The cell that has the text field.
#[derive(Clone, Debug, PartialEq)]
struct CellEdit {
    row: ModelStateTableRowRef,
    /// The name of the member has no column key.
    column: Option<ColumnKey>,
    buffer: String,
    focus_next: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TableTab {
    #[default]
    Parameters,
    Properties,
    Suppression,
}

/// The dialog while it is open.
#[derive(Clone, Debug, Default, PartialEq)]
struct OpenTable {
    is_new: bool,
    /// The host sent the table, thus a change can go to the document.
    has_document_rows: bool,
    tab: TableTab,
    draft: TableDraft,
    /// The selected rows of the two lists above the table.
    available: Option<ColumnKey>,
    chosen: Option<ColumnKey>,
    editing: Option<CellEdit>,
    message: Option<Message>,
    /// A menu took the last Escape key, thus the key does not close the dialog.
    had_menu: bool,
    /// An edit since the last frame needs the check of the host.
    needs_check: bool,
}

/// The dialog; an edit is in its draft until the host accepts it.
#[derive(Debug, Default)]
pub(crate) struct ModelStateTableUi {
    open: Option<OpenTable>,
}

impl ModelStateTableUi {
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, states: &GuiModelStateMembers) {
        let shared = state.model_state_table.as_deref();
        let view = match shared {
            Some(table) => table.view.clone(),
            None => names_of(states),
        };
        self.open = Some(OpenTable {
            is_new: true,
            has_document_rows: shared.is_some(),
            draft: TableDraft::new(view),
            ..Default::default()
        });
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(open) = &mut self.open else {
            return;
        };
        let shared = state.model_state_table.as_deref();
        let check = shared.and_then(|table| table.check.as_ref());
        let is_accepted = open.draw(ui, check);
        let request = open.request(is_accepted);
        let document = state.document.filter(|_| open.has_document_rows);
        let action = |(document, request)| GuiShellAction::ModelStateTable { document, request };
        actions.extend(document.zip(request).map(action));
        if is_accepted.is_some() {
            self.open = None;
        }
    }
}

impl OpenTable {
    /// True when the user accepts the table, and false when the user cancels it.
    fn draw(&mut self, ui: &Ui, check: Option<&ModelStateTableVerification>) -> Option<bool> {
        let frame = ModalFrame {
            title: TITLE,
            size: DIALOG_SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        frame.draw(ui, || self.body(ui, check))
    }

    fn body(&mut self, ui: &Ui, check: Option<&ModelStateTableVerification>) -> Option<bool> {
        let had_menu = std::mem::take(&mut self.had_menu);
        if self.has_document_rows {
            self.panes(ui);
        } else {
            ui.muted_text(NO_TABLE);
        }
        ui.separator();
        self.grid(ui, check);
        ui.separator();
        let answer = self.message_answer(ui);
        answer.or(self.footer(ui, check, had_menu))
    }

    fn footer(
        &mut self,
        ui: &Ui,
        check: Option<&ModelStateTableVerification>,
        had_menu: bool,
    ) -> Option<bool> {
        if self.host_button(ui, "Verify") {
            self.commit_edit();
            self.needs_check = true;
        }
        ui.same_line();
        if self.host_button(ui, "OK") {
            return self.accept(ui, check);
        }
        ui.same_line();
        let is_cancel = crate::widget_abi::button(ui, "Cancel", DIALOG_BUTTON);
        let is_free = self.editing.is_none() && self.message.is_none() && !had_menu;
        let is_escape = is_free && ui.is_key_pressed_no_repeat(Key::Escape);
        (is_cancel || is_escape).then_some(false)
    }

    /// A button that needs the table of the host.
    fn host_button(&self, ui: &Ui, name: &str) -> bool {
        panes::gated_button(ui, name, DIALOG_BUTTON, self.has_document_rows)
    }

    /// A table with a fault stays open with a message.
    fn accept(&mut self, ui: &Ui, check: Option<&ModelStateTableVerification>) -> Option<bool> {
        self.commit_edit();
        self.message = messages::first_fault(&self.draft, check);
        if self.message.is_none() {
            return Some(true);
        }
        ui.open_popup(messages::TITLE);
        None
    }

    fn message_answer(&mut self, ui: &Ui) -> Option<bool> {
        let answer = messages::draw(ui, self.message.as_ref()?)?;
        self.message = None;
        (answer == MessageAnswer::DeleteDuplicates).then(|| {
            self.draft.delete_duplicates();
            true
        })
    }

    /// The table as the host must see it after this frame.
    fn request(&mut self, is_accepted: Option<bool>) -> Option<GuiModelStateTableRequest> {
        let needs_check = std::mem::take(&mut self.needs_check);
        let table = || Box::new(self.draft.request());
        match is_accepted {
            Some(true) => Some(GuiModelStateTableRequest::Apply(table())),
            Some(false) => None,
            None => needs_check.then(|| GuiModelStateTableRequest::Verify(table())),
        }
    }

    fn start_edit(&mut self, row: &ModelStateTableRowRef, column: Option<ColumnKey>, text: &str) {
        self.commit_edit();
        self.editing = Some(CellEdit {
            row: row.clone(),
            column,
            buffer: text.to_owned(),
            focus_next: true,
        });
    }

    fn commit_edit(&mut self) {
        let Some(edit) = self.editing.take() else {
            return;
        };
        match &edit.column {
            Some(column) => self.draft.set_cell(&edit.row, column, &edit.buffer),
            None => self.draft.rename(&edit.row, &edit.buffer),
        }
        self.needs_check |= matches!(edit.column, Some(ColumnKey::Parameter(_)));
    }
}

/// The names of the members, for a dialog without the table of the host.
fn names_of(states: &GuiModelStateMembers) -> ModelStateTableView {
    let rows = states.list().iter();
    ModelStateTableView {
        rows: Some(rows.map(|it| member_row(it.id, &it.name)).collect()),
        active_member_id: states.active_id,
        ..Default::default()
    }
}

fn member_row(id: u64, name: &str) -> ModelStateTableRow {
    ModelStateTableRow {
        ref_: ModelStateTableRowRef {
            member_id: id,
            ..Default::default()
        },
        name: name.to_owned(),
        source: None,
    }
}

/// Show that a change goes to one member or to all members.
pub(crate) fn draw_edit_scope_control(ui: &Ui, states: &GuiModelStateMembers, all: &mut bool) {
    if states.list().len() < 2 {
        return;
    }
    ui.same_line();
    if ui.small_toggle_button("Edit Scope###edit-scope", *all) {
        *all = !*all;
    }
    if ui.is_item_hovered() {
        let tip = if *all {
            "Edit Scope: All Members"
        } else {
            "Edit Scope: Single Member"
        };
        ui.tip_text(tip);
    }
}
