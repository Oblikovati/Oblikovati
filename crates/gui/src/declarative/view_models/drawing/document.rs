// SPDX-License-Identifier: GPL-2.0-only
//! Minimal drawing document and sheet view-model snapshots (#4308).

use super::{GuiDrawingAnnotationDefinition, GuiDrawingBaseViewDefinition};
use oblikovati_api::types::{
    ALPHABETICAL_BORDER_LABEL, BOTTOM_RIGHT_TITLE_BLOCK, BorderLabelMode, SHEET_LANDSCAPE,
    SHEET_PORTRAIT, SHEET_SIZE_A0, SHEET_SIZE_A1, SHEET_SIZE_A2, SHEET_SIZE_A3, SHEET_SIZE_A4,
    SHEET_SIZE_ANSI_A, SHEET_SIZE_ANSI_B, SHEET_SIZE_ANSI_C, SHEET_SIZE_ANSI_D, SHEET_SIZE_ANSI_E,
    SHEET_SIZE_CUSTOM, SheetOrientation, SheetSize, TitleBlockLocation,
};

const STANDARD_SHEET_MM: &[(SheetSize, [f64; 2])] = &[
    (SHEET_SIZE_A0, [841.0, 1189.0]),
    (SHEET_SIZE_A1, [594.0, 841.0]),
    (SHEET_SIZE_A2, [420.0, 594.0]),
    (SHEET_SIZE_A3, [297.0, 420.0]),
    (SHEET_SIZE_A4, [210.0, 297.0]),
    (SHEET_SIZE_ANSI_A, [215.9, 279.4]),
    (SHEET_SIZE_ANSI_B, [279.4, 431.8]),
    (SHEET_SIZE_ANSI_C, [431.8, 558.8]),
    (SHEET_SIZE_ANSI_D, [558.8, 863.6]),
    (SHEET_SIZE_ANSI_E, [863.6, 1117.6]),
];

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSheetRecipe {
    pub name: String,
    pub size: SheetSize,
    pub orientation: SheetOrientation,
    pub width_mm: f64,
    pub height_mm: f64,
    pub border: bool,
    pub border_h_zones: i64,
    pub border_v_zones: i64,
    pub border_h_label: BorderLabelMode,
    pub border_v_label: BorderLabelMode,
    pub title_block: String,
    pub title_block_at: TitleBlockLocation,
    pub revision: String,
    pub size_preset: String,
    pub exclude_from_count: bool,
    pub exclude_from_printing: bool,
    pub views: Vec<GuiDrawingBaseViewDefinition>,
    pub annotations: Vec<GuiDrawingAnnotationDefinition>,
}

impl GuiDrawingSheetRecipe {
    /// Creates a default A3 landscape drawing sheet recipe with the given sheet name.
    pub fn a3_landscape(name: &str) -> Self {
        Self {
            name: name.into(),
            size: SHEET_SIZE_A3,
            orientation: SHEET_LANDSCAPE,
            border: true,
            border_h_label: ALPHABETICAL_BORDER_LABEL,
            border_v_label: ALPHABETICAL_BORDER_LABEL,
            title_block: "Default".into(),
            title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
            width_mm: 0.0,
            height_mm: 0.0,
            border_h_zones: 0,
            border_v_zones: 0,
            revision: String::new(),
            size_preset: String::new(),
            exclude_from_count: false,
            exclude_from_printing: false,
            views: Vec::new(),
            annotations: Vec::new(),
        }
    }

    /// Computes the sheet width and height in millimeters, validating custom dimensions.
    pub fn dimensions_mm(&self) -> Result<[f64; 2], String> {
        if self.size == SHEET_SIZE_CUSTOM {
            if self.width_mm > 0.0 && self.height_mm > 0.0 {
                return Ok([self.width_mm, self.height_mm]);
            }
            return Err("custom sheet requires positive dimensions".into());
        }
        let [short, long] = STANDARD_SHEET_MM
            .iter()
            .find(|(size, _)| *size == self.size)
            .map(|(_, dims)| *dims)
            .ok_or_else(|| format!("unsupported sheet size {:?}", self.size))?;
        Ok(if self.orientation == SHEET_PORTRAIT {
            [short, long]
        } else {
            [long, short]
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingDocument {
    pub sheets: Vec<GuiDrawingSheetRecipe>,
    pub active_sheet: usize,
    pub model_reference: String,
    /// The names of the sheet formats, in the order of the drawing.
    pub sheet_formats: Vec<String>,
}

impl Default for GuiDrawingDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiDrawingDocument {
    /// Creates a new drawing document initialized with a single A3 landscape sheet.
    pub fn new() -> Self {
        Self {
            sheets: vec![GuiDrawingSheetRecipe::a3_landscape("Sheet:1")],
            active_sheet: 0,
            model_reference: String::new(),
            sheet_formats: Vec::new(),
        }
    }

    /// Returns all sheet recipes in this drawing document.
    pub fn sheets(&self) -> &[GuiDrawingSheetRecipe] {
        &self.sheets
    }

    /// Returns the zero-based index of the active sheet.
    pub fn active_sheet(&self) -> usize {
        self.active_sheet
    }

    /// Returns the model reference path or identifier associated with this drawing.
    pub fn model_reference(&self) -> &str {
        &self.model_reference
    }

    /// Sets the model reference path or identifier for this drawing document.
    pub fn set_model_reference(&mut self, reference: &str) -> Result<(), String> {
        self.model_reference = reference.into();
        Ok(())
    }

    /// Appends a new sheet recipe to the drawing document.
    pub fn add_sheet(&mut self, sheet: GuiDrawingSheetRecipe) -> Result<(), String> {
        self.sheets.push(sheet);
        Ok(())
    }

    /// Appends a base view definition to the sheet at `sheet_index` if it exists.
    pub fn add_base_view_definition(
        &mut self,
        sheet_index: usize,
        view: GuiDrawingBaseViewDefinition,
    ) -> Result<(), String> {
        if let Some(sheet) = self.sheets.get_mut(sheet_index) {
            sheet.views.push(view);
        }
        Ok(())
    }

    /// Formats the browser display label for the sheet at `index`.
    pub fn sheet_browser_label(&self, index: usize) -> String {
        let Some(sheet) = self.sheets.get(index) else {
            return String::new();
        };
        let mut label = sheet.name.clone();
        if !sheet.size_preset.is_empty() {
            label.push_str(&format!(" ({})", sheet.size_preset));
        }
        if sheet.exclude_from_count {
            label.push_str(" (Excluded)");
        }
        label
    }
}
