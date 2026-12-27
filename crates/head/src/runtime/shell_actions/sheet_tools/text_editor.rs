// SPDX-License-Identifier: GPL-2.0-only
//! The Format Text window: the text of a note, of a leader text, or of the caption of a view
//! (#4434).
//!
//! Each change goes to the open tool at once, thus the sheet shows the result behind the window.

use super::commands::GENERAL_DIMENSION;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
};
use oblikovati_gui::{GuiRichText, GuiTextChoice, GuiTextEdit, GuiTextEditor, GuiTextRun};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

pub(super) const NOTE: &str = "Drawing.AddNote";
pub(super) const LEADER: &str = "Drawing.LeaderText";
/// The editor of an ordinate that is on the sheet.
const ORDINATE_EDITOR: &str = "Drawing.OrdinateEditor";
/// The fields of a tool that have a text and its styles.
type Fields = [&'static str; 2];
const NOTE_FIELDS: Fields = ["text", "runs"];
/// The text of a dimension has no styles, thus it has no field for them.
const DIMENSION_FIELDS: Fields = ["text", ""];
const LABEL_FIELDS: Fields = ["label_text", "label_runs"];
/// The button of the panel of a view that opens the window.
const EDIT_LABEL: &str = "edit_label";

/// The part of the sheet that a window at the left edge of the display can cover.
const LEFT_PART: f64 = 0.3;
const SHEET_KIND: &str = "Sheet Properties";
const KINDS: [&str; 9] = [
    "Parameters - Model",
    "Parameters - Finish",
    "Parameters - User",
    "Standard Properties",
    "Drawing Properties",
    SHEET_KIND,
    "Piping Style",
    "Physical Properties - Model",
    "Sheet Metal Properties",
];
const PARAMETER_KINDS: &str = "Parameters";
/// The names of the numbers of decimal places, from zero.
const PRECISIONS: [&str; 7] = ["0", "1.1", "2.12", "3.123", "4.1234", "5.12345", "6.123456"];
const START_DIGITS: u8 = 3;

/// The text in the window, and the value that the user selected for the text.
pub(in crate::runtime) struct TextSession {
    fields: Fields,
    text: GuiRichText,
    /// What the tool had when the window opened.
    before: GuiRichText,
    kind: &'static str,
    /// The name of the selected property or parameter; empty when none is selected.
    name: String,
    digits: u8,
}

pub(in crate::runtime) fn is_text_command(id: &str) -> bool {
    [NOTE, LEADER].contains(&id)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the panel of a tool. A text has its own window, which opens after the click for the
    /// location; a panel in front of that window takes the keyboard and the mouse from it.
    pub(in crate::runtime) fn open_tool_panel(&mut self, spec: PropertyPanelSpec) {
        if is_text_command(&spec.command_id) || self.keeps_panel_closed() {
            self.shell.close_property_panel();
            return;
        }
        self.shell.open_property_panel(spec);
    }

    /// Open the window for the text of the open tool.
    pub(super) fn open_text_editor(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let Some((tool, fields)) = tool.and_then(|tool| Some((tool, fields_of(tool)?))) else {
            return;
        };
        match text_of(&tool.commit_values(), fields) {
            Ok(text) => self.frame.text_session = Some(TextSession::new(fields, text)),
            Err(reason) => self.status_message = reason,
        }
    }

    /// Open the window for a text of the active sheet.
    pub(in crate::runtime::shell_actions) fn edit_sheet_text(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let opened = self.workspace.edit_note_in_repl(name);
        opened.map_err(|cause| cause.to_string())?;
        name.clone_into(&mut self.frame.sheet_tool.selected_text);
        self.status_message = format!("Editing {name}");
        self.open_text_editor();
        Ok(())
    }

    /// Open the window for the text around the value of a dimension.
    pub(super) fn edit_dimension_text(&mut self, name: &str) -> Result<(), String> {
        self.shell.close_property_panel();
        let opened = self.workspace.edit_dimension_in_repl(name);
        opened.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Editing {name}");
        self.open_text_editor();
        Ok(())
    }

    /// Continue in the menu of a leader opens the window for its text; `false` for each other
    /// command.
    pub(in crate::runtime::shell_actions) fn finish_leader_points(&mut self) -> bool {
        let tool = self.workspace.repl().active_tool();
        let is_leader = tool.is_some_and(|tool| tool.command_id() == LEADER);
        if is_leader {
            self.open_text_editor();
        }
        is_leader
    }

    pub(in crate::runtime::shell_actions) fn remove_last_leader_point(
        &mut self,
    ) -> Result<(), String> {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        let Some(PanelValue::Selection(points)) = values.get("points") else {
            return Err("Back: expected a leader with a point, got none".into());
        };
        let kept = points[..points.len().saturating_sub(1)].to_vec();
        self.give_text_field("points", PanelValue::Selection(kept))
    }

    pub(in crate::runtime::shell_actions) fn turn_sheet_text(
        &mut self,
        name: &str,
        clockwise: bool,
    ) -> Result<(), String> {
        let turned = self.workspace.turn_drawing_note(name, clockwise);
        turned.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Rotated {name}");
        self.sync_display_from_workspace().map(|_| ())
    }

    /// The button for the caption in the panel of a view; `false` for each other field.
    pub(in crate::runtime) fn edit_label_text(&mut self, field: &str) -> bool {
        if field != EDIT_LABEL {
            return false;
        }
        self.open_text_editor();
        true
    }

    pub(in crate::runtime::shell_actions) fn edit_text(
        &mut self,
        edit: &GuiTextEdit,
    ) -> Result<(), String> {
        let session = self
            .frame
            .text_session
            .as_mut()
            .ok_or("Format Text: expected an open text, got none")?;
        match edit {
            GuiTextEdit::Text(text) => {
                session.text.clone_from(text);
                self.give_text_to_tool()
            }
            GuiTextEdit::Choose(id, option) => self.choose_for_text(id, option),
            GuiTextEdit::Accept => self.finish_text_edit(true),
            GuiTextEdit::Cancel => self.finish_text_edit(false),
        }
    }

    fn finish_text_edit(&mut self, accept: bool) -> Result<(), String> {
        if accept {
            self.accept_text();
        } else {
            let _ = self.cancel_text();
        }
        Ok(())
    }

    fn give_text_to_tool(&mut self) -> Result<(), String> {
        let Some(session) = &self.frame.text_session else {
            return Ok(());
        };
        let [text, runs] = session.fields;
        let encoded = serde_json::to_string(&session.text.runs);
        let encoded = encoded.map_err(|cause| format!("Format Text: {cause}"))?;
        let plain = session.text.text();
        self.give_text_field(text, PanelValue::Text(plain))?;
        if !runs.is_empty() {
            self.give_text_field(runs, PanelValue::Text(encoded))?;
        }
        Ok(())
    }

    pub(super) fn give_text_field(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        let reply = self.workspace.edit_active_tool_field(field, value);
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec())
            && self.shell.property_panel().is_open()
        {
            self.shell.update_property_panel(spec);
        }
        if reply.error.is_empty() {
            return Ok(());
        }
        Err(reply.error)
    }

    fn choose_for_text(&mut self, id: &str, option: &str) -> Result<(), String> {
        let Some(session) = &mut self.frame.text_session else {
            return Ok(());
        };
        match id {
            "kind" => choose_text_kind(session, option)?,
            "source" => {}
            "name" => option
                .split(" = ")
                .next()
                .unwrap_or_default()
                .clone_into(&mut session.name),
            "precision" => choose_text_precision(session, option)?,
            field => return self.give_text_field(field, PanelValue::Choice(option.to_owned())),
        }
        Ok(())
    }

    fn accept_text(&mut self) {
        let Some(session) = &self.frame.text_session else {
            return;
        };
        if session.fields == LABEL_FIELDS {
            self.frame.text_session = None;
            return;
        }
        if session.text.text().trim().is_empty() {
            self.status_message = "Format Text: enter a text, or press Cancel".into();
            return;
        }
        let command = self.command_to_repeat();
        self.frame.text_session = None;
        self.commit_panel_tool(false);
        self.repeat_text_command(command);
    }

    /// Close the window without its changes; `false` when it is not open.
    pub(in crate::runtime) fn cancel_text(&mut self) -> bool {
        let Some(session) = &mut self.frame.text_session else {
            return false;
        };
        if session.fields == LABEL_FIELDS {
            session.text = session.before.clone();
            if let Err(reason) = self.give_text_to_tool() {
                self.status_message = reason;
            }
            self.frame.text_session = None;
            return true;
        }
        self.frame.text_session = None;
        let command = self.command_to_repeat();
        drop(self.workspace.escape_command_line());
        self.repeat_text_command(command);
        true
    }

    /// A command for new texts continues until the user stops it.
    fn command_to_repeat(&self) -> Option<&'static str> {
        let tool = self.workspace.repl().active_tool()?;
        let is_new = tool.launch_mode() == ToolLaunchMode::Create;
        let mut commands = [NOTE, LEADER].into_iter();
        commands.find(|id| is_new && *id == tool.command_id())
    }

    fn repeat_text_command(&mut self, command: Option<&'static str>) {
        // A refused text stays in its tool, thus the user can correct it.
        if self.workspace.repl().active_tool().is_some() {
            self.open_text_editor();
            return;
        }
        let Some(command) = command else {
            self.status_message = "Ready".into();
            return;
        };
        if let Err(reason) = self.start_command(command) {
            self.status_message = reason;
        }
    }

    /// The window as the GUI draws it.
    pub(in crate::runtime) fn shown_text_editor(&self) -> Option<GuiTextEditor> {
        let session = self.frame.text_session.as_ref()?;
        let tool = self.workspace.repl().active_tool()?;
        let values = self
            .workspace
            .drawing_text_values(session.kind, session.digits);
        let (source, values) = values.ok().flatten().unzip();
        let values = values.unwrap_or_default();
        let selected = values.iter().find(|[name, ..]| *name == session.name);
        Some(GuiTextEditor {
            text: session.text.clone(),
            format: format_choices(tool, session.fields),
            property: property_choices(session, source, &values),
            inserted: selected.map_or_else(String::new, |[.., inserted]| inserted.clone()),
            is_text_at_left: self.is_text_at_left(tool),
        })
    }

    /// The window must not cover the text that the user writes.
    fn is_text_at_left(&self, tool: &dyn InteractiveTool) -> bool {
        let values = tool.commit_values();
        let mut places = ["points", "anchor", "location", "placement"].into_iter();
        let place = places.find_map(|field| super::view_panels::points_of(&values, field).pop());
        let Some((place, scene)) = place.zip(self.active_sheet()) else {
            return false;
        };
        place[0] < LEFT_PART * scene.size_mm[0]
    }
}

