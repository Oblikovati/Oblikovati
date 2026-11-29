// SPDX-License-Identifier: GPL-2.0-only
//! Drawing general dimension definitions, tolerance formatting, and ISO 286 fit deviations.
use super::dimension_style::DrawingDimensionStyle;
use serde::{Deserialize, Serialize};

/// Geometric kind of a drawing general dimension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingDimensionKind {
    #[default]
    LinearHorizontal,
    LinearVertical,
    LinearAligned,
    LinearRotated,
    Radius,
}

/// Horizontal text alignment inside the Edit Dimension Text tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingTextAlignment {
    Left,
    #[default]
    Center,
    Right,
}

/// Tolerance presentation method on Precision and Tolerance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingToleranceMethod {
    #[default]
    Default,
    Basic,
    Reference,
    Symmetric,
    Deviation,
    LimitsStacked,
    LimitsLinear,
    Max,
    Min,
    LimitsFitsStacked,
    LimitsFitsLinear,
    LimitsFitsShowSize,
    LimitsFitsShowTolerance,
}

impl DrawingToleranceMethod {
    /// All tolerance methods in UI display order.
    pub const ALL: [Self; 13] = [
        Self::Default,
        Self::Basic,
        Self::Reference,
        Self::Symmetric,
        Self::Deviation,
        Self::LimitsStacked,
        Self::LimitsLinear,
        Self::Max,
        Self::Min,
        Self::LimitsFitsStacked,
        Self::LimitsFitsLinear,
        Self::LimitsFitsShowSize,
        Self::LimitsFitsShowTolerance,
    ];

    /// Display label in the Edit Dimension tolerance method list.
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Basic => "Basic",
            Self::Reference => "Reference",
            Self::Symmetric => "Symmetric",
            Self::Deviation => "Deviation",
            Self::LimitsStacked => "Limits - Stacked",
            Self::LimitsLinear => "Limits - Linear",
            Self::Max => "MAX",
            Self::Min => "MIN",
            Self::LimitsFitsStacked => "Limits/Fits - Stacked",
            Self::LimitsFitsLinear => "Limits/Fits - Linear",
            Self::LimitsFitsShowSize => "Limits/Fits - Show size limits",
            Self::LimitsFitsShowTolerance => "Limits/Fits - Show tolerance",
        }
    }
}

/// Inspection frame outline shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingInspectionShape {
    #[default]
    None,
    Rounded,
    Angular,
}

/// Individual terminator style for a dimension arrowhead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingArrowheadStyle {
    #[default]
    ByStyle,
    Open,
    Blank,
    Closed,
    Filled,
    Circle,
    None,
    SmallDot,
    LargeDot,
    Oblique,
    Origin,
    ThickLine,
}

impl DrawingArrowheadStyle {
    /// All terminator styles in Change Arrowhead palette order.
    pub const ALL: [Self; 12] = [
        Self::ByStyle,
        Self::Open,
        Self::Blank,
        Self::Closed,
        Self::Filled,
        Self::Circle,
        Self::None,
        Self::SmallDot,
        Self::LargeDot,
        Self::Oblique,
        Self::Origin,
        Self::ThickLine,
    ];

    /// Display label in the Change Arrowhead palette.
    pub fn label(self) -> &'static str {
        match self {
            Self::ByStyle => "By Style",
            Self::Open => "Open",
            Self::Blank => "Blank",
            Self::Closed => "Closed",
            Self::Filled => "Filled",
            Self::Circle => "Circle",
            Self::None => "None",
            Self::SmallDot => "Small Dot",
            Self::LargeDot => "Large Dot",
            Self::Oblique => "Oblique",
            Self::Origin => "Origin",
            Self::ThickLine => "Thick Line",
        }
    }
}

