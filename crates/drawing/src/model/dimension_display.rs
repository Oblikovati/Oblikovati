// SPDX-License-Identifier: GPL-2.0-only
//! What the sheet shows for a dimension: the value, the stacked tolerances, and the frame (#4434).

use super::{
    dimension::{DrawingDimensionDefinition, FormattedDrawingDimension},
    dimension_style::{DrawingDimensionStyle, DrawingLinearUnit},
    dimension_tolerance::plain_formatted,
};

/// The place of the measured value in the text of a dimension.
const VALUE_MARK: &str = "<<>>";

impl DrawingDimensionDefinition {
    /// The text of a dimension of the kind `type_str`, with the words before and after the value.
    pub(crate) fn display(
        &self,
        type_str: &str,
        style: &DrawingDimensionStyle,
    ) -> FormattedDrawingDimension {
        let shown = self.format_body(Some(type_str), style);
        let hides_value =
            !self.text_template.is_empty() && !self.text_template.contains(VALUE_MARK);
        if self.hide_dimension_value {
            return shown;
        }
        // An angle has no stacked values, and a text without the mark has no value at all.
        if type_str == "angular" || hides_value {
            let text = self.format_wire_text(type_str, style);
            return plain_formatted(text, shown.basic_frame, shown.inspection_shape);
        }
        let dual = self.dual_unit_text(type_str, style);
        self.with_words(shown, &dual)
    }

    /// Put the words of the user around the value. Stacked values stand between them.
    fn with_words(
        &self,
        mut shown: FormattedDrawingDimension,
        dual: &str,
    ) -> FormattedDrawingDimension {
        let words = self.text_template.split_once(VALUE_MARK);
        let (before, after) = words.unwrap_or_default();
        let after = format!("{dual}{after}{}", self.suffix);
        shown.primary_text = format!("{}{before}{}", self.prefix, shown.primary_text);
        if shown.stacked_upper.is_some() {
            shown.trailing_text = after;
        } else {
            shown.primary_text.push_str(&after);
        }
        shown
    }

    /// The value in the other system of units, in brackets.
    pub(super) fn dual_unit_text(&self, type_str: &str, style: &DrawingDimensionStyle) -> String {
        let is_shown = self.dual_unit || style.alternate_units_enabled;
        if !is_shown || type_str == "angular" {
            return String::new();
        }
        let (unit, places) = match style.linear_unit {
            DrawingLinearUnit::Inches => (DrawingLinearUnit::Millimeters, 2),
            _ => (DrawingLinearUnit::Inches, 3),
        };
        let value = style.number(unit.from_mm(self.model_value_mm), places);
        format!(" [{value} {}]", unit.suffix())
    }
}