fn fields_of(tool: &dyn InteractiveTool) -> Option<Fields> {
    let id = tool.command_id();
    if is_text_command(id) {
        return Some(NOTE_FIELDS);
    }
    if [GENERAL_DIMENSION, ORDINATE_EDITOR].contains(&id) {
        return Some(DIMENSION_FIELDS);
    }
    super::view_panels::is_view_panel(id).then_some(LABEL_FIELDS)
}

impl TextSession {
    fn new(fields: Fields, text: GuiRichText) -> Self {
        // A caption has no model, and the first list of a note is for the model.
        let kind = [KINDS[0], SHEET_KIND][usize::from(fields == LABEL_FIELDS)];
        Self {
            fields,
            before: text.clone(),
            text,
            kind,
            name: String::new(),
            digits: START_DIGITS,
        }
    }
}

fn choose_text_kind(session: &mut TextSession, option: &str) -> Result<(), String> {
    let kind = KINDS
        .into_iter()
        .find(|kind| *kind == option)
        .ok_or_else(|| format!("Type: expected one of {KINDS:?}, got {option:?}"))?;
    session.kind = kind;
    session.name.clear();
    Ok(())
}

fn choose_text_precision(session: &mut TextSession, option: &str) -> Result<(), String> {
    let digits = PRECISIONS
        .iter()
        .position(|name| *name == option)
        .ok_or_else(|| format!("Precision: expected one of {PRECISIONS:?}, got {option:?}"))?;
    session.digits = digits as u8;
    Ok(())
}

