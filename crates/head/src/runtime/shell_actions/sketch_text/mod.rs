// SPDX-License-Identifier: GPL-2.0-only
//! The Format Text window for a text of the open sketch (#4429).
//!
//! The document does not change until the user accepts the text. The view shows a sketch that has
//! the text of the window.

mod content;
mod format;
mod path_text;
mod presets;
mod values;

use super::{
    WireRequest,
    sheet_tools::text_sources::{ValueSource, text_choice},
};
use crate::runtime::{
    DesktopRuntime, input_routing::left_button_press_position, prompt_preferences,
};
use content::TextContent;
use format::{changes, new_text, set_format, shown_letters};
use oblikovati_api::wire::{METHOD_SKETCH_ADD_TEXT, METHOD_SKETCH_EDIT_TEXT, SketchTextResult};
use oblikovati_foundation::{DocumentId, DocumentSketchId, Instant};
use oblikovati_gui::{
    GuiRichText, GuiShellAction, GuiSketchTextControls, GuiTextEdit, GuiTextEditor,
    GuiViewportMenu, GuiViewportMenuRow,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;
use presets::{NamedContent, SavedPresets, TextKey, TextPresets};
use std::time::Duration;

pub(super) const SKETCH_TEXT: &str = "Sketch.Text";
const PRESETS_KEY: &str = "sketch_text_presets";
const FONTS: [&str; 3] = ["Tahoma", "Arial", "Times New Roman"];
/// The longest time between two clicks of a client, which have no time of the window.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);
/// The two presses of a double-click can be this number of pixels apart.
const DOUBLE_CLICK_REACH: i32 = 4;

/// The text that the window writes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TextTarget {
    /// A new text at this place of the sketch plane, in centimeters.
    New([f64; 2]),
    Existing(u64),
    /// The text of the Geometry-Text window, which writes it.
    OnPath,
}

struct SketchTextSession {
    document: DocumentId,
    sketch: DocumentSketchId,
    target: TextTarget,
    before: TextContent,
    now: NamedContent,
    source: ValueSource,
    is_text_at_left: bool,
}

/// The window for a text of a sketch, and what it keeps between two texts.
#[derive(Default)]
pub(in crate::runtime) struct SketchTextState {
    open: Option<SketchTextSession>,
    presets: TextPresets,
    reads_presets: bool,
    /// Tells the window that the host replaced the text.
    revision: u64,
    last_press: Option<(Instant, [i32; 2])>,
    /// The window tells before each press if it came fast after the press before it.
    is_repeated: bool,
    on_path: path_text::PathTextState,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Take the presses that open the window; the other events stay.
    pub(in crate::runtime) fn take_sketch_text_presses(
        &mut self,
        mut events: Vec<ViewportEvent>,
    ) -> Vec<ViewportEvent> {
        events.retain(|event| {
            if let ViewportEvent::Input(ViewportInput::RepeatedPress(repeated)) = event {
                self.frame.sketch_text.is_repeated = *repeated;
            }
            let press = left_button_press_position(event);
            !press.is_some_and(|pixel| self.press_for_sketch_text(pixel))
        });
        events
    }

    fn press_for_sketch_text(&mut self, pixel: [i32; 2]) -> bool {
        if self.path_text_is_active() && !self.sketch_text_is_open() {
            return self.press_for_path_text(pixel);
        }
        let can_open = self.active_sketch().is_some()
            && !self.sketch_text_is_open()
            && !self.pixel_is_over_ui(pixel);
        let target = can_open.then(|| self.pressed_text(pixel)).flatten();
        let Some(existing) = target else {
            return false;
        };
        self.note_cursor(pixel);
        let opened = match existing {
            Some(text) => self.open_existing_text(text),
            None => self.open_new_text(pixel),
        };
        opened.unwrap_or_else(|cause| self.status_message = cause);
        self.shell.note_view_press();
        true
    }

