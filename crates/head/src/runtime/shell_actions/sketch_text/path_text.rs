// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Text: a text that follows a line or an arc of the open sketch (#4430).
//!
//! The user selects the curve first, and then writes the text in the window. The sketch gets the
//! text with Update or OK. Cancel keeps what Update wrote.

use super::{
    FONTS, SketchTextSession, TextTarget, content::TextContent, format, format::set_format,
    presets::NamedContent, text_choice, values::shown_fixed,
};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::{Dimension, DocumentId, DocumentSketchId, UnitsOfMeasure};
use oblikovati_gui::{
    GuiPathFollow, GuiPathTextAction as Ask, GuiPathTextChoice as Choice, GuiPathTextWindow,
    GuiRichText, GuiShellAction, GuiSketchTextControls,
};
use oblikovati_workspace::{DocumentFiles, PathTextLayout};

const COMMAND: &str = "Sketch.GeometryText";
const PICK_PROMPT: &str = "Geometry Text: select a line or an arc";
const WRITE_PROMPT: &str = "Geometry Text: enter the text";

/// The text in the window. It can be different from the text of the sketch until Update.
struct PathTextSession {
    document: DocumentId,
    sketch: DocumentSketchId,
    /// `None` before the first Update of a new text.
    text: Option<u64>,
    content: TextContent,
    layout: PathTextLayout,
}

#[derive(Default)]
pub(super) struct PathTextState {
    /// The next click in the view selects the curve.
    picks_path: bool,
    open: Option<PathTextSession>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Ask for the curve of a new text. False for each other command.
    pub(in crate::runtime) fn try_path_text_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if self.active_sketch().is_none() {
            return Err("Geometry Text: expected an open 2D sketch; edit a sketch first".into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_sketch_selection();
        self.frame.sketch_text.on_path = PathTextState {
            picks_path: true,
            open: None,
        };
        self.status_message = PICK_PROMPT.into();
        Ok(true)
    }

    pub(super) fn path_text_is_active(&self) -> bool {
        let state = &self.frame.sketch_text.on_path;
        state.picks_path || state.open.is_some()
    }

    /// The command takes each click in the view, thus a click cannot start different work.
    pub(super) fn press_for_path_text(&mut self, pixel: [i32; 2]) -> bool {
        if self.pixel_is_over_ui(pixel) {
            return false;
        }
        self.note_cursor(pixel);
        if self.frame.sketch_text.on_path.picks_path {
            let at = self.sketch_position(pixel);
            let taken = at.and_then(|(point, radius)| {
                let path = self.workspace.text_path_near(point, radius);
                path.map_or(Ok(()), |path| self.take_text_path(path))
            });
            taken.unwrap_or_else(|cause| self.status_message = cause);
        }
        true
    }

    fn take_text_path(&mut self, path: u64) -> Result<(), String> {
        self.frame.sketch_text.on_path.picks_path = false;
        if let Some(session) = &mut self.frame.sketch_text.on_path.open {
            session.layout.path = path;
            self.mark_text_path();
            return Ok(());
        }
        let content = TextContent::default();
        self.open_path_text(None, content, PathTextLayout::on(path))
    }

    pub(super) fn open_path_text(
        &mut self,
        text: Option<u64>,
        content: TextContent,
        layout: PathTextLayout,
    ) -> Result<(), String> {
        let (document, sketch, _) = self.text_key(0)?;
        let session = PathTextSession {
            document,
            sketch,
            text,
            content,
            layout,
        };
        self.frame.sketch_pick = None;
        self.show_path_text(session);
        Ok(())
    }

    fn show_path_text(&mut self, session: PathTextSession) {
        self.frame.sketch_text.revision += 1;
        self.frame.sketch_text.on_path = PathTextState {
            picks_path: false,
            open: Some(session),
        };
        self.mark_text_path();
    }

    /// The user sees which curve the text gets, before the text goes there.
    pub(super) fn mark_text_path(&mut self) {
        if let Some(session) = &self.frame.sketch_text.on_path.open {
            let path = session.layout.path;
            self.workspace.select_sketch_entity(path, false);
            self.status_message = WRITE_PROMPT.into();
        }
    }

    /// Use a control of the window; `None` for each other action.
    pub(in crate::runtime) fn path_text_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::PathText(asked) = action else {
            return None;
        };
        Some(self.use_path_text(asked))
    }

