// SPDX-License-Identifier: GPL-2.0-only
//! Drawing sheet editing, counting, copying, navigation, and format creation.
use super::{
    DrawingDocument, DrawingError, DrawingSheetFormat, DrawingSheetRecipe,
    validation::{require_label, validate_sheet},
};
use oblikovati_api::types::{SHEET_SIZE_CUSTOM, SheetOrientation, SheetSize, TitleBlockLocation};

/// Editable properties applied to an existing drawing sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingSheetEdit {
    pub name: String,
    pub size: SheetSize,
    pub size_preset: String,
    pub orientation: SheetOrientation,
    pub width_mm: f64,
    pub height_mm: f64,
    pub revision: String,
    pub title_block_at: TitleBlockLocation,
    pub exclude_from_count: bool,
    pub exclude_from_printing: bool,
}

impl DrawingDocument {
    /// Count sheets included in the drawing sheet count.
    pub fn counted_sheet_total(&self) -> usize {
        self.sheets()
            .iter()
            .filter(|sheet| !sheet.exclude_from_count)
            .count()
    }

    /// Return the 1-based counted sheet number, or `None` when excluded from count.
    pub fn sheet_number(&self, index: usize) -> Option<usize> {
        let sheet = self.sheets().get(index)?;
        if sheet.exclude_from_count {
            return None;
        }
        let before = self
            .sheets()
            .iter()
            .take(index)
            .filter(|candidate| !candidate.exclude_from_count)
            .count();
        Some(before + 1)
    }

    /// Format the title-block sheet count field (`Sheet 1 of 2` or `Sheet of 1`).
    pub fn sheet_count_label(&self, index: usize) -> String {
        let total = self.counted_sheet_total();
        match self.sheet_number(index) {
            Some(number) => format!("Sheet {number} of {total}"),
            None => format!("Sheet of {total}"),
        }
    }

    /// Format a sheet's display label in the drawing browser.
    pub fn sheet_browser_label(&self, index: usize) -> String {
        let Some(sheet) = self.sheets().get(index) else {
            return String::new();
        };
        if sheet.exclude_from_count {
            return sheet.base_name().to_owned();
        }
        if has_numeric_suffix(&sheet.name)
            && let Some(number) = self.sheet_number(index)
        {
            return format!("{}:{number}", sheet.base_name());
        }
        sheet.name.clone()
    }

    /// Return the next unused `Sheet:N` name.
    pub fn next_sheet_name(&self) -> String {
        let mut number = self.sheets().len() + 1;
        loop {
            let candidate = format!("Sheet:{number}");
            if !self.sheets().iter().any(|sheet| sheet.name == candidate) {
                return candidate;
            }
            number += 1;
        }
    }

    /// Append a new blank sheet matching the active sheet's format, border, and title block, and activate it.
    pub fn add_sheet_like_active(&mut self) -> Result<usize, DrawingError> {
        let template = self
            .sheets()
            .get(self.active_sheet())
            .cloned()
            .unwrap_or_else(|| DrawingSheetRecipe::a3_landscape("Sheet:1"));
        let mut sheet = DrawingSheetRecipe {
            name: self.next_sheet_name(),
            exclude_from_count: false,
            exclude_from_printing: false,
            revision: String::new(),
            views: Vec::new(),
            annotations: Vec::new(),
            sketches: Vec::new(),
            ..template
        };
        if sheet.title_block.is_empty() {
            sheet.title_block = "Default".into();
        }
        self.add_sheet(sheet)?;
        Ok(self.active_sheet())
    }

    /// Update an existing sheet's properties after validating the result.
    pub fn edit_sheet(&mut self, index: usize, edit: DrawingSheetEdit) -> Result<(), DrawingError> {
        if index >= self.sheets().len() {
            return Err(DrawingError(format!(
                "sheet index {index}: expected an index below {}",
                self.sheets().len()
            )));
        }
        let mut updated = self.sheets()[index].clone();
        let trimmed = edit.name.trim();
        require_label("sheet name", trimmed)?;
        if trimmed != updated.name
            && self
                .sheets()
                .iter()
                .enumerate()
                .any(|(idx, sheet)| idx != index && sheet.name == trimmed)
        {
            return Err(DrawingError(format!(
                "sheet {trimmed:?}: expected a unique sheet name"
            )));
        }
        updated.name = trimmed.to_owned();
        updated.size = edit.size;
        updated.size_preset = if edit.size == SHEET_SIZE_CUSTOM {
            edit.size_preset
        } else {
            String::new()
        };
        updated.orientation = edit.orientation;
        if edit.size == SHEET_SIZE_CUSTOM {
            updated.width_mm = edit.width_mm;
            updated.height_mm = edit.height_mm;
        } else {
            updated.width_mm = 0.0;
            updated.height_mm = 0.0;
        }
        updated.revision = edit.revision;
        updated.title_block_at = edit.title_block_at;
        updated.exclude_from_count = edit.exclude_from_count;
        updated.exclude_from_printing = edit.exclude_from_printing;
        validate_sheet(&updated)?;
        self.recipe_mut().sheets[index] = updated;
        Ok(())
    }