    /// The outer value is the wish for the window; the inner one is an existing text.
    fn pressed_text(&mut self, pixel: [i32; 2]) -> Option<Option<u64>> {
        let tool = self.workspace.repl().active_tool();
        match tool.map(|tool| tool.command_id() == SKETCH_TEXT) {
            Some(is_text) => is_text.then_some(None),
            None => self.double_clicked_text(pixel).map(Some),
        }
    }

    /// The window measures the time between two presses of the user. The time at which the frames
    /// handle them is longer when the frames are slow, and the text then did not open (#4430).
    fn double_clicked_text(&mut self, pixel: [i32; 2]) -> Option<u64> {
        let state = &mut self.frame.sketch_text;
        let is_repeated = std::mem::take(&mut state.is_repeated);
        let (at, before) = state.last_press.replace((Instant::now(), pixel))?;
        let is_near = (0..2).all(|axis| (pixel[axis] - before[axis]).abs() <= DOUBLE_CLICK_REACH);
        if !is_near || !(is_repeated || at.elapsed() <= DOUBLE_CLICK) {
            return None;
        }
        let (point, radius) = self.sketch_position(pixel).ok()?;
        let on_curve = self.workspace.path_text_near(point, radius);
        if on_curve.is_some() {
            return on_curve;
        }
        let near = self.workspace.sketch_entities_near(point, radius);
        self.text_of_entities(near.into_iter().map(|(entity, _)| entity))
    }

    fn open_new_text(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let (at, _) = self.sketch_position(pixel)?;
        self.read_text_presets()?;
        let now = self.frame.sketch_text.presets.new_text();
        self.open_text(TextTarget::New(at), TextContent::default(), now)?;
        self.preview_sketch_text()
    }

    fn open_existing_text(&mut self, text: u64) -> Result<(), String> {
        self.read_text_presets()?;
        let content = self.stored_text(text)?;
        if let Some(layout) = self.workspace.text_path_layout(text) {
            return self.open_path_text(Some(text), content, layout);
        }
        let key = self.text_key(text)?;
        let now = NamedContent {
            content: content.clone(),
            preset: self.frame.sketch_text.presets.owner(key),
            is_last_used: false,
        };
        self.open_text(TextTarget::Existing(text), content, now)
    }

    fn open_text(
        &mut self,
        target: TextTarget,
        before: TextContent,
        now: NamedContent,
    ) -> Result<(), String> {
        let (document, sketch, _) = self.text_key(0)?;
        let session = SketchTextSession {
            document,
            sketch,
            target,
            before,
            now,
            source: ValueSource::default(),
            is_text_at_left: self.cursor_is_at_left(),
        };
        self.start_text_window(session);
        Ok(())
    }

    fn start_text_window(&mut self, session: SketchTextSession) {
        self.shell.close_property_panel();
        // The marks of a selection are above the text and hide its color.
        self.clear_sketch_selection();
        self.frame.sketch_pick = None;
        let state = &mut self.frame.sketch_text;
        (state.revision, state.open) = (state.revision + 1, Some(session));
        self.status_message = "Format Text: enter the text".into();
    }

    /// The window must not cover the text that the user writes.
    fn cursor_is_at_left(&self) -> bool {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let half = i64::from(extent[0]) / 2;
        self.sketch_cursor()
            .is_some_and(|at| i64::from(at[0]) < half)
    }

    fn text_key(&self, text: u64) -> Result<TextKey, String> {
        let document = self.workspace.active_document_id();
        let place = document.zip(self.active_sketch());
        let (document, sketch) = place.ok_or("Format Text: expected an open sketch, got none")?;
        Ok((document, sketch, text))
    }

    /// The window is open, and its sketch is still the open one.
    pub(in crate::runtime) fn sketch_text_is_open(&self) -> bool {
        self.open_sketch_text().is_some()
    }

    fn open_sketch_text(&self) -> Option<&SketchTextSession> {
        let session = self.frame.sketch_text.open.as_ref()?;
        let place = (self.workspace.active_document_id(), self.active_sketch());
        (place == (Some(session.document), Some(session.sketch))).then_some(session)
    }