fn text_of(
    values: &BTreeMap<String, PanelValue>,
    [text, runs]: Fields,
) -> Result<GuiRichText, String> {
    let (plain, encoded) = (text_value(values, text), text_value(values, runs));
    if encoded.is_empty() {
        return Ok(GuiRichText::plain(plain));
    }
    let runs: Vec<GuiTextRun> = serde_json::from_str(encoded)
        .map_err(|cause| format!("{runs}: expected pieces of text, got {encoded:?}: {cause}"))?;
    // A text without a style has no pieces.
    Ok(if runs.is_empty() {
        GuiRichText::plain(plain)
    } else {
        GuiRichText { runs }
    })
}

fn text_value<'a>(values: &'a BTreeMap<String, PanelValue>, field: &str) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Text(value)) => value.as_str(),
        _ => "",
    }
}

/// The lists for the look of the letters. A list with one option shows a value that the user
/// cannot change here.
fn format_choices(tool: &dyn InteractiveTool, fields: Fields) -> Vec<GuiTextChoice> {
    // The style in the panel of a view is for its lines, not for its caption.
    let own = match fields == NOTE_FIELDS {
        true => list_fields(&tool.panel_spec()),
        false => BTreeMap::new(),
    };
    let list = |id: &'static str, label, fixed: &str| {
        let fixed = || (vec![fixed.to_owned()], fixed.to_owned());
        let (options, selected) = own.get(id).cloned().unwrap_or_else(fixed);
        text_choice(id, label, options, selected)
    };
    vec![
        list("preset", "Style Preset", "None"),
        list("style", "Note Style", "Note Text (ANSI)"),
        list("font", "Font", "Liberation Sans"),
        list("height", "Size", "0.120 in"),
        list("paragraph", "Paragraph", "Left"),
    ]
}

