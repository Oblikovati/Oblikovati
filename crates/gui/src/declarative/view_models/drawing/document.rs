// SPDX-License-Identifier: GPL-2.0-only
//! Drawing document and sheet view-model snapshots (#4308).

use super::{
    GuiDrawingAnnotationDefinition, GuiDrawingBaseViewDefinition, GuiDrawingDimensionDefinition,
    GuiDrawingDimensionStyle, GuiDrawingGeneralTableDefinition, GuiDrawingLeaderTextDefinition,
    GuiDrawingOrdinateDimension, GuiDrawingOrdinateOrigin, GuiDrawingSheetSketch,
    GuiDrawingStandardPreset, GuiDrawingTextNoteDefinition,
};
use oblikovati_api::types::{
    ALPHABETICAL_BORDER_LABEL, BOTTOM_RIGHT_TITLE_BLOCK, BorderLabelMode, DIMENSION_INCH,
    DIMENSION_MILLIMETER, DRAFTING_ANSI, DRAFTING_ISO, DraftingStandard, SHEET_LANDSCAPE,
    SHEET_PORTRAIT, SHEET_SIZE_A0, SHEET_SIZE_A1, SHEET_SIZE_A2, SHEET_SIZE_A3, SHEET_SIZE_A4,
    SHEET_SIZE_ANSI_A, SHEET_SIZE_ANSI_B, SHEET_SIZE_ANSI_C, SHEET_SIZE_ANSI_D, SHEET_SIZE_ANSI_E,
    SHEET_SIZE_CUSTOM, SheetOrientation, SheetSize, TitleBlockLocation,
};

const GUI_STANDARD_PRESETS: [GuiDrawingStandardPreset; 2] = [
    GuiDrawingStandardPreset {
        standard: DRAFTING_ISO,
        wire_name: "iso",
        text_height_mm: 3.5,
        arrow_size_mm: 3.5,
        decimal_places: 2,
        dimension_unit: DIMENSION_MILLIMETER,
        dimension_line_mm: 0.25,
        visible_line_mm: 0.5,
    },
    GuiDrawingStandardPreset {
        standard: DRAFTING_ANSI,
        wire_name: "ansi",
        text_height_mm: 3.0,
        arrow_size_mm: 3.0,
        decimal_places: 3,
        dimension_unit: DIMENSION_INCH,
        dimension_line_mm: 0.3,
        visible_line_mm: 0.6,
    },
];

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
    pub sketches: Vec<GuiDrawingSheetSketch>,
}

