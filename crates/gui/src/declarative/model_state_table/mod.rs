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

/// The table that the host shows while the window is open, and its answer to the last request.
///
/// # Example
/// ```
/// let table = oblikovati_gui::GuiModelStateTable::default();
/// assert!(table.check.is_none() && table.refusal.is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiModelStateTable {
    pub view: ModelStateTableView,
    /// The answer to the last [`GuiModelStateTableRequest::Verify`].
    pub check: Option<ModelStateTableVerification>,
    /// Why the host refused the last request; empty without a refusal.
    pub refusal: String,
}

/// What the table asks from the host.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiModelStateTableRequest;
/// assert_ne!(GuiModelStateTableRequest::Open, GuiModelStateTableRequest::Close);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GuiModelStateTableRequest {
    /// The window is open and needs the table of the document.
    Open,
    /// The window closed without a change.
    Close,
    /// Examine the edited table; the document does not change.
    Verify(Box<SetModelStateTableArgs>),
    /// Adopt the edited table as one change. The window waits: the host takes the table away when
    /// the document has the change, or it tells its refusal.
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
    /// The host did not get the request for the table yet.
    asks_table: bool,
    /// The user accepted the table, and its window is not in front now.
    is_closed: bool,
    /// The next frame has the answer of the host to a request.
    awaits_answer: bool,
    /// The host sent the table, thus a change can go to the document.
    has_document_rows: bool,
    tab: TableTab,
    draft: TableDraft,
    /// The selected rows of the two lists above the table.
    available: Option<ColumnKey>,
    chosen: Option<ColumnKey>,
    editing: Option<CellEdit>,
    message: Option<Message>,
    /// The message is new, thus its dialog must open.
    has_new_message: bool,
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

    /// Open with the names of the members; the table of the host comes with one of the next frames.
    pub(crate) fn open(&mut self, states: &GuiModelStateMembers) {
        self.open = Some(OpenTable {
            is_new: true,
            asks_table: true,
            draft: TableDraft::new(names_of(states)),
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
        let mut is_accepted = Some(false);
        if open.follow(shared) {
            is_accepted = open.draw(ui, shared);
            let request = state.document.zip(open.request(is_accepted));
            actions.extend(request.map(table_action));
        } else {
            open.leave(ui);
        }
        self.open.take_if(|_| is_accepted == Some(false));
    }
}

impl OpenTable {
    /// Take the table and the answer of the host. False when the host has the change, thus the
    /// window is complete.
    fn follow(&mut self, shared: Option<&GuiModelStateTable>) -> bool {
        // A table from before the request belongs to an earlier window.
        if self.asks_table {
            return true;
        }
        let Some(table) = shared else {
            return !self.has_document_rows;
        };
        if !self.has_document_rows && table.view.rows.is_some() {
            self.has_document_rows = true;
            self.draft = TableDraft::new(table.view.clone());
        }
        if std::mem::take(&mut self.awaits_answer) && !table.refusal.is_empty() {
            self.is_new = std::mem::take(&mut self.is_closed);
            self.tell(Message::Error(table.refusal.clone()));
        }
        true
    }

    /// Close the window; an answer of its body closes it in the toolkit too.
    fn leave(&self, ui: &Ui) {
        let frame = ModalFrame {
            title: TITLE,
            size: DIALOG_SIZE,
            is_new: false,
        };
        frame.draw(ui, || Some(()));
    }

    fn tell(&mut self, message: Message) {
        self.message = Some(message);
        self.has_new_message = true;
    }

    /// True when the user accepts the table, and false when the user cancels it.
    fn draw(&mut self, ui: &Ui, shared: Option<&GuiModelStateTable>) -> Option<bool> {
        let frame = ModalFrame {
            title: TITLE,
            size: DIALOG_SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        // An answer closes the frame. A refusal of the host opens it again.
        let answer = frame.draw(ui, || self.body(ui, shared));
        self.is_closed = answer.is_some();
        answer
    }

    fn body(&mut self, ui: &Ui, shared: Option<&GuiModelStateTable>) -> Option<bool> {
        let check = shared.and_then(|table| table.check.as_ref());
        let had_menu = std::mem::take(&mut self.had_menu);
        if self.has_document_rows {
            self.panes(ui);
        } else {
            ui.muted_text(NO_TABLE);
            ui.muted_text(shared.map_or("", |table| &table.refusal));
        }
        ui.separator();
        self.grid(ui, check);
        ui.separator();
        let answer = self.footer(ui, check, had_menu);
        // The message is in front, thus its buttons come last for a user of the accessible names.
        self.message_answer(ui).or(answer)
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
            return self.accept(check);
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
    fn accept(&mut self, check: Option<&ModelStateTableVerification>) -> Option<bool> {
        self.commit_edit();
        let Some(fault) = messages::first_fault(&self.draft, check) else {
            return Some(true);
        };
        self.tell(fault);
        None
    }

    fn message_answer(&mut self, ui: &Ui) -> Option<bool> {
        if std::mem::take(&mut self.has_new_message) {
            ui.open_popup(messages::TITLE);
        }
        let answer = messages::draw(ui, self.message.as_ref()?)?;
        self.message = None;
        match answer {
            MessageAnswer::Dismiss => None,
            MessageAnswer::LeaveTable => Some(false),
            MessageAnswer::DeleteDuplicates => {
                self.draft.delete_duplicates();
                Some(true)
            }
        }
    }

    /// The table as the host must see it after this frame.
    fn request(&mut self, is_accepted: Option<bool>) -> Option<GuiModelStateTableRequest> {
        use GuiModelStateTableRequest as Ask;
        let needs_check = std::mem::take(&mut self.needs_check) && self.has_document_rows;
        let is_first = std::mem::take(&mut self.asks_table);
        let table = || Box::new(self.draft.request());
        let request = match is_accepted {
            Some(true) => Some(Ask::Apply(table())),
            Some(false) => Some(Ask::Close),
            None if needs_check => Some(Ask::Verify(table())),
            None => is_first.then_some(Ask::Open),
        };
        self.awaits_answer |= matches!(request, Some(Ask::Apply(_) | Ask::Verify(_)));
        request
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

fn table_action((document, request): (u64, GuiModelStateTableRequest)) -> GuiShellAction {
    GuiShellAction::ModelStateTable { document, request }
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
