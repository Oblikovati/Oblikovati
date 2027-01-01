// SPDX-License-Identifier: GPL-2.0-only
//! The Error Log: the errors and the warnings of the file operations and of the add-ins, which the
//! message center of the workspace keeps (#4405).

use super::{Changes, section};
use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    json::EmptyObject,
    types::{MessageSeverity, SEVERITY_ERROR, SEVERITY_WARNING},
    wire::{
        AddErrorMessageArgs, BeginMessageSectionArgs, BeginMessageSectionResult,
        EndMessageSectionArgs, ListErrorsResult, METHOD_ERRORS_ADD_MESSAGE,
        METHOD_ERRORS_BEGIN_SECTION, METHOD_ERRORS_CLEAR, METHOD_ERRORS_END_SECTION,
        METHOD_ERRORS_LIST, MessageSectionView,
    },
};
use oblikovati_command_core::{PanelControlSpec as Control, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Tools.ErrorLog";
const TITLE: &str = "Error Log";
pub(super) const CLEAR: &str = "Clear Log";
const NO_ROWS: &str = "No messages.";
/// The switches of the window. A row starts with the name of its severity.
pub(super) const KINDS: [&str; 3] = ["Error", "Warning", "Information"];

fn kind_of(severity: MessageSeverity) -> &'static str {
    match severity {
        SEVERITY_ERROR => KINDS[0],
        SEVERITY_WARNING => KINDS[1],
        _ => KINDS[2],
    }
}

/// The rows of a section and of the sections in it, with the names of the sections before the text.
fn add_rows(section: &MessageSectionView, place: &str, rows: &mut Vec<(&'static str, String)>) {
    let place = match section.title.as_str() {
        "" => place.to_owned(),
        title => format!("{place}{title}: "),
    };
    for message in section.messages.iter().flatten() {
        let kind = kind_of(message.severity);
        rows.push((kind, format!("{kind}: {place}{}", message.text)));
    }
    for inner in section.sections.iter().flatten() {
        add_rows(inner, &place, rows);
    }
}

fn is_shown(kind: &str, changes: &Changes) -> bool {
    !matches!(changes.get(kind), Some(PanelValue::Toggle(false)))
}

fn notes_of(mut rows: Vec<String>) -> Vec<Control> {
    if rows.is_empty() {
        rows.push(NO_ROWS.into());
    }
    let rows = rows.into_iter().enumerate();
    let notes = rows.map(|(index, text)| Control::Note {
        id: format!("row{index}"),
        text,
    });
    notes.collect()
}

fn switches() -> Vec<Control> {
    let switch = |kind: &str| Control::Toggle {
        id: kind.into(),
        label: kind.into(),
        checked: true,
    };
    let mut controls: Vec<_> = KINDS.iter().map(|kind| switch(kind)).collect();
    controls.push(Control::Button {
        id: CLEAR.into(),
        label: CLEAR.into(),
        enabled: true,
    });
    controls
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn error_log_panel(
        &mut self,
        changes: &Changes,
    ) -> Result<PropertyPanelSpec, String> {
        let list: ListErrorsResult =
            self.read_reply(METHOD_ERRORS_LIST, &EmptyObject::default())?;
        let mut rows = Vec::new();
        add_rows(&list.root, "", &mut rows);
        rows.retain(|(kind, _)| is_shown(kind, changes));
        let notes = notes_of(rows.into_iter().map(|(_, text)| text).collect());
        let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
        panel.sections = vec![section("Show", switches()), section("Messages", notes)];
        Ok(panel)
    }

    pub(super) fn clear_error_log(&mut self) -> Result<(), String> {
        let clear = WireRequest::without_arguments(METHOD_ERRORS_CLEAR);
        self.request_reply(&clear).map(drop)
    }

    /// Put the messages of one file operation in the log, below the name of the file. Without a
    /// message the log does not change.
    pub(in crate::runtime) fn log_file_messages(
        &mut self,
        title: &str,
        severity: MessageSeverity,
        messages: &[String],
    ) -> Result<(), String> {
        if messages.is_empty() {
            return Ok(());
        }
        let title = title.to_owned();
        let begin = BeginMessageSectionArgs { title };
        let begun: BeginMessageSectionResult =
            self.read_reply(METHOD_ERRORS_BEGIN_SECTION, &begin)?;
        for text in messages {
            self.log_message(text.clone(), severity)?;
        }
        let section = begun.section;
        let end = EndMessageSectionArgs { section };
        self.log_request(METHOD_ERRORS_END_SECTION, &end)
    }

    fn log_message(&mut self, text: String, severity: MessageSeverity) -> Result<(), String> {
        self.log_request(
            METHOD_ERRORS_ADD_MESSAGE,
            &AddErrorMessageArgs { text, severity },
        )
    }

    fn log_request(
        &mut self,
        method: &'static str,
        args: &impl serde::Serialize,
    ) -> Result<(), String> {
        self.request_reply(&WireRequest::new(method, args)?)
            .map(drop)
    }
}