/// Persisted drawing general dimension annotation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingDimensionDefinition {
    pub name: String,
    pub view_name: String,
    #[serde(default)]
    pub kind: DrawingDimensionKind,
    pub anchor_start_mm: [f64; 2],
    pub anchor_end_mm: [f64; 2],
    pub text_position_mm: [f64; 2],
    pub model_value_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    #[serde(default)]
    pub override_displayed_value: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub displayed_value_override: String,
    #[serde(default)]
    pub hide_dimension_value: bool,
    #[serde(default = "default_text_template")]
    pub text_template: String,
    #[serde(default)]
    pub text_alignment: DrawingTextAlignment,
    #[serde(default)]
    pub tolerance_method: DrawingToleranceMethod,
    #[serde(default)]
    pub upper_tolerance: f64,
    #[serde(default)]
    pub lower_tolerance: f64,
    #[serde(default = "default_tol_precision")]
    pub tolerance_precision: u8,
    #[serde(default = "default_hole_fit")]
    pub hole_fit: String,
    #[serde(default = "default_shaft_fit")]
    pub shaft_fit: String,
    #[serde(default)]
    pub inspection_enabled: bool,
    #[serde(default)]
    pub inspection_shape: DrawingInspectionShape,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inspection_label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inspection_rate: String,
    #[serde(default = "default_true")]
    pub first_arrowhead_inside: bool,
    #[serde(default = "default_true")]
    pub second_arrowhead_inside: bool,
    #[serde(default)]
    pub leader: bool,
    #[serde(default)]
    pub first_arrowhead_style: DrawingArrowheadStyle,
    #[serde(default)]
    pub second_arrowhead_style: DrawingArrowheadStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_set_id: Option<String>,
}

/// Formatted drawing dimension text and frame metadata for sheet rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormattedDrawingDimension {
    pub primary_text: String,
    pub stacked_upper: Option<String>,
    pub stacked_lower: Option<String>,
    pub stacked_in_parens: bool,
    pub stacked_divider: bool,
    pub basic_frame: bool,
    pub inspection_shape: DrawingInspectionShape,
}

impl DrawingDimensionDefinition {
    /// Create a default dimension with canonical settings.
    /// Example: `DrawingDimensionDefinition::new("Dim1", "VIEW1", DrawingDimensionKind::LinearHorizontal, [0., 0.], [10., 0.], [5., -8.], 10.)`.
    pub fn new(
        name: impl Into<String>,
        view_name: impl Into<String>,
        kind: DrawingDimensionKind,
        anchor_start_mm: [f64; 2],
        anchor_end_mm: [f64; 2],
        text_position_mm: [f64; 2],
        model_value_mm: f64,
    ) -> Self {
        Self {
            name: name.into(),
            view_name: view_name.into(),
            kind,
            anchor_start_mm,
            anchor_end_mm,
            text_position_mm,
            model_value_mm,
            precision: None,
            override_displayed_value: false,
            displayed_value_override: String::new(),
            hide_dimension_value: false,
            text_template: default_text_template(),
            text_alignment: DrawingTextAlignment::Center,
            tolerance_method: DrawingToleranceMethod::Default,
            upper_tolerance: 0.0,
            lower_tolerance: 0.0,
            tolerance_precision: 2,
            hole_fit: default_hole_fit(),
            shaft_fit: default_shaft_fit(),
            inspection_enabled: false,
            inspection_shape: DrawingInspectionShape::None,
            inspection_label: String::new(),
            inspection_rate: String::new(),
            first_arrowhead_inside: true,
            second_arrowhead_inside: true,
            leader: kind == DrawingDimensionKind::Radius,
            first_arrowhead_style: DrawingArrowheadStyle::ByStyle,
            second_arrowhead_style: DrawingArrowheadStyle::ByStyle,
            style_name: None,
            baseline_set_id: None,
        }
    }

    /// Resolve effective precision (0..=8) from override or assigned style.
    pub fn effective_precision(&self, style: &DrawingDimensionStyle) -> usize {
        self.precision.unwrap_or(style.linear_precision).min(8) as usize
    }