    /// Do what the user did in the window.
    pub(super) fn edit_sketch_text(&mut self, edit: &GuiTextEdit) -> Result<(), String> {
        match edit {
            GuiTextEdit::Open(text) => return self.open_existing_text(*text),
            GuiTextEdit::Accept => return self.accept_sketch_text(),
            GuiTextEdit::Cancel => {
                self.cancel_sketch_text();
                return Ok(());
            }
            GuiTextEdit::Text(text) => {
                self.sketch_text_session()?
                    .now
                    .content
                    .runs
                    .clone_from(&text.runs);
            }
            GuiTextEdit::Choose(id, option) => self.choose_for_sketch_text(id, option)?,
        }
        self.preview_sketch_text()
    }

    fn sketch_text_session(&mut self) -> Result<&mut SketchTextSession, String> {
        let session = self.frame.sketch_text.open.as_mut();
        session.ok_or_else(|| "Format Text: expected an open text, got none".into())
    }

    fn choose_for_sketch_text(&mut self, id: &str, option: &str) -> Result<(), String> {
        let units = self.text_units();
        let session = self.sketch_text_session()?;
        if session.source.choose(id, option)? {
            return Ok(());
        }
        if set_format(&mut session.now.content, (id, option), &units)? {
            return Ok(());
        }
        let state = &mut self.frame.sketch_text;
        if let Some(session) = &mut state.open {
            let is_replaced = state.presets.change(id, option, &mut session.now)?;
            state.revision += u64::from(is_replaced);
        }
        self.save_text_presets()
    }

    fn read_text_presets(&mut self) -> Result<(), String> {
        if std::mem::replace(&mut self.frame.sketch_text.reads_presets, true) {
            return Ok(());
        }
        let Some(options) = self.frame.prompt_prefs_path.as_deref() else {
            return Ok(());
        };
        let saved: Option<SavedPresets> = prompt_preferences::load_section(options, PRESETS_KEY)?;
        self.frame.sketch_text.presets.saved = saved.unwrap_or_default();
        Ok(())
    }

    fn save_text_presets(&self) -> Result<(), String> {
        let Some(options) = self.frame.prompt_prefs_path.as_deref() else {
            return Ok(());
        };
        let saved = &self.frame.sketch_text.presets.saved;
        prompt_preferences::save_section(options, PRESETS_KEY, saved)
    }

    /// Show the open sketch with the text of the window. The document gets its state back.
    fn preview_sketch_text(&mut self) -> Result<(), String> {
        let request = self.sketch_text_request()?;
        let shown = self.in_trial("Format Text", |rt| {
            request.map_or(Ok(Vec::new()), |it| rt.request_reply(&it))?;
            let shown = rt.workspace.active_display_snapshot();
            shown.map_err(|cause| cause.to_string())
        })?;
        if let Some(shown) = shown {
            self.frame.sketches.show(shown.sketches);
            self.frame.scene_dirty = true;
        }
        Ok(())
    }

    /// The call that writes the text of the window; `None` when there is nothing to write.
    fn sketch_text_request(&self) -> Result<Option<WireRequest>, String> {
        let session = self.open_sketch_text();
        let session = session.ok_or("Format Text: expected the sketch of the text to be open")?;
        let sketch_index = self.sketch_index(session.sketch)?;
        let (content, before) = (&session.now.content, &session.before);
        if content.is_blank() || content.is_same_as(before) {
            return Ok(None);
        }
        let request = match session.target {
            TextTarget::New(at) => {
                WireRequest::new(METHOD_SKETCH_ADD_TEXT, &new_text(sketch_index, at, content))
            }
            TextTarget::Existing(entity) => {
                let args = changes((sketch_index, entity), content, before);
                WireRequest::new(METHOD_SKETCH_EDIT_TEXT, &args)
            }
            TextTarget::OnPath => return Ok(None),
        };
        request.map(Some)
    }

