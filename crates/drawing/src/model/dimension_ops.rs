// SPDX-License-Identifier: GPL-2.0-only
//! DrawingDocument operations for general dimensions and local dimension styles.
use super::dimension::DrawingDimensionDefinition;
use super::dimension_style::{DrawingDimensionStyle, DrawingLinearUnit};
use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingError};

impl DrawingDocument {
    /// Return local dimension styles, seeding the drafting standard default when empty.
    pub fn dimension_styles(&self) -> Vec<DrawingDimensionStyle> {
        if self.recipe().dimension_styles.is_empty() {
            vec![self.default_dimension_style()]
        } else {
            self.recipe().dimension_styles.clone()
        }
    }

    /// Resolve a dimension's assigned style name (`None` = active standard style).
    pub fn resolve_dimension_style(&self, style_name: Option<&str>) -> DrawingDimensionStyle {
        let styles = self.dimension_styles();
        if let Some(name) = style_name
            && let Some(found) = styles.iter().find(|s| s.name == name)
        {
            return found.clone();
        }
        styles
            .iter()
            .find(|s| s.is_standard)
            .or_else(|| styles.first())
            .cloned()
            .unwrap_or_else(|| self.default_dimension_style())
    }

    /// The style of the drafting standard, in the length unit of the drawing.
    fn default_dimension_style(&self) -> DrawingDimensionStyle {
        let mut style = DrawingDimensionStyle::for_standard(self.recipe().standard);
        style.linear_unit = self.recipe().length_unit.unwrap_or(style.linear_unit);
        style
    }