    /// Return the precise model value converted into the style's linear units.
    pub fn model_value_in_style_units(&self, style: &DrawingDimensionStyle) -> f64 {
        style.linear_unit.from_mm(self.model_value_mm)
    }

    /// Format the dimension text and frame decoration for display on the drawing sheet.
    pub fn format(&self, style: &DrawingDimensionStyle) -> FormattedDrawingDimension {
        let inspection_shape = if self.inspection_enabled {
            self.inspection_shape
        } else {
            DrawingInspectionShape::None
        };
        if self.hide_dimension_value {
            let trimmed = self.text_template.replace("<<>>", "");
            let text = if trimmed.trim().is_empty() {
                "<TEXT>".to_string()
            } else {
                trimmed
            };
            return plain_formatted(text, false, inspection_shape);
        }
        let prec = self.effective_precision(style);
        let tol_prec = self.tolerance_precision.min(8) as usize;
        let nominal_val = self.model_value_in_style_units(style);
        let suffix = if style.unit_string {
            format!(" {}", style.linear_unit.suffix())
        } else {
            String::new()
        };
        let radius_prefix = if self.kind == DrawingDimensionKind::Radius {
            "R"
        } else {
            ""
        };
        let base_num =
            if self.override_displayed_value && !self.displayed_value_override.trim().is_empty() {
                self.displayed_value_override.trim().to_string()
            } else {
                format!("{nominal_val:.prec$}")
            };
        let nominal = format!("{radius_prefix}{}{base_num}{suffix}", style.prefix);
        let mut out = self.apply_tolerance(
            nominal,
            nominal_val,
            prec,
            tol_prec,
            style,
            inspection_shape,
        );
        if self.text_template != "<<>>" && !self.text_template.is_empty() {
            out.primary_text = self.text_template.replace("<<>>", &out.primary_text);
        }
        out
    }

    fn apply_tolerance(
        &self,
        nominal: String,
        nominal_val: f64,
        prec: usize,
        tol_prec: usize,
        style: &DrawingDimensionStyle,
        inspection_shape: DrawingInspectionShape,
    ) -> FormattedDrawingDimension {
        let up = self.upper_tolerance;
        let lo = self.lower_tolerance;
        let (fit_up_mm, fit_lo_mm) =
            iso_hole_fit_deviations_mm(&self.hole_fit, self.model_value_mm);
        let fit_up = style.linear_unit.from_mm(fit_up_mm);
        let fit_lo = style.linear_unit.from_mm(fit_lo_mm);
        match self.tolerance_method {
            DrawingToleranceMethod::Default => plain_formatted(nominal, false, inspection_shape),
            DrawingToleranceMethod::Basic => plain_formatted(nominal, true, inspection_shape),
            DrawingToleranceMethod::Reference => {
                plain_formatted(format!("({nominal})"), false, inspection_shape)
            }
            DrawingToleranceMethod::Symmetric => plain_formatted(
                format!("{nominal} \u{00B1} {:.tol_prec$}", up.abs()),
                false,
                inspection_shape,
            ),
            DrawingToleranceMethod::Deviation => FormattedDrawingDimension {
                primary_text: nominal,
                stacked_upper: Some(format!("+{:.tol_prec$}", up.abs())),
                stacked_lower: Some(format!("-{:.tol_prec$}", lo.abs())),
                stacked_in_parens: false,
                stacked_divider: false,
                basic_frame: false,
                inspection_shape,
            },
            DrawingToleranceMethod::LimitsStacked => FormattedDrawingDimension {
                primary_text: String::new(),
                stacked_upper: Some(format!("{:.prec$}", nominal_val + up)),
                stacked_lower: Some(format!("{:.prec$}", nominal_val - lo.abs())),
                stacked_in_parens: false,
                stacked_divider: false,
                basic_frame: false,
                inspection_shape,
            },
            DrawingToleranceMethod::LimitsLinear => plain_formatted(
                format!(
                    "{:.prec$} - {:.prec$}",
                    nominal_val - lo.abs(),
                    nominal_val + up
                ),
                false,
                inspection_shape,
            ),
            DrawingToleranceMethod::Max => {
                plain_formatted(format!("{nominal} MAX"), false, inspection_shape)
            }
            DrawingToleranceMethod::Min => {
                plain_formatted(format!("{nominal} MIN"), false, inspection_shape)
            }
            DrawingToleranceMethod::LimitsFitsStacked => FormattedDrawingDimension {
                primary_text: nominal,
                stacked_upper: Some(self.hole_fit.clone()),
                stacked_lower: Some(self.shaft_fit.clone()),
                stacked_in_parens: false,
                stacked_divider: true,
                basic_frame: false,
                inspection_shape,
            },
            DrawingToleranceMethod::LimitsFitsLinear => plain_formatted(
                format!("{nominal} {}/{}", self.hole_fit, self.shaft_fit),
                false,
                inspection_shape,
            ),
            DrawingToleranceMethod::LimitsFitsShowSize => FormattedDrawingDimension {
                primary_text: format!("{nominal} {}", self.hole_fit),
                stacked_upper: Some(format!("{:.prec$}", nominal_val + fit_up)),
                stacked_lower: Some(format!("{:.prec$}", nominal_val + fit_lo)),
                stacked_in_parens: true,
                stacked_divider: false,
                basic_frame: false,
                inspection_shape,
            },
            DrawingToleranceMethod::LimitsFitsShowTolerance => FormattedDrawingDimension {
                primary_text: format!("{nominal} {}", self.hole_fit),
                stacked_upper: Some(format_signed(fit_up, tol_prec)),
                stacked_lower: Some(format_signed(fit_lo, tol_prec)),
                stacked_in_parens: true,
                stacked_divider: false,
                basic_frame: false,
                inspection_shape,
            },
        }
    }
}

