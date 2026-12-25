// SPDX-License-Identifier: GPL-2.0-only
//! What the sheet shows for a dimension: the value, the stacked tolerances, and the frame (#4434).

use super::{
    dimension::{DrawingDimensionDefinition, FormattedDrawingDimension},
    dimension_style::DrawingDimensionStyle,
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
        let mut shown = self.format_body(Some(type_str), style);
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
        let (before, after) = self
            .text_template
            .split_once(VALUE_MARK)
            .unwrap_or_default();
        let after = format!("{}{after}{}", self.dual_unit_text(type_str), self.suffix);
        shown.primary_text = format!("{}{before}{}", self.prefix, shown.primary_text);
        if shown.stacked_upper.is_some() {
            shown.trailing_text = after;
        } else {
            shown.primary_text.push_str(&after);
        }
        shown
    }

    pub(super) fn dual_unit_text(&self, type_str: &str) -> String {
        if !self.dual_unit || type_str == "angular" {
            return String::new();
        }
        format!(" [{:.3} in]", self.model_value_mm / 25.4)
    }
}