    fn use_path_text(&mut self, asked: &Ask) -> Result<(), String> {
        match asked {
            Ask::Text(text) => {
                let content = &mut self.path_text_session()?.content;
                content.runs.clone_from(&text.runs);
            }
            Ask::Choose(id, option) => self.choose_for_path_text(id, option)?,
            Ask::PickPath => self.wait_for_text_path(),
            Ask::FormatText => self.format_path_text()?,
            Ask::Update => self.write_path_text()?,
            Ask::Accept => {
                self.write_path_text()?;
                self.end_path_text();
            }
            Ask::Cancel => self.end_path_text(),
        }
        Ok(())
    }

    fn wait_for_text_path(&mut self) {
        self.frame.sketch_text.on_path.picks_path = true;
        self.status_message = PICK_PROMPT.into();
    }

    fn path_text_session(&mut self) -> Result<&mut PathTextSession, String> {
        let session = self.frame.sketch_text.on_path.open.as_mut();
        session.ok_or_else(|| "Geometry Text: expected an open text, got none".into())
    }

    fn choose_for_path_text(&mut self, id: &str, option: &str) -> Result<(), String> {
        let units = self.text_units();
        let session = self.path_text_session()?;
        if set_layout(&mut session.layout, (id, option), &units)?
            || set_format(&mut session.content, (id, option), &units)?
        {
            return Ok(());
        }
        Err(format!(
            "Geometry Text: {id:?}: expected a control of the window"
        ))
    }

    /// Put the text of the window into the sketch as one undo step, if it is different.
    fn write_path_text(&mut self) -> Result<(), String> {
        let session = self.path_text_session()?;
        if session.content.is_blank() {
            return Err("Geometry Text: enter a text, or press Cancel".into());
        }
        let (text, content) = (session.text, session.content.clone());
        let layout = session.layout.clone();
        if self.sketch_has_path_text(text, &content, &layout) {
            return Ok(());
        }
        let style = format::stored_style(&content);
        let written = self.workspace.write_path_text(text, style, &layout);
        let text = written.map_err(|cause| cause.to_string())?;
        self.path_text_session()?.text = Some(text);
        self.sync_display_from_workspace()?;
        self.mark_text_path();
        Ok(())
    }

    fn sketch_has_path_text(
        &self,
        text: Option<u64>,
        content: &TextContent,
        layout: &PathTextLayout,
    ) -> bool {
        text.is_some_and(|text| {
            let stored = self.stored_text(text);
            stored.is_ok_and(|stored| stored.is_same_as(content))
                && self.workspace.text_path_layout(text).as_ref() == Some(layout)
        })
    }

    /// Open Format Text above the window; its OK gives the content back.
    fn format_path_text(&mut self) -> Result<(), String> {
        self.read_text_presets()?;
        let content = self.path_text_session()?.content.clone();
        let (document, sketch, _) = self.text_key(0)?;
        let now = NamedContent {
            content: content.clone(),
            ..Default::default()
        };
        self.start_text_window(SketchTextSession {
            document,
            sketch,
            target: TextTarget::OnPath,
            before: content,
            now,
            source: Default::default(),
            is_text_at_left: self.cursor_is_at_left(),
        });
        self.mark_text_path();
        Ok(())
    }

    /// Format Text gives its content back to the window; the sketch does not change.
    pub(super) fn take_formatted_path_text(&mut self) -> Result<(), String> {
        let content = self.sketch_text_session()?.now.content.clone();
        self.path_text_session()?.content = content;
        self.frame.sketch_text.revision += 1;
        self.frame.sketch_text.open = None;
        self.mark_text_path();
        Ok(())
    }

    /// End the command. The sketch keeps the text of the last Update.
    pub(in crate::runtime) fn end_path_text(&mut self) {
        if !self.path_text_is_active() {
            return;
        }
        self.frame.sketch_text.on_path = PathTextState::default();
        self.clear_sketch_selection();
        self.status_message = self.resting_status();
    }