    /// Paste a sheet of a drawing. Its views keep their model, also in a drawing of a different
    /// model.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingDocument;
    /// let mut drawing = DrawingDocument::new();
    /// let copied = drawing.clone();
    /// let index = drawing.paste_sheet_from(&copied, 0).unwrap();
    /// assert_eq!(drawing.sheets()[index].name, "Copy of Sheet");
    /// ```
    pub fn paste_sheet_from(&mut self, from: &Self, index: usize) -> Result<usize, DrawingError> {
        let count = from.sheets().len();
        let missing = || {
            DrawingError(format!(
                "sheet index {index}: expected an index below {count}"
            ))
        };
        let source = from.sheets().get(index).ok_or_else(missing)?;
        let model = from.model_reference();
        if self.model_reference().is_empty() {
            self.set_model_reference(model)?;
        }
        if source.views.is_empty() || model == self.model_reference() {
            return self.paste_sheet_copy(source);
        }
        // The views keep the model that they show in the other drawing.
        let mut source = source.clone();
        let roots = source.views.iter_mut();
        for view in roots.filter(|view| view.parent_view.is_none()) {
            view.model_reference.get_or_insert_with(|| model.to_owned());
        }
        self.paste_sheet_copy(&source)
    }

    /// Paste a copy of `source` with its views and annotations, without changing the active sheet.
    /// Copied sheets are counted even when the source sheet was excluded from count.
    pub fn paste_sheet_copy(&mut self, source: &DrawingSheetRecipe) -> Result<usize, DrawingError> {
        let base = format!("Copy of {}", source.base_name());
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while self.sheets().iter().any(|sheet| sheet.name == candidate) {
            candidate = format!("{base} ({suffix})");
            suffix += 1;
        }
        let mut copy = source.clone();
        copy.name = candidate;
        copy.exclude_from_count = false;
        validate_sheet(&copy)?;
        self.recipe_mut().sheets.push(copy);
        Ok(self.sheets().len() - 1)
    }

    /// Activate the previous sheet when available; returns `true` when the active sheet changed.
    pub fn activate_previous_sheet(&mut self) -> bool {
        let current = self.active_sheet();
        if current == 0 {
            return false;
        }
        self.recipe_mut().active_sheet = current - 1;
        true
    }

    /// Activate the next sheet when available; returns `true` when the active sheet changed.
    pub fn activate_next_sheet(&mut self) -> bool {
        let current = self.active_sheet();
        if current + 1 >= self.sheets().len() {
            return false;
        }
        self.recipe_mut().active_sheet = current + 1;
        true
    }

    /// Create and register a named sheet format from an existing sheet's paper, border, and title block.
    pub fn create_sheet_format_from_sheet(
        &mut self,
        index: usize,
        name: &str,
    ) -> Result<(), DrawingError> {
        let trimmed = name.trim();
        require_label("sheet format name", trimmed)?;
        let Some(sheet) = self.sheets().get(index).cloned() else {
            return Err(DrawingError(format!(
                "sheet index {index}: expected an index below {}",
                self.sheets().len()
            )));
        };
        let mut prototype = DrawingSheetRecipe {
            name: trimmed.to_owned(),
            border: true,
            title_block: "Default".into(),
            revision: String::new(),
            exclude_from_count: false,
            exclude_from_printing: false,
            views: Vec::new(),
            annotations: Vec::new(),
            sketches: Vec::new(),
            ..sheet
        };
        let format = DrawingSheetFormat::from_blank_sheet(prototype.clone()).or_else(|_| {
            prototype.border_h_zones = 0;
            prototype.border_v_zones = 0;
            DrawingSheetFormat::from_blank_sheet(prototype)
        })?;
        self.define_sheet_format(format)
    }
}

fn has_numeric_suffix(name: &str) -> bool {
    name.rsplit_once(':').is_some_and(|(prefix, suffix)| {
        !prefix.is_empty() && !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit())
    })
}

#[cfg(test)]
#[path = "sheet_ops_tests.rs"]
mod tests;
