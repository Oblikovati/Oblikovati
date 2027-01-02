// SPDX-License-Identifier: GPL-2.0-only
//! What the Dimension Properties window shows, and the change that it asks for (#4430).

use oblikovati_api::types::{ModelValueType, Tolerance};
use oblikovati_api::wire::ParameterSettingsInfo;

/// The dimension of the open window. All sizes are in `unit`; the host converts them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiDimensionProperties {
    pub document: u64,
    pub parameter: u64,
    pub name: String,
    pub is_angle: bool,
    pub nominal: f64,
    pub unit: String,
    /// The length of one `unit`, because the fit tables are in millimeters.
    pub millimeters: f64,
    /// The decimals of this dimension; zero for the decimals of the document.
    pub precision: i64,
    pub tolerance: Tolerance,
    pub evaluated: ModelValueType,
    pub settings: ParameterSettingsInfo,
    /// The user reads and types a decimal comma.
    pub decimal_comma: bool,
    /// Why the document did not take the last change.
    pub refusal: Option<String>,
}

/// The new values of one dimension, with sizes in the unit of the window.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDimensionChange {
    pub name: String,
    pub precision: i64,
    pub tolerance: Tolerance,
    pub evaluated: ModelValueType,
}

/// Everything that one click on Apply or OK changes: it is one undo step.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDimensionPropertiesChange {
    pub document: u64,
    pub parameter: u64,
    pub settings: Option<ParameterSettingsInfo>,
    pub dimension: Option<GuiDimensionChange>,
    /// OK closes the window when the document takes the change.
    pub close: bool,
}

impl GuiDimensionProperties {
    pub(super) fn differs_in_refusal(&self, other: &Self) -> bool {
        let same = Self {
            refusal: other.refusal.clone(),
            ..self.clone()
        };
        same == *other
    }

    /// The decimals for `own`, the decimals of one dimension.
    pub(super) fn decimals(&self, own: i64) -> usize {
        let decimals = match (own > 0, self.is_angle) {
            (true, _) => own,
            (false, true) => self.settings.angular_dimension_precision,
            (false, false) => self.settings.linear_dimension_precision,
        };
        decimals.clamp(0, 8) as usize
    }

    pub(super) fn text(&self, value: f64, decimals: usize) -> String {
        let number = format!("{value:.decimals$}");
        let is_zero = number.chars().all(|c| matches!(c, '-' | '0' | '.'));
        let number = if is_zero {
            number.trim_start_matches('-')
        } else {
            &number
        };
        self.localized(format!("{number} {}", self.unit))
    }

    fn localized(&self, text: String) -> String {
        if self.decimal_comma {
            return crate::with_decimal_comma(&text);
        }
        text
    }

    /// A size that needs more decimals gets them, for example the middle of a tolerance zone.
    pub(super) fn full_text(&self, value: f64, decimals: usize) -> String {
        const MOST_DECIMALS: usize = 6;
        let short = format!("{value:.decimals$}");
        let long = format!("{value:.MOST_DECIMALS$}");
        let long = long.trim_end_matches('0').trim_end_matches('.');
        if self.is_angle || long.len() > short.len() {
            return self.localized(format!("{long} {}", self.unit));
        }
        self.text(value, decimals)
    }

    /// The number that the user typed. A different unit is not a number of this window.
    pub(super) fn number(&self, text: &str) -> Option<f64> {
        let mut words = text.split_whitespace();
        let number = words.next()?.replace(',', ".");
        let unit = words.next().unwrap_or(&self.unit);
        if unit != self.unit || words.next().is_some() {
            return None;
        }
        let number = number.parse::<f64>().ok()?;
        number.is_finite().then_some(number)
    }
}
