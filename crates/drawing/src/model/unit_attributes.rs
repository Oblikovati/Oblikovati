// SPDX-License-Identifier: GPL-2.0-only
//! The units, the decimal marker, and the zeros of a value that a text of the sheet shows (#4434).

use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingError};
use oblikovati_foundation::{UnitError, format_fixed_decimal, format_with_unit};
use serde::{Deserialize, Serialize};

/// How the alternate value stands beside the primary value.
pub(crate) const DISPLAY_STYLES: &[&str] = &["Primary [Alternate]", "Primary / Alternate"];
/// The decimal marker that is not a period.
pub(crate) const COMMA: &str = "Comma";

/// How a note or a leader text shows the values of the model that the user puts into it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingLeaderUnitAttributes {
    #[serde(default = "default_true")]
    pub use_standards_notation: bool,
    #[serde(default = "default_mm")]
    pub primary_linear_units: String,
    #[serde(default = "default_period")]
    pub primary_decimal_marker: String,
    #[serde(default)]
    pub primary_unit_string: bool,
    #[serde(default = "default_true")]
    pub primary_leading_zeros: bool,
    #[serde(default)]
    pub primary_trailing_zeros: bool,
    #[serde(default)]
    pub alternate_units_enabled: bool,
    #[serde(default = "default_in")]
    pub alternate_linear_units: String,
    #[serde(default = "default_period")]
    pub alternate_decimal_marker: String,
    #[serde(default)]
    pub alternate_unit_string: bool,
    #[serde(default = "default_true")]
    pub alternate_leading_zeros: bool,
    #[serde(default)]
    pub alternate_trailing_zeros: bool,
    #[serde(default = "default_display_style")]
    pub alternate_display_style: String,
    #[serde(default = "default_precision")]
    pub alternate_precision: u8,
}

impl Default for DrawingLeaderUnitAttributes {
    fn default() -> Self {
        Self {
            use_standards_notation: true,
            primary_linear_units: default_mm(),
            primary_decimal_marker: default_period(),
            primary_unit_string: false,
            primary_leading_zeros: true,
            primary_trailing_zeros: false,
            alternate_units_enabled: false,
            alternate_linear_units: default_in(),
            alternate_decimal_marker: default_period(),
            alternate_unit_string: false,
            alternate_leading_zeros: true,
            alternate_trailing_zeros: false,
            alternate_display_style: default_display_style(),
            alternate_precision: default_precision(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_mm() -> String {
    "mm".into()
}
fn default_in() -> String {
    "in".into()
}
fn default_period() -> String {
    "Period".into()
}
fn default_display_style() -> String {
    DISPLAY_STYLES[0].into()
}
fn default_precision() -> u8 {
    2
}

impl DrawingLeaderUnitAttributes {
    /// The text of a length, or `None` when the text uses the notation of the standard. `in_unit`
    /// gives the length in the unit of a name, and `digits` are the decimal places.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// let notation = drawing.unit_attributes_of(0);
    /// let text = notation.map(|own| own.length_text(|_| Ok(25.4), 2));
    /// assert!(text.is_none(), "the sheet has no text");
    /// ```
    pub fn length_text(
        &self,
        in_unit: impl Fn(&str) -> Result<f64, UnitError>,
        digits: u8,
    ) -> Result<Option<String>, UnitError> {
        if self.use_standards_notation {
            return Ok(None);
        }
        let primary = self.primary();
        let text = primary.text(in_unit(primary.unit)?, digits)?;
        if !self.alternate_units_enabled {
            return Ok(Some(text));
        }
        let alternate = self.alternate();
        let other = alternate.text(in_unit(alternate.unit)?, self.alternate_precision)?;
        Ok(Some(match self.alternate_display_style.as_str() {
            style if style == DISPLAY_STYLES[1] => format!("{text} / {other}"),
            _ => format!("{text} [{other}]"),
        }))
    }

    fn primary(&self) -> Notation<'_> {
        Notation {
            unit: &self.primary_linear_units,
            has_comma: self.primary_decimal_marker == COMMA,
            shows_unit: self.primary_unit_string,
            zeros: [self.primary_leading_zeros, self.primary_trailing_zeros],
        }
    }

    fn alternate(&self) -> Notation<'_> {
        Notation {
            unit: &self.alternate_linear_units,
            has_comma: self.alternate_decimal_marker == COMMA,
            shows_unit: self.alternate_unit_string,
            zeros: [self.alternate_leading_zeros, self.alternate_trailing_zeros],
        }
    }
}

impl DrawingDocument {
    /// The notation of the values in one annotation of the active sheet; `None` when it is no text.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.unit_attributes_of(0).is_none(), "the sheet has no text");
    /// ```
    pub fn unit_attributes_of(&self, index: usize) -> Option<&DrawingLeaderUnitAttributes> {
        let sheet = self.sheets().get(self.active_sheet())?;
        match sheet.annotations.get(index)? {
            DrawingAnnotationDefinition::TextNote(note) => Some(&note.unit_attributes),
            DrawingAnnotationDefinition::LeaderText(leader) => Some(&leader.unit_attributes),
            _ => None,
        }
    }

    pub(crate) fn unit_attributes_mut(
        &mut self,
        index: usize,
    ) -> Result<&mut DrawingLeaderUnitAttributes, DrawingError> {
        let sheet = self.active_sheet();
        match self.sheet_mut(sheet)?.annotations.get_mut(index) {
            Some(DrawingAnnotationDefinition::TextNote(note)) => Ok(&mut note.unit_attributes),
            Some(DrawingAnnotationDefinition::LeaderText(leader)) => {
                Ok(&mut leader.unit_attributes)
            }
            _ => Err(DrawingError(format!(
                "unit attributes: expected a text of the sheet at position {index}"
            ))),
        }
    }
}

struct Notation<'a> {
    unit: &'a str,
    has_comma: bool,
    shows_unit: bool,
    /// The zero before the decimal marker, and the zeros at the end.
    zeros: [bool; 2],
}

impl Notation<'_> {
    fn text(&self, value: f64, digits: u8) -> Result<String, UnitError> {
        let mut text = format_fixed_decimal(value, i64::from(digits))?;
        let [has_leading, has_trailing] = self.zeros;
        if !has_trailing && text.contains('.') {
            text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
        }
        if !has_leading && text.contains("0.") {
            let (sign, size) = text.split_at(usize::from(text.starts_with('-')));
            text = format!("{sign}{}", size.strip_prefix('0').unwrap_or(size));
        }
        if self.has_comma {
            text = text.replace('.', ",");
        }
        Ok(format_with_unit(
            text,
            if self.shows_unit { self.unit } else { "" },
        ))
    }
}

#[cfg(test)]
#[path = "unit_attributes_tests.rs"]
mod tests;