    /// Escape ends the selection of a different curve first, and then the command.
    pub(in crate::runtime) fn escape_path_text(&mut self) -> bool {
        if !self.path_text_is_active() {
            return false;
        }
        let state = &mut self.frame.sketch_text.on_path;
        if state.picks_path && state.open.is_some() {
            state.picks_path = false;
            self.status_message = WRITE_PROMPT.into();
            return true;
        }
        self.end_path_text();
        true
    }

    /// The window ends with its sketch. A text that Undo removed is new again for Update.
    pub(in crate::runtime) fn follow_path_text(&mut self) {
        if !self.path_text_is_active() {
            return;
        }
        if !self.path_text_is_in_its_sketch() {
            return self.end_path_text();
        }
        let Some(session) = self.frame.sketch_text.on_path.open.as_mut() else {
            return;
        };
        let layout = |text: &u64| self.workspace.text_path_layout(*text);
        session.text = session.text.filter(|text| layout(text).is_some());
    }

    fn path_text_is_in_its_sketch(&self) -> bool {
        let place = (self.workspace.active_document_id(), self.active_sketch());
        match &self.frame.sketch_text.on_path.open {
            Some(session) => place == (Some(session.document), Some(session.sketch)),
            None => place.1.is_some(),
        }
    }

    pub(in crate::runtime) fn shown_path_text(&self) -> Option<GuiPathTextWindow> {
        let state = &self.frame.sketch_text.on_path;
        let session = state.open.as_ref()?;
        let (content, units) = (&session.content, self.text_units());
        let own = Some(content.font.as_str()).filter(|font| !FONTS.contains(font));
        let fonts = FONTS.into_iter().chain(own).map(str::to_owned).collect();
        let is_arc = self.workspace.text_path_is_arc(session.layout.path);
        Some(GuiPathTextWindow {
            text: GuiRichText {
                runs: content.runs.clone(),
            },
            font: text_choice(Choice::FONT, "Font", fonts, content.font.clone()),
            follow: shown_layout(&session.layout, is_arc, &units),
            controls: GuiSketchTextControls {
                revision: self.frame.sketch_text.revision,
                ..format::shown_letters(content, units)
            },
            picks_path: state.picks_path,
        })
    }
}

fn shown_layout(layout: &PathTextLayout, is_arc: bool, units: &UnitsOfMeasure) -> GuiPathFollow {
    GuiPathFollow {
        is_arc,
        second_direction: layout.second_direction,
        second_position: layout.second_position,
        fits_text: layout.fits_text,
        start_angle: shown_fixed((layout.start_angle, Dimension::Angle), 2, units),
        offset: shown_fixed((layout.offset, Dimension::Length), 3, units),
        stretch: layout.stretch_percent.to_string(),
    }
}

/// Give the option of one control to the layout; false when it is not a control of the layout.
fn set_layout(
    layout: &mut PathTextLayout,
    (id, option): (&str, &str),
    units: &UnitsOfMeasure,
) -> Result<bool, String> {
    let is_second = option == Choice::SECOND;
    match id {
        Choice::DIRECTION => layout.second_direction = is_second,
        Choice::POSITION => layout.second_position = is_second,
        Choice::FIT => layout.fits_text = option == Choice::ON,
        Choice::START_ANGLE => {
            layout.start_angle = measure(option, Dimension::Angle, units)?;
        }
        Choice::OFFSET => layout.offset = measure(option, Dimension::Length, units)?,
        Choice::STRETCH => layout.stretch_percent = format::number(option)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn measure(typed: &str, dimension: Dimension, units: &UnitsOfMeasure) -> Result<f64, String> {
    let read = units.parse(typed, dimension).ok();
    let read = read.filter(|it| it.dimension == dimension);
    read.map(|it| it.value)
        .ok_or_else(|| format!("Geometry Text: {typed:?}: expected a value of {dimension:?}"))
}

#[cfg(test)]
#[path = "path_text_tests.rs"]
mod tests;
