// SPDX-License-Identifier: GPL-2.0-only
//! The text in the window, the selected letters, and the changes of the user (#4429).

use super::rich_text::{GuiRichText, GuiTextField, GuiTextRun, letters_before};
use std::ops::Range;

/// The text that the user edits, before the host has its last change.
#[derive(Default)]
pub(super) struct TextDraft {
    pub(super) shown: GuiRichText,
    /// The letters as the text area of ImGui edits them.
    pub(super) buffer: String,
    /// The selected letters; the button that uses them takes the focus from the text.
    pub(super) selection: Range<usize>,
    /// The look for the next letters, when the user changed it with no letter selected.
    pen: Option<GuiTextRun>,
}

impl TextDraft {
    pub(super) fn start(text: &GuiRichText) -> Self {
        let buffer = text.text();
        let end = buffer.chars().count();
        Self {
            shown: text.clone(),
            buffer,
            selection: end..end,
            pen: None,
        }
    }

    /// The look of the selected letters, or the look that the next letter gets.
    pub(super) fn look(&self) -> GuiTextRun {
        if let Some(pen) = &self.pen {
            return pen.clone();
        }
        let at = match self.selection.is_empty() {
            true => self.selection.start.saturating_sub(1),
            false => self.selection.start,
        };
        let letter = self.shown.letters().nth(at);
        letter.map_or_else(GuiTextRun::default, |(_, look)| look)
    }

    /// The selected letters, or all letters when none is selected.
    pub(super) fn selection_or_all(&self) -> Range<usize> {
        match self.selection.is_empty() {
            true => 0..self.buffer.chars().count(),
            false => self.selection.clone(),
        }
    }

    /// Change the look of the selected letters; with none, change the look of the next letters.
    pub(super) fn restyle(&mut self, change: impl Fn(&mut GuiTextRun)) {
        if self.selection.is_empty() {
            let mut pen = self.look().look_of_new_letters();
            change(&mut pen);
            self.pen = Some(pen);
            return;
        }
        self.shown = self.shown.with_look(self.selection.clone(), change);
    }

    /// Change the look of the selected letters, or of the full text.
    pub(super) fn restyle_all(&mut self, change: impl Fn(&mut GuiTextRun)) {
        if self.buffer.is_empty() {
            return self.restyle(change);
        }
        self.shown = self.shown.with_look(self.selection_or_all(), change);
    }

    /// Put a value into the text; a value with a source stays connected with it.
    pub(super) fn insert(&mut self, text: &str, source: &str) {
        let mut piece = self.pen.take();
        let piece = piece.get_or_insert_with(|| self.new_look());
        text.clone_into(&mut piece.text);
        piece.field = (!source.is_empty()).then(|| self.next_field(source));
        self.shown = self.shown.with_piece(self.selection.clone(), piece);
        self.buffer = self.shown.text();
        let end = self.selection.start + text.chars().count();
        self.selection = end..end;
    }

    fn new_look(&self) -> GuiTextRun {
        self.shown.look_for_new_letters(self.selection.start)
    }

    fn next_field(&self, source: &str) -> GuiTextField {
        let fields = self.shown.runs.iter().filter_map(|run| run.field.as_ref());
        let last = fields.map(|field| field.nth).max().unwrap_or(0);
        GuiTextField {
            source: source.to_owned(),
            nth: last + 1,
        }
    }

    /// Take a new text and its selected letters from a tool of the window.
    pub(super) fn rewrite(&mut self, text: GuiRichText, selection: Range<usize>) {
        self.buffer = text.text();
        self.shown = text;
        self.selection = selection;
    }

    /// The text area has the keyboard, and these bytes of it are selected.
    pub(super) fn select_bytes(&mut self, bytes: Range<usize>) {
        let letter = |byte| letters_before(&self.buffer, byte);
        let selection = letter(bytes.start)..letter(bytes.end);
        // The user went to a different place, where the letters have their own look.
        if selection != self.selection {
            self.pen = None;
        }
        self.selection = selection;
    }

    /// The user typed in the text area.
    pub(super) fn take_typed(&mut self) {
        self.shown = self.shown.changed_with(&self.buffer, self.pen.as_ref());
    }
}
