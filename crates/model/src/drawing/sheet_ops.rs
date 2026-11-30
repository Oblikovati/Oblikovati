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

    /// Paste a copy of `source` onto the drawing without changing the active sheet.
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
        copy.views.clear();
        copy.annotations.clear();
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
mod tests {
    use super::*;
    use oblikovati_api::types::{
        BOTTOM_RIGHT_TITLE_BLOCK, SHEET_LANDSCAPE, SHEET_PORTRAIT, SHEET_SIZE_A4,
        TOP_LEFT_TITLE_BLOCK,
    };

    #[test]
    fn exclude_from_count_updates_numbers_and_browser_labels() {
        let mut doc = DrawingDocument::new();
        doc.edit_sheet(
            0,
            DrawingSheetEdit {
                name: "Sheet:1".into(),
                size: SHEET_SIZE_A4,
                size_preset: String::new(),
                orientation: SHEET_PORTRAIT,
                width_mm: 0.0,
                height_mm: 0.0,
                revision: String::new(),
                title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
                exclude_from_count: false,
                exclude_from_printing: false,
            },
        )
        .unwrap();
        let second = doc.add_sheet_like_active().unwrap();
        assert_eq!(second, 1);
        assert_eq!(doc.sheet_count_label(1), "Sheet 2 of 2");
        doc.set_active_sheet(0).unwrap();
        assert_eq!(doc.sheet_count_label(0), "Sheet 1 of 2");

        doc.edit_sheet(
            0,
            DrawingSheetEdit {
                name: "Sheet:1".into(),
                size: SHEET_SIZE_A4,
                size_preset: String::new(),
                orientation: SHEET_PORTRAIT,
                width_mm: 0.0,
                height_mm: 0.0,
                revision: String::new(),
                title_block_at: TOP_LEFT_TITLE_BLOCK,
                exclude_from_count: true,
                exclude_from_printing: false,
            },
        )
        .unwrap();
        assert_eq!(doc.counted_sheet_total(), 1);
        assert_eq!(doc.sheet_number(0), None);
        assert_eq!(doc.sheet_count_label(0), "Sheet of 1");
        assert_eq!(doc.sheet_browser_label(0), "Sheet");
        assert_eq!(doc.sheet_number(1), Some(1));
        assert_eq!(doc.sheet_count_label(1), "Sheet 1 of 1");
    }

    #[test]
    fn paste_sheet_copy_preserves_active_sheet_and_counts_copy() {
        let mut doc = DrawingDocument::new();
        doc.edit_sheet(
            0,
            DrawingSheetEdit {
                name: "Sheet:1".into(),
                size: SHEET_SIZE_CUSTOM,
                size_preset: "Custom Size (mm)".into(),
                orientation: SHEET_PORTRAIT,
                width_mm: 210.0,
                height_mm: 297.0,
                revision: String::new(),
                title_block_at: TOP_LEFT_TITLE_BLOCK,
                exclude_from_count: true,
                exclude_from_printing: false,
            },
        )
        .unwrap();
        doc.add_sheet_like_active().unwrap();
        assert_eq!(doc.active_sheet(), 1);
        let source = doc.sheets()[0].clone();
        let copied_idx = doc.paste_sheet_copy(&source).unwrap();
        assert_eq!(copied_idx, 2);
        assert_eq!(doc.active_sheet(), 1);
        assert_eq!(doc.sheets()[copied_idx].name, "Copy of Sheet");
        assert!(!doc.sheets()[copied_idx].exclude_from_count);
        assert_eq!(doc.sheets()[copied_idx].orientation, SHEET_PORTRAIT);
        assert_eq!(
            doc.sheets()[copied_idx].title_block_at,
            TOP_LEFT_TITLE_BLOCK
        );
        assert_eq!(doc.sheet_count_label(copied_idx), "Sheet 2 of 2");

        assert!(doc.activate_previous_sheet());
        assert_eq!(doc.active_sheet(), 0);
        assert!(!doc.activate_previous_sheet());
        assert!(doc.activate_next_sheet());
        assert_eq!(doc.active_sheet(), 1);
        assert_eq!(doc.sheets()[0].display_size_label(), "Custom Size (mm)");
        assert_eq!(doc.sheets()[0].orientation, SHEET_PORTRAIT);
        assert_ne!(doc.sheets()[0].orientation, SHEET_LANDSCAPE);
    }
}
