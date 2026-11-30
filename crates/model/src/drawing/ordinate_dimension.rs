// SPDX-License-Identifier: GPL-2.0-only
//! Drawing ordinate origin indicator and ordinate dimension definitions and document operations.
use super::dimension_style::DrawingDimensionStyle;
use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingError};
use serde::{Deserialize, Serialize};

/// Measurement axis of a drawing ordinate dimension relative to its origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingOrdinateAxis {
    #[default]
    Vertical,
    Horizontal,
}

/// Persisted origin indicator for drawing ordinate dimensions in a view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingOrdinateOrigin {
    pub name: String,
    pub view_name: String,
    pub origin_mm: [f64; 2],
    #[serde(default = "default_true")]
    pub indicator_visible: bool,
}

impl DrawingOrdinateOrigin {
    /// Create a visible ordinate origin indicator at a view point in sheet mm.
    /// Example: `DrawingOrdinateOrigin::new("OrdOrigin1", "VIEW1", [100.0, 120.0])`.
    pub fn new(name: impl Into<String>, view_name: impl Into<String>, origin_mm: [f64; 2]) -> Self {
        Self {
            name: name.into(),
            view_name: view_name.into(),
            origin_mm,
            indicator_visible: true,
        }
    }
}

/// Display and sign options shared by members of a drawing ordinate dimension set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingOrdinateSetOptions {
    #[serde(default = "default_true")]
    pub allow_broken_leaders: bool,
    #[serde(default = "default_true")]
    pub positive_both_directions: bool,
    #[serde(default)]
    pub reverse_direction: bool,
    #[serde(default)]
    pub continuous_running: bool,
    #[serde(default = "default_true")]
    pub align_members: bool,
    #[serde(default)]
    pub show_direction: bool,
    #[serde(default = "default_true")]
    pub use_origin_indicator: bool,
}

impl Default for DrawingOrdinateSetOptions {
    fn default() -> Self {
        Self {
            allow_broken_leaders: true,
            positive_both_directions: true,
            reverse_direction: false,
            continuous_running: false,
            align_members: true,
            show_direction: false,
            use_origin_indicator: true,
        }
    }
}

/// Persisted drawing ordinate dimension referencing a view origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingOrdinateDimension {
    pub name: String,
    pub view_name: String,
    pub origin_name: String,
    #[serde(default)]
    pub axis: DrawingOrdinateAxis,
    pub target_mm: [f64; 2],
    pub text_position_mm: [f64; 2],
    pub model_value_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
    #[serde(default = "default_text_template")]
    pub text_template: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordinate_set_id: Option<String>,
    #[serde(default, skip_serializing_if = "is_default_set_options")]
    pub set_options: DrawingOrdinateSetOptions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_delta_mm: Option<f64>,
}

impl DrawingOrdinateDimension {
    /// Create an ordinate dimension referencing `origin_name` with canonical defaults.
    /// Example: `DrawingOrdinateDimension::new("Ord1", "VIEW1", "OrdOrigin1", DrawingOrdinateAxis::Vertical, [120., 140.], [180., 140.], 20.)`.
    pub fn new(
        name: impl Into<String>,
        view_name: impl Into<String>,
        origin_name: impl Into<String>,
        axis: DrawingOrdinateAxis,
        target_mm: [f64; 2],
        text_position_mm: [f64; 2],
        model_value_mm: f64,
    ) -> Self {
        Self {
            name: name.into(),
            view_name: view_name.into(),
            origin_name: origin_name.into(),
            axis,
            target_mm,
            text_position_mm,
            model_value_mm,
            precision: None,
            style_name: None,
            text_template: default_text_template(),
            ordinate_set_id: None,
            set_options: DrawingOrdinateSetOptions::default(),
            signed_delta_mm: None,
        }
    }

    /// Resolve effective decimal precision (0..=8) from override or style.
    pub fn effective_precision(&self, style: &DrawingDimensionStyle) -> usize {
        self.precision.unwrap_or(style.linear_precision).min(8) as usize
    }

