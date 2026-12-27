// SPDX-License-Identifier: GPL-2.0-only
use super::spelling::{sheet_orientation, sheet_size, title_block_location};
use super::{DrawingError, DrawingSheetRecipe};
use oblikovati_api::types::*;
const STANDARD_MM: &[(SheetSize, [f64; 2])] = &[
    (SHEET_SIZE_A0, [841., 1189.]),
    (SHEET_SIZE_A1, [594., 841.]),
    (SHEET_SIZE_A2, [420., 594.]),
    (SHEET_SIZE_A3, [297., 420.]),
    (SHEET_SIZE_A4, [210., 297.]),
    (SHEET_SIZE_ANSI_A, [215.9, 279.4]),
    (SHEET_SIZE_ANSI_B, [279.4, 431.8]),
    (SHEET_SIZE_ANSI_C, [431.8, 558.8]),
    (SHEET_SIZE_ANSI_D, [558.8, 863.6]),
    (SHEET_SIZE_ANSI_E, [863.6, 1117.6]),
];
impl DrawingSheetRecipe {
    pub(super) fn set_title_block(&mut self, location: &str) -> Result<(), DrawingError> {
        let corner = title_block_location::parse(location).ok_or_else(|| {
            DrawingError(format!(
                "title block location {location:?}: expected a sheet corner"
            ))
        })?;
        if self.title_block.is_empty() {
            self.title_block = "Default".into();
        }
        self.title_block_at = corner;
        Ok(())
    }