    fn accept_sketch_text(&mut self) -> Result<(), String> {
        if self.sketch_text_session()?.target == TextTarget::OnPath {
            return self.take_formatted_path_text();
        }
        self.accept_plain_text()
    }

    fn accept_plain_text(&mut self) -> Result<(), String> {
        let request = self.sketch_text_request()?;
        let session = self.sketch_text_session()?;
        let (target, is_blank) = (session.target, session.now.content.is_blank());
        let text = match (request, target) {
            (Some(request), _) => self.written_text(&request)?,
            (None, TextTarget::Existing(_)) if is_blank => {
                return Err("Format Text: enter a text, or press Cancel".into());
            }
            (None, TextTarget::Existing(text)) => text,
            (None, TextTarget::New(_) | TextTarget::OnPath) => return self.close_sketch_text(),
        };
        let key = self.text_key(text)?;
        let accepted = self.sketch_text_session()?.now.clone();
        self.frame.sketch_text.presets.note_accepted(key, accepted);
        self.save_text_presets()?;
        self.close_sketch_text()
    }

    /// The identity of the text that the request wrote.
    fn written_text(&mut self, request: &WireRequest) -> Result<u64, String> {
        let reply = self.request_reply(request)?;
        let written = serde_json::from_slice::<SketchTextResult>(&reply);
        Ok(written.map_err(|cause| cause.to_string())?.entity_id)
    }

    /// Close the window. The Text command continues until the user stops it.
    fn close_sketch_text(&mut self) -> Result<(), String> {
        self.frame.sketch_text.open = None;
        // The click for the window selected the text, and its color hides the result.
        self.clear_sketch_selection();
        self.status_message = self.resting_status();
        self.mark_text_path();
        self.show_accepted_scene()
    }

    /// Close the window without its text; `false` when it is not open.
    pub(in crate::runtime) fn cancel_sketch_text(&mut self) -> bool {
        if !self.sketch_text_is_open() {
            return false;
        }
        if let Err(cause) = self.close_sketch_text() {
            self.status_message = cause;
        }
        true
    }

    /// The selected text can change in the window.
    pub(in crate::runtime) fn offer_text_edit(&self, menu: &mut Option<GuiViewportMenu>) {
        let idle = self.workspace.repl().active_tool().is_none();
        let selected = self.workspace.selected_sketch_entities();
        let text = self.text_of_entities(selected.into_iter());
        if let Some((menu, text)) = menu.as_mut().zip(text.filter(|_| idle)) {
            let open = GuiShellAction::EditText(GuiTextEdit::Open(text));
            menu.rows
                .insert(0, GuiViewportMenuRow::new("Edit Text", open));
        }
    }

    pub(in crate::runtime::shell_actions) fn shown_sketch_text(&self) -> Option<GuiTextEditor> {
        let session = self.open_sketch_text()?;
        let content = &session.now.content;
        let (source, values) = self.sketch_text_values(&session.source);
        let own = Some(content.font.as_str()).filter(|font| !FONTS.contains(font));
        let fonts = FONTS.into_iter().chain(own).map(str::to_owned).collect();
        Some(GuiTextEditor {
            text: GuiRichText {
                runs: content.runs.clone(),
            },
            format: vec![text_choice("font", "Font", fonts, content.font.clone())],
            property: session.source.lists(source, &values),
            inserted: session.source.inserted(&values),
            is_text_at_left: session.is_text_at_left,
        })
    }

    /// The controls that only a text of a sketch has.
    pub(in crate::runtime) fn shown_sketch_text_controls(&self) -> Option<GuiSketchTextControls> {
        let session = self.open_sketch_text()?;
        let (content, units) = (&session.now.content, self.text_units());
        Some(GuiSketchTextControls {
            revision: self.frame.sketch_text.revision,
            presets: self.frame.sketch_text.presets.shown(&session.now),
            inserted_source: self.inserted_source(&session.source),
            ..shown_letters(content, units)
        })
    }
}

#[cfg(test)]
#[path = "double_click_tests.rs"]
mod double_click_tests;