/// Approximate ISO 286 hole fit deviations `(upper_mm, lower_mm)` for common designations.
pub fn iso_hole_fit_deviations_mm(designation: &str, nominal_mm: f64) -> (f64, f64) {
    let it_base = if nominal_mm <= 3.0 {
        0.006
    } else if nominal_mm <= 6.0 {
        0.008
    } else if nominal_mm <= 10.0 {
        0.009
    } else if nominal_mm <= 18.0 {
        0.011
    } else if nominal_mm <= 30.0 {
        0.013
    } else if nominal_mm <= 50.0 {
        0.016
    } else if nominal_mm <= 80.0 {
        0.019
    } else if nominal_mm <= 120.0 {
        0.022
    } else {
        0.025
    };
    match designation {
        "H6" => (it_base, 0.0),
        "H7" => (it_base * 1.58, 0.0),
        "H8" => (it_base * 2.42, 0.0),
        "H9" => (it_base * 3.89, 0.0),
        "H11" => (it_base * 10.0, 0.0),
        "G7" => (it_base * 1.58 + 0.010, 0.010),
        "JS7" => (it_base * 0.79, -it_base * 0.79),
        _ => (it_base * 1.58, 0.0),
    }
}

fn format_signed(value: f64, precision: usize) -> String {
    if value < -1e-9 {
        format!("-{:.precision$}", value.abs())
    } else {
        format!("+{:.precision$}", value.abs())
    }
}

fn plain_formatted(
    primary_text: String,
    basic_frame: bool,
    inspection_shape: DrawingInspectionShape,
) -> FormattedDrawingDimension {
    FormattedDrawingDimension {
        primary_text,
        stacked_upper: None,
        stacked_lower: None,
        stacked_in_parens: false,
        stacked_divider: false,
        basic_frame,
        inspection_shape,
    }
}

fn default_text_template() -> String {
    "<<>>".into()
}

fn default_tol_precision() -> u8 {
    2
}

fn default_hole_fit() -> String {
    "H7".into()
}

fn default_shaft_fit() -> String {
    "h7".into()
}

fn default_true() -> bool {
    true
}