impl GuiDrawingSheetRecipe {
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
            sketches: Vec::new(),
        }
    }

    pub fn display_size_label(&self) -> &str {
        const LABELS: [(SheetSize, &str); 10] = [
            (SHEET_SIZE_ANSI_A, "A"),
            (SHEET_SIZE_ANSI_B, "B"),
            (SHEET_SIZE_ANSI_C, "C"),
            (SHEET_SIZE_ANSI_D, "D"),
            (SHEET_SIZE_ANSI_E, "E"),
            (SHEET_SIZE_A4, "A4"),
            (SHEET_SIZE_A3, "A3"),
            (SHEET_SIZE_A2, "A2"),
            (SHEET_SIZE_A1, "A1"),
            (SHEET_SIZE_A0, "A0"),
        ];
        if let Some((_, lbl)) = LABELS.iter().find(|(s, _)| *s == self.size) {
            return lbl;
        }
        if self.size == SHEET_SIZE_CUSTOM && !self.size_preset.is_empty() {
            return &self.size_preset;
        }
        "Custom Size (mm)"
    }

    pub fn base_name(&self) -> &str {
        if let Some((prefix, suffix)) = self.name.rsplit_once(':')
            && !prefix.is_empty()
            && !suffix.is_empty()
            && suffix.chars().all(|c| c.is_ascii_digit())
        {
            return prefix;
        }
        &self.name
    }

    pub fn border_margins_mm(&self) -> Option<[f64; 4]> {
        self.border.then_some([20.0, 10.0, 10.0, 10.0])
    }

    pub fn dimensions_mm(&self) -> Result<[f64; 2], String> {
        if ![SHEET_PORTRAIT, SHEET_LANDSCAPE].contains(&self.orientation) {
            return Err(format!("sheet {:?}: invalid orientation", self.name));
        }
        if self.size == SHEET_SIZE_CUSTOM {
            if self.width_mm > 0.0 && self.height_mm > 0.0 {
                return Ok([self.width_mm, self.height_mm]);
            }
            return Err(format!("sheet {:?}: invalid custom dimensions", self.name));
        }
        let mut dims = STANDARD_SHEET_MM
            .iter()
            .find(|(s, _)| *s == self.size)
            .map(|(_, d)| *d)
            .ok_or_else(|| format!("sheet {:?}: unknown standard size", self.name))?;
        if self.orientation == SHEET_LANDSCAPE {
            dims.swap(0, 1);
        }
        Ok(dims)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingDocument {
    pub model_reference: String,
    pub standard: DraftingStandard,
    pub active_sheet: usize,
    pub sheets: Vec<GuiDrawingSheetRecipe>,
    pub dimension_styles: Vec<GuiDrawingDimensionStyle>,
}

impl Default for GuiDrawingDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiDrawingDocument {
    pub fn new() -> Self {
        Self {
            model_reference: String::new(),
            standard: DRAFTING_ISO,
            active_sheet: 0,
            sheets: vec![GuiDrawingSheetRecipe::a3_landscape("Sheet:1")],
            dimension_styles: Vec::new(),
        }
    }

    pub fn sheets(&self) -> &[GuiDrawingSheetRecipe] {
        &self.sheets
    }
    pub fn active_sheet(&self) -> usize {
        self.active_sheet
    }
    pub fn model_reference(&self) -> &str {
        &self.model_reference
    }
    pub fn set_model_reference(&mut self, name: &str) -> Result<(), String> {
        self.model_reference = name.into();
        Ok(())
    }
    pub fn add_sheet(&mut self, sheet: GuiDrawingSheetRecipe) -> Result<(), String> {
        self.sheets.push(sheet);
        self.active_sheet = self.sheets.len() - 1;
        Ok(())
    }
    pub fn add_base_view_definition(
        &mut self,
        sheet: usize,
        view: GuiDrawingBaseViewDefinition,
    ) -> Result<(), String> {
        let slot = self
            .sheets
            .get_mut(sheet)
            .ok_or_else(|| format!("sheet {sheet}: out of range"))?;
        slot.views.push(view);
        Ok(())
    }
    pub fn standard_style(&self) -> &'static GuiDrawingStandardPreset {
        &GUI_STANDARD_PRESETS[usize::from(self.standard == DRAFTING_ANSI)]
    }
    pub fn dimension_styles(&self) -> Vec<GuiDrawingDimensionStyle> {
        if self.dimension_styles.is_empty() {
            vec![GuiDrawingDimensionStyle::for_standard(self.standard)]
        } else {
            self.dimension_styles.clone()
        }
    }
    pub fn resolve_dimension_style(&self, style_name: Option<&str>) -> GuiDrawingDimensionStyle {
        let styles = self.dimension_styles();
        if let Some(name) = style_name
            && let Some(found) = styles.iter().find(|s| s.name == name)
        {
            return found.clone();
        }
        styles
            .into_iter()
            .next()
            .unwrap_or_else(|| GuiDrawingDimensionStyle::for_standard(self.standard))
    }
    pub fn dimensions_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingDimensionDefinition> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::Dimension(d) => Some(d.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn ordinate_origins_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingOrdinateOrigin> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::OrdinateOrigin(o) => Some(o.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn ordinate_dimensions_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingOrdinateDimension> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::OrdinateDimension(d) => Some(d.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn leader_texts_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingLeaderTextDefinition> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::LeaderText(l) => Some(l.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn text_notes_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingTextNoteDefinition> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::TextNote(n) => Some(n.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn general_tables_on_sheet(&self, sheet: usize) -> Vec<&GuiDrawingGeneralTableDefinition> {
        self.sheets
            .get(sheet)
            .into_iter()
            .flat_map(|s| &s.annotations)
            .filter_map(|a| match a {
                GuiDrawingAnnotationDefinition::GeneralTable(t) => Some(t.as_ref()),
                _ => None,
            })
            .collect()
    }
    pub fn general_table(
        &self,
        sheet: usize,
        name: &str,
    ) -> Option<&GuiDrawingGeneralTableDefinition> {
        self.general_tables_on_sheet(sheet)
            .into_iter()
            .find(|t| t.name == name)
    }
    pub fn next_dimension_name(&self, sheet: usize) -> String {
        self.next_ann_name(sheet, "Dim")
    }
    pub fn next_ordinate_origin_name(&self, sheet: usize) -> String {
        self.next_ann_name(sheet, "OrdOrigin")
    }
    pub fn next_ordinate_dimension_name(&self, sheet: usize) -> String {
        self.next_ann_name(sheet, "Ord")
    }
    pub fn next_leader_text_name(&self, sheet: usize) -> String {
        self.next_ann_name(sheet, "LeaderText")
    }
    pub fn next_text_note_name(&self, sheet: usize) -> String {
        self.next_ann_name(sheet, "Text")
    }
    pub fn next_ordinate_set_id(&self, sheet: usize) -> String {
        let used: Vec<&str> = self
            .ordinate_dimensions_on_sheet(sheet)
            .into_iter()
            .filter_map(|d| d.ordinate_set_id.as_deref())
            .collect();
        (1usize..)
            .map(|n| format!("OrdSet{n}"))
            .find(|c| !used.contains(&c.as_str()))
            .unwrap()
    }
    pub fn next_baseline_set_id(&self, sheet: usize) -> String {
        let used: Vec<&str> = self
            .dimensions_on_sheet(sheet)
            .into_iter()
            .filter_map(|d| d.baseline_set_id.as_deref())
            .collect();
        (1usize..)
            .map(|n| format!("Baseline{n}"))
            .find(|c| !used.contains(&c.as_str()))
            .unwrap()
    }
    fn next_ann_name(&self, sheet: usize, prefix: &str) -> String {
        let existing: Vec<&str> = self
            .sheets
            .get(sheet)
            .map(|s| {
                s.annotations
                    .iter()
                    .map(GuiDrawingAnnotationDefinition::name)
                    .collect()
            })
            .unwrap_or_default();
        (1usize..)
            .map(|n| format!("{prefix}{n}"))
            .find(|c| !existing.contains(&c.as_str()))
            .unwrap()
    }
    pub fn sheet_count_label(&self, index: usize) -> String {
        let total = self.sheets.iter().filter(|s| !s.exclude_from_count).count();
        match self.sheet_number(index) {
            Some(n) => format!("Sheet {n} of {total}"),
            None => format!("Sheet of {total}"),
        }
    }
    pub fn sheet_browser_label(&self, index: usize) -> String {
        let Some(sheet) = self.sheets.get(index) else {
            return String::new();
        };
        if sheet.exclude_from_count {
            return sheet.base_name().to_owned();
        }
        let has_suffix = sheet.name.rsplit_once(':').is_some_and(|(p, s)| {
            !p.is_empty() && !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
        });
        if has_suffix && let Some(n) = self.sheet_number(index) {
            return format!("{}:{n}", sheet.base_name());
        }
        sheet.name.clone()
    }
    fn sheet_number(&self, index: usize) -> Option<usize> {
        let sheet = self.sheets.get(index)?;
        if sheet.exclude_from_count {
            return None;
        }
        let before = self
            .sheets
            .iter()
            .take(index)
            .filter(|s| !s.exclude_from_count)
            .count();
        Some(before + 1)
    }
}
