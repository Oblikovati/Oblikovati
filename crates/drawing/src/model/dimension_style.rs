// SPDX-License-Identifier: GPL-2.0-only
//! Local drawing dimension styles, units, and formatting defaults.
use super::dimension::{DrawingArrowheadStyle, DrawingToleranceMethod};
use oblikovati_api::types::{DRAFTING_ANSI, DraftingStandard};
use serde::{Deserialize, Serialize};

/// Linear display unit for a drawing dimension style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingLinearUnit {
    #[default]
    Millimeters,
    Inches,
    Centimeters,
    Meters,
}

impl DrawingLinearUnit {
    /// All selectable linear units in display order.
    pub const ALL: [Self; 4] = [
        Self::Millimeters,
        Self::Inches,
        Self::Centimeters,
        Self::Meters,
    ];

    /// Display label in the Style and Standard Editor.
    pub fn label(self) -> &'static str {
        match self {
            Self::Millimeters => "Millimeters",
            Self::Inches => "Inches",
            Self::Centimeters => "Centimeters",
            Self::Meters => "Meters",
        }
    }

    /// Short suffix appended when `unit_string` is enabled.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Millimeters => "mm",
            Self::Inches => "in",
            Self::Centimeters => "cm",
            Self::Meters => "m",
        }
    }

    /// Convert a model value in millimetres to this style unit.
    #[allow(clippy::wrong_self_convention)]
    pub fn from_mm(self, mm: f64) -> f64 {
        match self {
            Self::Millimeters => mm,
            Self::Inches => mm / 25.4,
            Self::Centimeters => mm / 10.0,
            Self::Meters => mm / 1000.0,
        }
    }
}

/// Authored local dimension style stored in a drawing document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingDimensionStyle {
    pub name: String,
    #[serde(default)]
    pub is_standard: bool,
    /// The active standard offers the style for new and for selected dimensions.
    #[serde(default = "default_true")]
    pub in_standard: bool,
    #[serde(default)]
    pub linear_unit: DrawingLinearUnit,
    #[serde(default = "default_decimal_marker")]
    pub decimal_marker: String,
    #[serde(default = "default_precision")]
    pub linear_precision: u8,
    #[serde(default = "default_precision")]
    pub angular_precision: u8,
    #[serde(default)]
    pub unit_string: bool,
    #[serde(default = "default_true")]
    pub leading_zeros: bool,
    #[serde(default = "default_true")]
    pub trailing_zeros: bool,
    #[serde(default)]
    pub alternate_units_enabled: bool,
    #[serde(default = "default_text_height")]
    pub text_height_mm: f64,
    #[serde(default = "default_arrow_size")]
    pub arrow_size_mm: f64,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(default)]
    pub tolerance_method: DrawingToleranceMethod,
    #[serde(default)]
    pub arrowhead_style: DrawingArrowheadStyle,
}

impl DrawingDimensionStyle {
    /// Build the default local dimension style for a drafting standard.
    /// Example: `DrawingDimensionStyle::for_standard(DRAFTING_ISO)`.
    pub fn for_standard(standard: DraftingStandard) -> Self {
        let ansi = standard == DRAFTING_ANSI;
        let (name, linear_unit, leading_zeros, size) = if ansi {
            ("Default (ANSI)", DrawingLinearUnit::Inches, false, 3.0)
        } else {
            ("Default (ISO)", DrawingLinearUnit::Millimeters, true, 3.5)
        };
        Self {
            name: name.into(),
            linear_unit,
            leading_zeros,
            text_height_mm: size,
            arrow_size_mm: size,
            ..Self::standard_base()
        }
    }

    fn standard_base() -> Self {
        Self {
            name: String::new(),
            is_standard: true,
            in_standard: true,
            linear_unit: DrawingLinearUnit::Millimeters,
            decimal_marker: ".".into(),
            linear_precision: 2,
            angular_precision: 2,
            unit_string: false,
            leading_zeros: true,
            trailing_zeros: true,
            alternate_units_enabled: false,
            text_height_mm: 3.5,
            arrow_size_mm: 3.5,
            prefix: String::new(),
            suffix: String::new(),
            tolerance_method: DrawingToleranceMethod::Default,
            arrowhead_style: DrawingArrowheadStyle::Filled,
        }
    }

    /// A number as the style writes it: its decimal marker, and with or without the zeros before
    /// and after it.
    pub(crate) fn number(&self, value: f64, places: usize) -> String {
        let shown = format!("{value:.places$}");
        let (sign, digits) = shown
            .strip_prefix('-')
            .map_or(("", shown.as_str()), |d| ("-", d));
        let Some((whole, fraction)) = digits.split_once('.') else {
            return shown;
        };
        let fraction = if self.trailing_zeros {
            fraction
        } else {
            fraction.trim_end_matches('0')
        };
        if fraction.is_empty() {
            return format!("{sign}{whole}");
        }
        let whole = if !self.leading_zeros && whole == "0" {
            ""
        } else {
            whole
        };
        format!("{sign}{whole}{}{fraction}", self.decimal_marker)
    }

    /// Unit text appended after a linear value: `" <unit>"` when `unit_string` is on, else
    /// empty. One rule for dimensions, ordinates, and the automation wire text.
    ///
    /// Example: with `unit_string = true` and millimetres, `style.unit_string_suffix()` is `" mm"`.
    pub fn unit_string_suffix(&self) -> String {
        if self.unit_string {
            format!(" {}", self.linear_unit.suffix())
        } else {
            String::new()
        }
    }
}

fn default_decimal_marker() -> String {
    ".".into()
}

fn default_precision() -> u8 {
    2
}

fn default_true() -> bool {
    true
}

fn default_text_height() -> f64 {
    3.5
}

fn default_arrow_size() -> f64 {
    3.5
}
