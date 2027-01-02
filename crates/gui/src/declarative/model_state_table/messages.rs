// SPDX-License-Identifier: GPL-2.0-only
//! The message that keeps a table with a fault open (#4429).

use super::draft::{CellFault, TableDraft};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::ModelStateTableVerification;

pub(super) const TITLE: &str = "Model State Table Message";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Message {
    /// The table has an error that the user must correct.
    Error(String),
    /// A member without a name cannot be made. The user corrects it or leaves the table.
    NoName,
    /// The user can continue without the duplicate rows.
    Duplicates(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MessageAnswer {
    Dismiss,
    DeleteDuplicates,
    /// Leave the table without its changes.
    LeaveTable,
}

/// The first fault that stops the table, or nothing for a good table.
pub(super) fn first_fault(
    draft: &TableDraft,
    check: Option<&ModelStateTableVerification>,
) -> Option<Message> {
    if draft.rows().iter().any(|row| row.name.is_empty()) {
        return Some(Message::NoName);
    }
    let equation = bad_equation(draft, check).map(Message::Error);
    equation.or_else(|| {
        let name = draft.duplicate_name()?.to_owned();
        Some(Message::Duplicates(name))
    })
}

fn bad_equation(draft: &TableDraft, check: Option<&ModelStateTableVerification>) -> Option<String> {
    for column in draft.columns() {
        let mut rows = draft.rows().iter();
        let is_bad = |fault| fault == Some(CellFault::Unevaluable);
        if let Some(row) = rows.find(|row| is_bad(draft.cell_fault(&row.ref_, &column, check))) {
            let name = column.title(&draft.table);
            let text = draft.cell(&row.ref_, &column);
            return Some(format!(
                "There is an error in the table. The equation \"{text}\" of {name} in {} \
                 cannot be evaluated.",
                row.name
            ));
        }
    }
    None
}

pub(super) fn draw(ui: &Ui, message: &Message) -> Option<MessageAnswer> {
    let _message = ui.modal_dialog(TITLE)?;
    let answer = match message {
        Message::Error(text) => {
            ui.plain_text(text);
            ui.push_button("OK##table-error")
                .then_some(MessageAnswer::Dismiss)
        }
        Message::NoName => ask_name(ui),
        Message::Duplicates(name) => ask_duplicates(ui, name),
    }?;
    ui.close_current_popup();
    Some(answer)
}

fn ask_name(ui: &Ui) -> Option<MessageAnswer> {
    ui.plain_text("Could not create the table: a member has no name.");
    ui.plain_text("Select OK to give a name, or Cancel to discard the changes.");
    if ui.push_button("OK##no-name") {
        return Some(MessageAnswer::Dismiss);
    }
    ui.same_line();
    ui.push_button("Cancel##no-name")
        .then_some(MessageAnswer::LeaveTable)
}

fn ask_duplicates(ui: &Ui, name: &str) -> Option<MessageAnswer> {
    ui.plain_text(format!("More than one member has the name \"{name}\"."));
    ui.plain_text("Duplicates will be removed if you continue. Do you want to continue?");
    if ui.push_button("Yes") {
        return Some(MessageAnswer::DeleteDuplicates);
    }
    ui.same_line();
    ui.push_button("No").then_some(MessageAnswer::Dismiss)
}