    /// The Go model/drawing/content.go default: one bordered A3 landscape sheet.
    /// Example: `DrawingSheetRecipe::a3_landscape("Sheet:1")`.
    pub fn a3_landscape(name: &str) -> Self {
        Self {
            name: name.into(),
            size: SHEET_SIZE_A3,
            orientation: SHEET_LANDSCAPE,
            width_mm: 0.,
            height_mm: 0.,
            border: true,
            border_h_zones: 0,
            border_v_zones: 0,
            border_h_label: ALPHABETICAL_BORDER_LABEL,
            border_v_label: ALPHABETICAL_BORDER_LABEL,
            title_block: "Default".into(),
            title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
            revision: String::new(),
            size_preset: String::new(),
            exclude_from_count: false,
            exclude_from_printing: false,
            views: Vec::new(),
            annotations: Vec::new(),
            sketches: Vec::new(),
        }
    }
    /// Return the human-readable sheet size label shown in Edit Sheet and the title block.
    pub fn display_size_label(&self) -> &str {
        match self.size {
            SHEET_SIZE_ANSI_A => "A",
            SHEET_SIZE_ANSI_B => "B",
            SHEET_SIZE_ANSI_C => "C",
            SHEET_SIZE_ANSI_D => "D",
            SHEET_SIZE_ANSI_E => "E",
            SHEET_SIZE_A4 => "A4",
            SHEET_SIZE_A3 => "A3",
            SHEET_SIZE_A2 => "A2",
            SHEET_SIZE_A1 => "A1",
            SHEET_SIZE_A0 => "A0",
            SHEET_SIZE_CUSTOM if !self.size_preset.is_empty() => &self.size_preset,
            _ => "Custom Size (mm)",
        }
    }
    /// Return the base sheet name with any trailing `:N` sheet number suffix removed.
    pub fn base_name(&self) -> &str {
        if let Some((prefix, suffix)) = self.name.rsplit_once(':')
            && !prefix.is_empty()
            && !suffix.is_empty()
            && suffix.chars().all(|ch| ch.is_ascii_digit())
        {
            return prefix;
        }
        &self.name
    }
    /// Prepare a bordered paper format from canonical names.
    /// Example: `DrawingSheetRecipe::with_paper("Sheet:2", "a4", "portrait", [0.; 2])?`.
    pub fn with_paper(
        name: &str,
        size: &str,
        orientation: &str,
        dimensions: [f64; 2],
    ) -> Result<Self, DrawingError> {
        let mut sheet = Self::a3_landscape(name);
        sheet.size = parse_sheet_size(size)?;
        sheet.orientation = parse_sheet_orientation(orientation)?;
        if sheet.size == SHEET_SIZE_CUSTOM {
            [sheet.width_mm, sheet.height_mm] = dimensions;
        }
        sheet.dimensions_mm()?;
        Ok(sheet)
    }
    /// The corner of the title block from its API name, for example `topLeft`.
    pub(crate) fn title_corner(name: &str) -> Option<TitleBlockLocation> {
        title_block_location::parse(name)
    }
    /// Report authored format names, with an empty corner for a sheet without a title block.
    /// Example: `DrawingSheetRecipe::a3_landscape("Sheet:1").paper_spelling()?`.
    pub fn paper_spelling(&self) -> Result<[&'static str; 3], DrawingError> {
        let values = [
            sheet_size::name(&self.size),
            sheet_orientation::name(&self.orientation),
            if self.title_block.is_empty() {
                Some("")
            } else {
                title_block_location::name(&self.title_block_at)
            },
        ];
        match values {
            [Some(size), Some(orientation), Some(corner)] => Ok([size, orientation, corner]),
            _ => Err(DrawingError(format!(
                "sheet {:?} format {:?}/{:?}/{:?}: expected canonical paper format names",
                self.name, self.size, self.orientation, self.title_block_at
            ))),
        }
    }
    /// The corner of each general table on the sheet, in millimeters.
    ///
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.recipe().sheets.iter().all(|sheet| sheet.general_table_origins().next().is_none()));
    /// ```
    pub fn general_table_origins(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        let annotations = self.annotations.iter();
        annotations.filter_map(|annotation| match annotation {
            super::DrawingAnnotationDefinition::GeneralTable(table) => Some(table.origin_mm),
            _ => None,
        })
    }

    /// Return laid-out millimeter dimensions; custom dimensions are already orientation-applied.
    /// Example: `sheet.dimensions_mm()? == [420.,297.]` for A3 landscape.
    pub fn dimensions_mm(&self) -> Result<[f64; 2], DrawingError> {
        self.require_sheet_values()?;
        if self.size == SHEET_SIZE_CUSTOM {
            return self.custom_dimensions();
        }
        let mut size = self.standard_dimensions()?;
        if self.orientation == SHEET_LANDSCAPE {
            size.swap(0, 1);
        }
        Ok(size)
    }
    fn require_sheet_values(&self) -> Result<(), DrawingError> {
        if ![SHEET_PORTRAIT, SHEET_LANDSCAPE].contains(&self.orientation) {
            return Err(DrawingError(format!(
                "sheet {:?} orientation {:?}: expected portrait or landscape",
                self.name, self.orientation
            )));
        }
        let dimensions = [self.width_mm, self.height_mm];
        if dimensions
            .iter()
            .any(|side| !side.is_finite() || *side < 0.)
        {
            return Err(DrawingError(format!(
                "sheet {:?} stored dimensions {dimensions:?}: expected nonnegative finite millimeters",
                self.name
            )));
        }
        Ok(())
    }
    fn standard_dimensions(&self) -> Result<[f64; 2], DrawingError> {
        let size = STANDARD_MM
            .iter()
            .find(|(kind, _)| *kind == self.size)
            .map(|(_, size)| *size)
            .ok_or_else(|| {
                DrawingError(format!(
                    "sheet {:?} size {:?}: expected a canonical standard or custom sheet",
                    self.name, self.size
                ))
            })?;
        Ok(size)
    }
    fn custom_dimensions(&self) -> Result<[f64; 2], DrawingError> {
        let dimensions = [self.width_mm, self.height_mm];
        if dimensions
            .iter()
            .any(|side| !side.is_finite() || *side <= 0.)
        {
            return Err(DrawingError(format!(
                "sheet {:?} custom dimensions {dimensions:?}: expected positive finite millimeters",
                self.name
            )));
        }
        Ok(dimensions)
    }
}

fn parse_sheet_size(size: &str) -> Result<SheetSize, DrawingError> {
    let token = if size.is_empty() { "custom" } else { size };
    sheet_size::parse(token).ok_or_else(|| {
        DrawingError(format!(
            "sheet size {size:?}: expected a standard size or custom"
        ))
    })
}

fn parse_sheet_orientation(orientation: &str) -> Result<SheetOrientation, DrawingError> {
    let token = if orientation.is_empty() {
        "portrait"
    } else {
        orientation
    };
    sheet_orientation::parse(token).ok_or_else(|| {
        DrawingError(format!(
            "sheet orientation {orientation:?}: expected portrait or landscape"
        ))
    })
}