    /// The symbol of the unit of the lengths that this drawing shows.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_drawing::DrawingDocument::new().length_unit(), "mm");
    /// ```
    pub fn length_unit(&self) -> &'static str {
        self.default_dimension_style().linear_unit.suffix()
    }

    /// Set the unit of the lengths that this drawing shows. A dimension style that the user saved
    /// keeps its own unit.
    ///
    /// # Example
    /// ```
    /// let mut drawing = oblikovati_drawing::DrawingDocument::new();
    /// drawing.set_length_unit("in").unwrap();
    /// assert_eq!(drawing.length_unit(), "in");
    /// assert!(drawing.set_length_unit("ft").is_err());
    /// ```
    pub fn set_length_unit(&mut self, symbol: &str) -> Result<(), DrawingError> {
        let known = DrawingLinearUnit::ALL;
        let unit = known.iter().find(|unit| unit.suffix() == symbol);
        let unit = unit.ok_or_else(|| {
            let expected = known.map(DrawingLinearUnit::suffix);
            DrawingError(format!(
                "drawing length unit {symbol:?}: expected one of {expected:?}"
            ))
        })?;
        self.recipe_mut().length_unit = Some(*unit);
        Ok(())
    }

    /// Return all general dimensions placed on a sheet.
    pub fn dimensions_on_sheet(&self, sheet_index: usize) -> Vec<&DrawingDimensionDefinition> {
        let Some(sheet) = self.sheets().get(sheet_index) else {
            return Vec::new();
        };
        sheet
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::Dimension(dim) => Some(dim.as_ref()),
                _ => None,
            })
            .collect()
    }

    /// Generate the next unique dimension annotation name on a sheet.
    pub fn next_dimension_name(&self, sheet_index: usize) -> String {
        let existing: Vec<&str> = self
            .sheets()
            .get(sheet_index)
            .map(|sheet| sheet.annotations.iter().map(|a| a.name()).collect())
            .unwrap_or_default();
        let mut n = 1usize;
        loop {
            let candidate = format!("Dim{n}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Append a new general dimension to a sheet.
    pub fn add_drawing_dimension(
        &mut self,
        sheet_index: usize,
        mut dimension: DrawingDimensionDefinition,
    ) -> Result<String, DrawingError> {
        if dimension.name.trim().is_empty() {
            dimension.name = self.next_dimension_name(sheet_index);
        }
        let name = dimension.name.clone();
        let ann = DrawingAnnotationDefinition::Dimension(Box::new(dimension));
        ann.validate()?;
        self.sheet_mut_checked(sheet_index)?.annotations.push(ann);
        Ok(name)
    }

    /// Replace an existing general dimension on a sheet by name.
    pub fn update_drawing_dimension(
        &mut self,
        sheet_index: usize,
        dimension: DrawingDimensionDefinition,
    ) -> Result<(), DrawingError> {
        let ann = DrawingAnnotationDefinition::Dimension(Box::new(dimension));
        ann.validate()?;
        let target_name = ann.name().to_owned();
        let sheet = self.sheet_mut_checked(sheet_index)?;
        let slot = find_annotation_slot(&mut sheet.annotations, &target_name)?;
        *slot = ann;
        Ok(())
    }

    fn sheet_mut_checked(
        &mut self,
        sheet_index: usize,
    ) -> Result<&mut super::DrawingSheetRecipe, DrawingError> {
        self.recipe_mut()
            .sheets
            .get_mut(sheet_index)
            .ok_or_else(|| {
                DrawingError(format!(
                    "sheet index {sheet_index}: expected an existing sheet"
                ))
            })
    }

    /// Generate the next unique baseline dimension set identifier on a sheet.
    pub fn next_baseline_set_id(&self, sheet_index: usize) -> String {
        let existing: Vec<&str> = self
            .dimensions_on_sheet(sheet_index)
            .into_iter()
            .filter_map(|d| d.baseline_set_id.as_deref())
            .collect();
        let mut n = 1usize;
        loop {
            let candidate = format!("BaselineSet{n}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Replace multiple existing general dimensions on a sheet atomically by name.
    pub fn update_drawing_dimensions(
        &mut self,
        sheet_index: usize,
        dimensions: Vec<DrawingDimensionDefinition>,
    ) -> Result<(), DrawingError> {
        for dim in dimensions {
            self.update_drawing_dimension(sheet_index, dim)?;
        }
        Ok(())
    }

    /// Delete a general dimension from a sheet by name.
    pub fn delete_drawing_dimension(
        &mut self,
        sheet_index: usize,
        name: &str,
    ) -> Result<bool, DrawingError> {
        let sheet = self
            .recipe_mut()
            .sheets
            .get_mut(sheet_index)
            .ok_or_else(|| {
                DrawingError(format!(
                    "sheet index {sheet_index}: expected an existing sheet"
                ))
            })?;
        let before = sheet.annotations.len();
        sheet.annotations.retain(|ann| ann.name() != name);
        Ok(sheet.annotations.len() < before)
    }

    /// Save changes to a local dimension style (creating the local style list if needed).
    pub fn save_dimension_style(
        &mut self,
        style: DrawingDimensionStyle,
    ) -> Result<(), DrawingError> {
        if style.name.trim().is_empty() {
            return Err(DrawingError(
                "dimension style name \"\": expected a non-empty name".into(),
            ));
        }
        let styles = self.ensure_local_styles();
        if let Some(existing) = styles.iter_mut().find(|s| s.name == style.name) {
            *existing = style;
        } else {
            styles.push(style);
        }
        Ok(())
    }

    /// Copy an existing local dimension style into a new independent local style.
    pub fn copy_dimension_style(
        &mut self,
        source_name: &str,
        new_name: &str,
        in_standard: bool,
    ) -> Result<DrawingDimensionStyle, DrawingError> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(DrawingError(
                "copied dimension style name \"\": expected a non-empty name".into(),
            ));
        }
        let styles = self.ensure_local_styles();
        let mut copy = find_style_to_copy(styles, source_name, trimmed)?;
        copy.name = trimmed.to_owned();
        copy.is_standard = false;
        copy.in_standard = in_standard;
        styles.push(copy.clone());
        Ok(copy)
    }

    fn ensure_local_styles(&mut self) -> &mut Vec<DrawingDimensionStyle> {
        let default_style = self.default_dimension_style();
        let styles = &mut self.recipe_mut().dimension_styles;
        if styles.is_empty() {
            styles.push(default_style);
        }
        styles
    }
}

fn find_annotation_slot<'a>(
    annotations: &'a mut [DrawingAnnotationDefinition],
    target_name: &str,
) -> Result<&'a mut DrawingAnnotationDefinition, DrawingError> {
    annotations
        .iter_mut()
        .find(|existing| existing.name() == target_name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing dimension {target_name:?}: expected an existing dimension on sheet"
            ))
        })
}

fn find_style_to_copy(
    styles: &[DrawingDimensionStyle],
    source_name: &str,
    new_name: &str,
) -> Result<DrawingDimensionStyle, DrawingError> {
    if styles.iter().any(|s| s.name == new_name) {
        return Err(DrawingError(format!(
            "dimension style {new_name:?}: already exists in this drawing"
        )));
    }
    styles
        .iter()
        .find(|s| s.name == source_name)
        .cloned()
        .ok_or_else(|| {
            DrawingError(format!(
                "dimension style {source_name:?}: expected an existing style to copy"
            ))
        })
}