/// The options and the selected option of each list in a panel.
fn list_fields(panel: &PropertyPanelSpec) -> BTreeMap<String, (Vec<String>, String)> {
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    let lists = controls.filter_map(|control| match control {
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } => Some((id.clone(), (options.clone(), selected.clone()))),
        _ => None,
    });
    lists.collect()
}

fn property_choices(
    session: &TextSession,
    source: Option<String>,
    values: &[[String; 3]],
) -> Vec<GuiTextChoice> {
    let source = source.unwrap_or_default();
    let sources = [source.clone()].into_iter().filter(|name| !name.is_empty());
    let kinds = KINDS.map(str::to_owned).into();
    let precisions = PRECISIONS.map(str::to_owned).into();
    let precision = PRECISIONS[usize::from(session.digits)].to_owned();
    vec![
        text_choice("kind", "Type", kinds, session.kind.to_owned()),
        text_choice("source", "Source", sources.collect(), source.clone()),
        name_choice(session, values),
        text_choice("precision", "Precision", precisions, precision),
    ]
}

/// The names of the properties; the row of a parameter also tells its value.
fn name_choice(session: &TextSession, values: &[[String; 3]]) -> GuiTextChoice {
    let is_parameter = session.kind.starts_with(PARAMETER_KINDS);
    let names = values.iter().map(|[name, value, _]| match is_parameter {
        true => format!("{name} = {value}"),
        false => name.clone(),
    });
    let names: Vec<String> = names.collect();
    let selected = values.iter().position(|[name, ..]| *name == session.name);
    let selected = selected.map_or_else(String::new, |index| names[index].clone());
    let label = ["Property", "Parameter"][usize::from(is_parameter)];
    text_choice("name", label, names, selected)
}

const fn text_choice(
    id: &'static str,
    label: &'static str,
    options: Vec<String>,
    selected: String,
) -> GuiTextChoice {
    GuiTextChoice {
        id,
        label,
        options,
        selected,
    }
}

#[cfg(test)]
#[path = "text_editor_tests.rs"]
mod tests;
