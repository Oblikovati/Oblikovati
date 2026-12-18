// SPDX-License-Identifier: GPL-2.0-only
//! Focused 2D sketch HUD dimension field and its in-canvas edit buffer (ADR-0048 level 2, #4306).

/// Which HUD field owns keyboard focus and the text typed into it but not yet committed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct HudFocus {
    index: Option<usize>,
    buffer: String,
}

impl HudFocus {
    /// Drop focus and any uncommitted text.
    pub(super) fn clear(&mut self) {
        self.index = None;
        self.buffer.clear();
    }

    /// Return the focused field index, if a HUD field owns keyboard focus.
    pub(super) fn index(&self) -> Option<usize> {
        self.index
    }

    /// Return the uncommitted text typed into the focused field.
    pub(super) fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Focus field `index` and start a fresh edit buffer.
    pub(super) fn focus(&mut self, index: usize) {
        self.index = Some(index);
        self.buffer.clear();
    }

    /// Focus the first field when nothing is focused and `field_count > 0`.
    pub(super) fn arm(&mut self, field_count: usize) {
        if self.index.is_none() && field_count > 0 {
            self.focus(0);
        }
    }

    /// Append `ch` to the buffer when a field is focused; report whether it was accepted.
    pub(super) fn push(&mut self, ch: char) -> bool {
        if self.index.is_none() {
            return false;
        }
        self.buffer.push(ch);
        true
    }

    /// Remove the last buffered character; report whether one was removed.
    pub(super) fn pop(&mut self) -> bool {
        self.index.is_some() && self.buffer.pop().is_some()
    }

    /// Take the buffered text, leaving the buffer empty; `None` when nothing was typed.
    pub(super) fn take(&mut self) -> Option<String> {
        if self.index.is_none() || self.buffer.is_empty() {
            return None;
        }
        Some(std::mem::take(&mut self.buffer))
    }

    /// Move focus to the next of `field_count` fields, wrapping, with a fresh buffer.
    pub(super) fn cycle(&mut self, field_count: usize) {
        let Some(current) = self.index else {
            return;
        };
        if field_count > 0 {
            self.focus((current + 1) % field_count);
        }
    }
}

impl super::SketchPanelInteraction {
    /// Return the HUD dimension field that currently owns keyboard focus, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert!(hook.focused_hud_field().is_none());
    /// hook.record_pick([0.0, 0.0]);
    /// assert_eq!(hook.focused_hud_field().map(|f| f.id.as_str()), Some("length"));
    /// ```
    pub fn focused_hud_field(&self) -> Option<&super::SketchHudField> {
        self.hud_focus
            .index()
            .and_then(|index| self.hud_fields.get(index))
    }

    /// Return the uncommitted text typed into the focused HUD field.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// assert_eq!(SketchPanelInteraction::default().hud_edit_buffer(), "");
    /// ```
    pub fn hud_edit_buffer(&self) -> &str {
        self.hud_focus.buffer()
    }

    /// Give keyboard focus to the HUD field `field_id`; returns `false` when it does not exist.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert!(hook.focus_hud_field("angle"));
    /// assert!(!hook.focus_hud_field("radius"));
    /// ```
    pub fn focus_hud_field(&mut self, field_id: &str) -> bool {
        let Some(index) = self.hud_fields.iter().position(|f| f.id == field_id) else {
            return false;
        };
        self.hud_focus.focus(index);
        true
    }

    /// Append `ch` to the focused HUD field's edit buffer; `false` when no field is focused.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Circle);
    /// assert!(!hook.push_hud_char('5'));
    /// hook.focus_hud_field("diameter");
    /// assert!(hook.push_hud_char('5'));
    /// assert_eq!(hook.hud_edit_buffer(), "5");
    /// ```
    pub fn push_hud_char(&mut self, ch: char) -> bool {
        self.hud_focus.push(ch)
    }

    /// Delete the last character of the focused HUD field's edit buffer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Circle);
    /// hook.focus_hud_field("diameter");
    /// hook.push_hud_char('4');
    /// assert!(hook.pop_hud_char());
    /// assert_eq!(hook.hud_edit_buffer(), "");
    /// ```
    pub fn pop_hud_char(&mut self) -> bool {
        self.hud_focus.pop()
    }

    /// Take `(field_id, text)` typed into the focused HUD field, clearing the buffer;
    /// `None` when no field is focused or nothing was typed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Circle);
    /// hook.focus_hud_field("diameter");
    /// hook.push_hud_char('8');
    /// assert_eq!(hook.take_hud_edit(), Some(("diameter".into(), "8".into())));
    /// assert_eq!(hook.take_hud_edit(), None);
    /// ```
    pub fn take_hud_edit(&mut self) -> Option<(String, String)> {
        let field_id = self.focused_hud_field()?.id.clone();
        let text = self.hud_focus.take()?;
        Some((field_id, text))
    }

    /// Move HUD keyboard focus to the next field (wrapping) with a fresh edit buffer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// hook.focus_hud_field("length");
    /// hook.cycle_hud_focus();
    /// assert_eq!(hook.focused_hud_field().map(|f| f.id.as_str()), Some("angle"));
    /// ```
    pub fn cycle_hud_focus(&mut self) {
        self.hud_focus.cycle(self.hud_fields.len());
    }
}
