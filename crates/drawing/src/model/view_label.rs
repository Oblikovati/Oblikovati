// SPDX-License-Identifier: GPL-2.0-only
//! The caption of a view: its text with the values of the view, and the formatting of the text (#4434).

use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, DrawingTextStyleRun, format_scale,
    text_note::sync_runs_with_text,
};
use oblikovati_api::types::{DRAWING_VIEW_DETAIL, DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION};

/// The places in a caption that show a value of the view.
const IDENTIFIER: &str = "<View Identifier>";
const SCALE: &str = "<Scale>";
/// The sheet of the parent, for a detail on a different sheet. A detail and its parent are on one
/// sheet now, and there the caption does not name it.
const PARENT_SHEET: &str = "<Parent Sheet>";

impl DrawingBaseViewDefinition {
    /// The caption as the sheet shows it; empty when the user hides it.
    /// Example: a section view with the identifier `A` and the standard caption starts with `"SECTION A-A"`.
    pub fn label(&self) -> String {
        if self.show_label() {
            self.with_values(&self.label_template())
        } else {
            String::new()
        }
    }

    /// The pieces of the caption with their formatting; none when the user hides the caption.
    pub(crate) fn styled_label(&self) -> Vec<DrawingTextStyleRun> {
        let text = self.label_template();
        if !self.show_label() || text.is_empty() {
            return Vec::new();
        }
        let mut runs = match &self.label_runs[..] {
            [] => vec![DrawingTextStyleRun::plain(text)],
            runs => sync_runs_with_text(runs, &text),
        };
        for run in &mut runs {
            run.text = self.with_values(&run.text);
        }
        runs
    }

    /// The caption with the places for the identifier and for the scale, as the user edits it.
    pub(crate) fn label_template(&self) -> String {
        if self.label_text.is_empty() {
            self.standard_label()
        } else {
            self.label_text.clone()
        }
    }

    pub(crate) fn label_runs(&self) -> &[DrawingTextStyleRun] {
        &self.label_runs
    }

    /// A caption that the user did not change stays the standard one, thus it follows the standard
    /// when a part of it is hidden later.
    pub(super) fn write_label(&mut self, text: &str) {
        let is_standard = text == self.standard_label();
        self.label_text = if is_standard { "" } else { text }.into();
    }

    fn with_values(&self, text: &str) -> String {
        text.replace(IDENTIFIER, self.display_identifier())
            .replace(SCALE, &format_scale(self.scale))
            .replace(PARENT_SHEET, "")
    }

    fn standard_label(&self) -> String {
        let title = match self.kind {
            DRAWING_VIEW_DETAIL => format!("DETAIL {IDENTIFIER}{PARENT_SHEET}"),
            DRAWING_VIEW_SECTION => format!("SECTION {IDENTIFIER}-{IDENTIFIER}"),
            DRAWING_VIEW_PROJECTED => match self.alignment_callout.as_deref() {
                Some(callout) if self.alignment_broken => format!("VIEW {callout}-{callout}"),
                _ => IDENTIFIER.to_owned(),
            },
            _ => IDENTIFIER.to_owned(),
        };
        match (self.show_name(), self.show_scale()) {
            (true, true) => format!("{title}  SCALE {SCALE}"),
            (true, false) => title,
            (false, true) => format!("SCALE {SCALE}"),
            (false, false) => String::new(),
        }
    }
}

impl DrawingDocument {
    /// Give the caption of a view its formatted text. Pieces that are all upright are not kept.
    pub(crate) fn format_view_label(
        &mut self,
        sheet: usize,
        name: &str,
        (text, runs): (&str, Vec<DrawingTextStyleRun>),
    ) -> Result<(), DrawingError> {
        let view = find_view_mut(self.sheet_mut(sheet)?, sheet, name)?;
        if text.contains('\0') {
            return Err(DrawingError(format!(
                "view {name:?}: expected caption text without NUL, got \"{}\"",
                text.escape_debug()
            )));
        }
        view.write_label(text);
        let is_formatted = runs.iter().any(|r| r.bold || r.italic || r.underline);
        view.label_runs = if is_formatted { runs } else { Vec::new() };
        Ok(())
    }
}

fn find_view_mut<'a>(
    target: &'a mut super::DrawingSheetRecipe,
    sheet: usize,
    name: &str,
) -> Result<&'a mut super::DrawingBaseViewDefinition, DrawingError> {
    target
        .views
        .iter_mut()
        .find(|view| view.name == name)
        .ok_or_else(|| DrawingError(format!("view {name:?}: expected a view of sheet {sheet}")))
}

#[cfg(test)]
#[path = "view_label_tests.rs"]
mod tests;