    /// Resolve the displayed signed millimeter value honoring `positive_both_directions` and `reverse_direction`.
    pub fn display_value_mm(&self) -> f64 {
        if self.model_value_mm.abs() < 1e-6 {
            return 0.0;
        }
        if self.set_options.positive_both_directions {
            return self.model_value_mm;
        }
        let raw = self.signed_delta_mm.unwrap_or(self.model_value_mm);
        let effective = if self.set_options.reverse_direction {
            -raw
        } else {
            raw
        };
        if effective < 0.0 {
            -self.model_value_mm
        } else {
            self.model_value_mm
        }
    }

    /// Format the ordinate coordinate label using the resolved dimension style.
    pub fn format(&self, style: &DrawingDimensionStyle) -> String {
        let prec = self.effective_precision(style);
        let value = style.linear_unit.from_mm(self.display_value_mm());
        let suffix = if style.unit_string {
            format!(" {}", style.linear_unit.suffix())
        } else {
            String::new()
        };
        let nominal = format!("{}{value:.prec$}{suffix}", style.prefix);
        if self.text_template != "<<>>" && !self.text_template.is_empty() {
            self.text_template.replace("<<>>", &nominal)
        } else {
            nominal
        }
    }
}

impl DrawingDocument {
    /// Return all ordinate origin indicators placed on a sheet.
    pub fn ordinate_origins_on_sheet(&self, sheet_index: usize) -> Vec<&DrawingOrdinateOrigin> {
        let Some(sheet) = self.sheets().get(sheet_index) else {
            return Vec::new();
        };
        sheet
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::OrdinateOrigin(origin) => Some(origin.as_ref()),
                _ => None,
            })
            .collect()
    }

    /// Return all ordinate dimensions placed on a sheet.
    pub fn ordinate_dimensions_on_sheet(
        &self,
        sheet_index: usize,
    ) -> Vec<&DrawingOrdinateDimension> {
        let Some(sheet) = self.sheets().get(sheet_index) else {
            return Vec::new();
        };
        sheet
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::OrdinateDimension(dim) => Some(dim.as_ref()),
                _ => None,
            })
            .collect()
    }

    /// Generate the next unique ordinate origin name on a sheet.
    pub fn next_ordinate_origin_name(&self, sheet_index: usize) -> String {
        next_unique_annotation_name(self, sheet_index, "OrdOrigin")
    }

    /// Generate the next unique ordinate dimension name on a sheet.
    pub fn next_ordinate_dimension_name(&self, sheet_index: usize) -> String {
        next_unique_annotation_name(self, sheet_index, "Ord")
    }

    /// Generate the next unique ordinate dimension set identifier on a sheet.
    pub fn next_ordinate_set_id(&self, sheet_index: usize) -> String {
        let existing: Vec<&str> = self
            .ordinate_dimensions_on_sheet(sheet_index)
            .into_iter()
            .filter_map(|d| d.ordinate_set_id.as_deref())
            .collect();
        let mut n = 1usize;
        loop {
            let candidate = format!("OrdSet{n}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Append a new ordinate origin indicator to a sheet.
    pub fn add_ordinate_origin(
        &mut self,
        sheet_index: usize,
        mut origin: DrawingOrdinateOrigin,
    ) -> Result<String, DrawingError> {
        if origin.name.trim().is_empty() {
            origin.name = self.next_ordinate_origin_name(sheet_index);
        }
        let name = origin.name.clone();
        let ann = DrawingAnnotationDefinition::OrdinateOrigin(Box::new(origin));
        ann.validate()?;
        let sheet = sheet_mut(self, sheet_index)?;
        sheet.annotations.push(ann);
        Ok(name)
    }

    /// Toggle whether an ordinate origin indicator symbol is visible on a sheet.
    pub fn set_ordinate_origin_visibility(
        &mut self,
        sheet_index: usize,
        origin_name: &str,
        visible: bool,
    ) -> Result<(), DrawingError> {
        let sheet = sheet_mut(self, sheet_index)?;
        let slot = sheet
            .annotations
            .iter_mut()
            .find_map(|ann| match ann {
                DrawingAnnotationDefinition::OrdinateOrigin(o) if o.name == origin_name => Some(o),
                _ => None,
            })
            .ok_or_else(|| {
                DrawingError(format!(
                    "ordinate origin {origin_name:?}: expected an existing origin on sheet"
                ))
            })?;
        slot.indicator_visible = visible;
        Ok(())
    }

    /// Append a new ordinate dimension to a sheet.
    pub fn add_ordinate_dimension(
        &mut self,
        sheet_index: usize,
        mut dimension: DrawingOrdinateDimension,
    ) -> Result<String, DrawingError> {
        if dimension.name.trim().is_empty() {
            dimension.name = self.next_ordinate_dimension_name(sheet_index);
        }
        let name = dimension.name.clone();
        let ann = DrawingAnnotationDefinition::OrdinateDimension(Box::new(dimension));
        ann.validate()?;
        let sheet = sheet_mut(self, sheet_index)?;
        sheet.annotations.push(ann);
        Ok(name)
    }

    /// Replace an existing ordinate dimension on a sheet by name.
    pub fn update_ordinate_dimension(
        &mut self,
        sheet_index: usize,
        dimension: DrawingOrdinateDimension,
    ) -> Result<(), DrawingError> {
        let ann = DrawingAnnotationDefinition::OrdinateDimension(Box::new(dimension));
        ann.validate()?;
        let target = ann.name().to_owned();
        let sheet = sheet_mut(self, sheet_index)?;
        let slot = sheet
            .annotations
            .iter_mut()
            .find(|existing| existing.name() == target)
            .ok_or_else(|| {
                DrawingError(format!(
                    "ordinate dimension {target:?}: expected an existing ordinate on sheet"
                ))
            })?;
        *slot = ann;
        Ok(())
    }

    /// Replace multiple existing ordinate dimensions on a sheet by name.
    pub fn update_ordinate_dimensions(
        &mut self,
        sheet_index: usize,
        dimensions: Vec<DrawingOrdinateDimension>,
    ) -> Result<(), DrawingError> {
        for dim in dimensions {
            self.update_ordinate_dimension(sheet_index, dim)?;
        }
        Ok(())
    }

    /// Delete an ordinate dimension from a sheet by name.
    pub fn delete_ordinate_dimension(
        &mut self,
        sheet_index: usize,
        name: &str,
    ) -> Result<bool, DrawingError> {
        let sheet = sheet_mut(self, sheet_index)?;
        let before = sheet.annotations.len();
        sheet.annotations.retain(|ann| ann.name() != name);
        Ok(sheet.annotations.len() < before)
    }
}

fn next_unique_annotation_name(doc: &DrawingDocument, sheet_index: usize, prefix: &str) -> String {
    let existing: Vec<&str> = doc
        .sheets()
        .get(sheet_index)
        .map(|sheet| sheet.annotations.iter().map(|a| a.name()).collect())
        .unwrap_or_default();
    let mut n = 1usize;
    loop {
        let candidate = format!("{prefix}{n}");
        if !existing.contains(&candidate.as_str()) {
            return candidate;
        }
        n += 1;
    }
}

fn sheet_mut(
    doc: &mut DrawingDocument,
    sheet_index: usize,
) -> Result<&mut super::DrawingSheetRecipe, DrawingError> {
    doc.recipe_mut().sheets.get_mut(sheet_index).ok_or_else(|| {
        DrawingError(format!(
            "sheet index {sheet_index}: expected an existing sheet"
        ))
    })
}

fn is_default_set_options(opts: &DrawingOrdinateSetOptions) -> bool {
    *opts == DrawingOrdinateSetOptions::default()
}

fn default_true() -> bool {
    true
}

fn default_text_template() -> String {
    "<<>>".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::DRAFTING_ISO;

    #[test]
    fn ordinate_origin_and_dimensions_crud_and_visibility() {
        let mut doc = DrawingDocument::new();
        let origin = DrawingOrdinateOrigin::new("", "VIEW1", [100.0, 120.0]);
        let origin_name = doc.add_ordinate_origin(0, origin).unwrap();
        assert_eq!(origin_name, "OrdOrigin1");
        assert!(doc.ordinate_origins_on_sheet(0)[0].indicator_visible);

        let dim = DrawingOrdinateDimension::new(
            "",
            "VIEW1",
            &origin_name,
            DrawingOrdinateAxis::Vertical,
            [130.0, 145.0],
            [180.0, 145.0],
            25.0,
        );
        let dim_name = doc.add_ordinate_dimension(0, dim).unwrap();
        assert_eq!(dim_name, "Ord1");
        let style = doc.resolve_dimension_style(None);
        assert_eq!(
            doc.ordinate_dimensions_on_sheet(0)[0].format(&style),
            "25.00"
        );

        doc.set_ordinate_origin_visibility(0, &origin_name, false)
            .unwrap();
        assert!(!doc.ordinate_origins_on_sheet(0)[0].indicator_visible);
        assert_eq!(doc.ordinate_dimensions_on_sheet(0).len(), 1);

        doc.set_ordinate_origin_visibility(0, &origin_name, true)
            .unwrap();
        assert!(doc.ordinate_origins_on_sheet(0)[0].indicator_visible);

        assert!(doc.delete_ordinate_dimension(0, &dim_name).unwrap());
        assert!(doc.ordinate_dimensions_on_sheet(0).is_empty());
    }

    #[test]
    fn ordinate_precision_and_template_formatting() {
        let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
        let mut dim = DrawingOrdinateDimension::new(
            "Ord1",
            "VIEW1",
            "OrdOrigin1",
            DrawingOrdinateAxis::Horizontal,
            [112.5, 120.0],
            [112.5, 170.0],
            12.5,
        );
        dim.precision = Some(3);
        dim.text_template = "<<>> TYP".into();
        assert_eq!(dim.format(&style), "12.500 TYP");
    }

    #[test]
    fn ordinate_set_signed_formatting_and_direction_reversal() {
        let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
        let mut neg_side = DrawingOrdinateDimension::new(
            "Ord1",
            "VIEW1",
            "OrdOrigin1",
            DrawingOrdinateAxis::Vertical,
            [100.0, 105.0],
            [180.0, 105.0],
            15.0,
        );
        neg_side.ordinate_set_id = Some("OrdSet1".into());
        neg_side.signed_delta_mm = Some(-15.0);

        let mut origin_zero = DrawingOrdinateDimension::new(
            "Ord2",
            "VIEW1",
            "OrdOrigin1",
            DrawingOrdinateAxis::Vertical,
            [100.0, 120.0],
            [180.0, 120.0],
            0.0,
        );
        origin_zero.ordinate_set_id = Some("OrdSet1".into());
        origin_zero.signed_delta_mm = Some(0.0);

        // Positive Both Directions enabled: nonzero stays positive even when reversed.
        neg_side.set_options.reverse_direction = true;
        assert_eq!(neg_side.format(&style), "15.00");
        assert_eq!(origin_zero.format(&style), "0.00");

        // Turning off Positive Both Directions shows opposite signs while keeping zero unsigned.
        neg_side.set_options.positive_both_directions = false;
        origin_zero.set_options.positive_both_directions = false;
        origin_zero.set_options.reverse_direction = true;
        assert_eq!(neg_side.format(&style), "15.00");
        assert_eq!(origin_zero.format(&style), "0.00");

        // Reversing direction again flips the sign of nonzero members without altering magnitude or zero.
        neg_side.set_options.reverse_direction = false;
        assert_eq!(neg_side.format(&style), "-15.00");
        assert_eq!(origin_zero.format(&style), "0.00");
    }
}
