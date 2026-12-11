// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension, ordinate dimension, and style view-model DTOs (#4308).

use super::{
    GuiDrawingArrowheadStyle, GuiDrawingDimensionKind, GuiDrawingInspectionShape,
    GuiDrawingLinearUnit, GuiDrawingOrdinateAxis, GuiDrawingTextAlignment,
    GuiDrawingToleranceMethod,
};
use oblikovati_api::types::{DRAFTING_ANSI, DraftingStandard};

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingDimensionStyle {
    pub name: String,
    pub is_standard: bool,
    pub linear_unit: GuiDrawingLinearUnit,
    pub decimal_marker: String,
    pub linear_precision: u8,
    pub angular_precision: u8,
    pub unit_string: bool,
    pub leading_zeros: bool,
    pub trailing_zeros: bool,
    pub alternate_units_enabled: bool,
    pub text_height_mm: f64,
    pub arrow_size_mm: f64,
    pub prefix: String,
    pub suffix: String,
    pub tolerance_method: GuiDrawingToleranceMethod,
    pub arrowhead_style: GuiDrawingArrowheadStyle,
}

impl GuiDrawingDimensionStyle {
    pub fn for_standard(standard: DraftingStandard) -> Self {
        let ansi = standard == DRAFTING_ANSI;
        Self {
            name: if ansi {
                "Default (ANSI)"
            } else {
                "Default (ISO)"
            }
            .into(),
            is_standard: true,
            linear_unit: if ansi {
                GuiDrawingLinearUnit::Inches
            } else {
                GuiDrawingLinearUnit::Millimeters
            },
            decimal_marker: ".".into(),
            linear_precision: 2,
            angular_precision: 2,
            unit_string: false,
            leading_zeros: !ansi,
            trailing_zeros: true,
            alternate_units_enabled: false,
            text_height_mm: if ansi { 3.0 } else { 3.5 },
            arrow_size_mm: if ansi { 3.0 } else { 3.5 },
            prefix: String::new(),
            suffix: String::new(),
            tolerance_method: GuiDrawingToleranceMethod::Default,
            arrowhead_style: GuiDrawingArrowheadStyle::Filled,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingDimensionDefinition {
    pub name: String,
    pub view_name: String,
    pub kind: GuiDrawingDimensionKind,
    pub anchor_start_mm: [f64; 2],
    pub anchor_end_mm: [f64; 2],
    pub text_position_mm: [f64; 2],
    pub model_value_mm: f64,
    pub precision: Option<u8>,
    pub override_displayed_value: bool,
    pub displayed_value_override: String,
    pub hide_dimension_value: bool,
    pub text_template: String,
    pub text_alignment: GuiDrawingTextAlignment,
    pub tolerance_method: GuiDrawingToleranceMethod,
    pub upper_tolerance: f64,
    pub lower_tolerance: f64,
    pub tolerance_precision: u8,
    pub hole_fit: String,
    pub shaft_fit: String,
    pub inspection_enabled: bool,
    pub inspection_shape: GuiDrawingInspectionShape,
    pub inspection_label: String,
    pub inspection_rate: String,
    pub first_arrowhead_inside: bool,
    pub second_arrowhead_inside: bool,
    pub leader: bool,
    pub first_arrowhead_style: GuiDrawingArrowheadStyle,
    pub second_arrowhead_style: GuiDrawingArrowheadStyle,
    pub style_name: Option<String>,
    pub baseline_set_id: Option<String>,
    pub wire_type: Option<String>,
    pub value_deg: f64,
    pub prefix: String,
    pub suffix: String,
    pub dual_unit: bool,
    pub retrieved_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFormattedDrawingDimension {
    pub primary_text: String,
    pub stacked_upper: Option<String>,
    pub stacked_lower: Option<String>,
    pub stacked_in_parens: bool,
    pub stacked_divider: bool,
    pub basic_frame: bool,
    pub inspection_shape: GuiDrawingInspectionShape,
}

impl GuiDrawingDimensionDefinition {
    pub fn new(
        name: impl Into<String>,
        view_name: impl Into<String>,
        kind: GuiDrawingDimensionKind,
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
            text_template: "<<>>".into(),
            text_alignment: GuiDrawingTextAlignment::Center,
            tolerance_method: GuiDrawingToleranceMethod::Default,
            upper_tolerance: 0.0,
            lower_tolerance: 0.0,
            tolerance_precision: 2,
            hole_fit: "H7".into(),
            shaft_fit: "h7".into(),
            inspection_enabled: false,
            inspection_shape: GuiDrawingInspectionShape::None,
            inspection_label: String::new(),
            inspection_rate: String::new(),
            first_arrowhead_inside: true,
            second_arrowhead_inside: true,
            leader: kind == GuiDrawingDimensionKind::Radius,
            first_arrowhead_style: GuiDrawingArrowheadStyle::ByStyle,
            second_arrowhead_style: GuiDrawingArrowheadStyle::ByStyle,
            style_name: None,
            baseline_set_id: None,
            wire_type: None,
            value_deg: 0.0,
            prefix: String::new(),
            suffix: String::new(),
            dual_unit: false,
            retrieved_from: None,
        }
    }

    pub fn effective_precision(&self, style: &GuiDrawingDimensionStyle) -> usize {
        self.precision.unwrap_or(style.linear_precision).min(8) as usize
    }

    pub fn model_value_in_style_units(&self, style: &GuiDrawingDimensionStyle) -> f64 {
        style.linear_unit.from_mm(self.model_value_mm)
    }

    pub fn format(&self, style: &GuiDrawingDimensionStyle) -> GuiFormattedDrawingDimension {
        let insp = if self.inspection_enabled {
            self.inspection_shape
        } else {
            GuiDrawingInspectionShape::None
        };
        if self.hide_dimension_value {
            let trimmed = self.text_template.replace("<<>>", "");
            let label = if trimmed.trim().is_empty() {
                "<TEXT>".to_owned()
            } else {
                trimmed
            };
            return plain_dim(label, false, insp);
        }
        let prec = self.effective_precision(style);
        let tprec = self.tolerance_precision.min(8) as usize;
        let val = self.model_value_in_style_units(style);
        let unit = if style.unit_string {
            format!(" {}", style.linear_unit.suffix())
        } else {
            String::new()
        };
        let rad = if self.kind == GuiDrawingDimensionKind::Radius {
            "R"
        } else {
            ""
        };
        let num =
            if self.override_displayed_value && !self.displayed_value_override.trim().is_empty() {
                self.displayed_value_override.trim().to_owned()
            } else {
                format!("{val:.prec$}")
            };
        let nominal = format!("{rad}{}{num}{unit}", style.prefix);
        let mut formatted = self.format_with_tolerance(nominal, val, prec, tprec, style, insp);
        if self.text_template != "<<>>" && !self.text_template.is_empty() {
            formatted.primary_text = self.text_template.replace("<<>>", &formatted.primary_text);
        }
        formatted
    }

    fn format_with_tolerance(
        &self,
        nominal: String,
        val: f64,
        prec: usize,
        tprec: usize,
        style: &GuiDrawingDimensionStyle,
        insp: GuiDrawingInspectionShape,
    ) -> GuiFormattedDrawingDimension {
        let (up, lo) = (self.upper_tolerance, self.lower_tolerance);
        let (fu_mm, fl_mm) = iso_hole_fit_deviations_mm(&self.hole_fit, self.model_value_mm);
        let (fu, fl) = (
            style.linear_unit.from_mm(fu_mm),
            style.linear_unit.from_mm(fl_mm),
        );
        use GuiDrawingToleranceMethod as M;
        match self.tolerance_method {
            M::Default => plain_dim(nominal, false, insp),
            M::Basic => plain_dim(nominal, true, insp),
            M::Reference => plain_dim(format!("({nominal})"), false, insp),
            M::Symmetric => plain_dim(
                format!("{nominal} \u{00B1} {:.tprec$}", up.abs()),
                false,
                insp,
            ),
            M::Deviation => stacked_dim(
                nominal,
                format!("+{:.tprec$}", up.abs()),
                format!("-{:.tprec$}", lo.abs()),
                false,
                false,
                insp,
            ),
            M::LimitsStacked => stacked_dim(
                String::new(),
                format!("{:.prec$}", val + up),
                format!("{:.prec$}", val - lo.abs()),
                false,
                false,
                insp,
            ),
            M::LimitsLinear => plain_dim(
                format!("{:.prec$} - {:.prec$}", val - lo.abs(), val + up),
                false,
                insp,
            ),
            M::Max => plain_dim(format!("{nominal} MAX"), false, insp),
            M::Min => plain_dim(format!("{nominal} MIN"), false, insp),
            M::LimitsFitsStacked => stacked_dim(
                nominal,
                self.hole_fit.clone(),
                self.shaft_fit.clone(),
                false,
                true,
                insp,
            ),
            M::LimitsFitsLinear => plain_dim(
                format!("{nominal} {}/{}", self.hole_fit, self.shaft_fit),
                false,
                insp,
            ),
            M::LimitsFitsShowSize => stacked_dim(
                format!("{nominal} {}", self.hole_fit),
                format!("{:.prec$}", val + fu),
                format!("{:.prec$}", val + fl),
                true,
                false,
                insp,
            ),
            M::LimitsFitsShowTolerance => stacked_dim(
                format!("{nominal} {}", self.hole_fit),
                signed_val(fu, tprec),
                signed_val(fl, tprec),
                true,
                false,
                insp,
            ),
        }
    }
}

pub fn iso_hole_fit_deviations_mm(designation: &str, nominal_mm: f64) -> (f64, f64) {
    const BANDS: &[(f64, f64)] = &[
        (3.0, 0.006),
        (6.0, 0.008),
        (10.0, 0.009),
        (18.0, 0.011),
        (30.0, 0.013),
        (50.0, 0.016),
        (80.0, 0.019),
        (120.0, 0.022),
    ];
    let base = BANDS
        .iter()
        .find(|&&(lim, _)| nominal_mm <= lim)
        .map_or(0.025, |&(_, v)| v);
    match designation {
        "H6" => (base, 0.0),
        "H8" => (base * 2.42, 0.0),
        "H9" => (base * 3.89, 0.0),
        "H11" => (base * 10.0, 0.0),
        "G7" => (base * 1.58 + 0.010, 0.010),
        "JS7" => (base * 0.79, -base * 0.79),
        _ => (base * 1.58, 0.0),
    }
}

fn signed_val(value: f64, prec: usize) -> String {
    let sign = if value < -1.0e-9 { "-" } else { "+" };
    format!("{sign}{:.prec$}", value.abs())
}

fn plain_dim(
    primary_text: String,
    basic_frame: bool,
    inspection_shape: GuiDrawingInspectionShape,
) -> GuiFormattedDrawingDimension {
    GuiFormattedDrawingDimension {
        primary_text,
        stacked_upper: None,
        stacked_lower: None,
        stacked_in_parens: false,
        stacked_divider: false,
        basic_frame,
        inspection_shape,
    }
}

fn stacked_dim(
    primary_text: String,
    upper: String,
    lower: String,
    in_parens: bool,
    divider: bool,
    inspection_shape: GuiDrawingInspectionShape,
) -> GuiFormattedDrawingDimension {
    GuiFormattedDrawingDimension {
        primary_text,
        stacked_upper: Some(upper),
        stacked_lower: Some(lower),
        stacked_in_parens: in_parens,
        stacked_divider: divider,
        basic_frame: false,
        inspection_shape,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingOrdinateOrigin {
    pub name: String,
    pub view_name: String,
    pub origin_mm: [f64; 2],
    pub indicator_visible: bool,
}

impl GuiDrawingOrdinateOrigin {
    pub fn new(name: impl Into<String>, view_name: impl Into<String>, origin_mm: [f64; 2]) -> Self {
        Self {
            name: name.into(),
            view_name: view_name.into(),
            origin_mm,
            indicator_visible: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiDrawingOrdinateSetOptions {
    pub allow_broken_leaders: bool,
    pub positive_both_directions: bool,
    pub reverse_direction: bool,
    pub continuous_running: bool,
    pub align_members: bool,
    pub show_direction: bool,
    pub use_origin_indicator: bool,
}

impl Default for GuiDrawingOrdinateSetOptions {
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

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingOrdinateDimension {
    pub name: String,
    pub view_name: String,
    pub origin_name: String,
    pub axis: GuiDrawingOrdinateAxis,
    pub target_mm: [f64; 2],
    pub text_position_mm: [f64; 2],
    pub model_value_mm: f64,
    pub precision: Option<u8>,
    pub style_name: Option<String>,
    pub text_template: String,
    pub ordinate_set_id: Option<String>,
    pub set_options: GuiDrawingOrdinateSetOptions,
    pub signed_delta_mm: Option<f64>,
}

impl GuiDrawingOrdinateDimension {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: impl Into<String>,
        view_name: impl Into<String>,
        origin_name: impl Into<String>,
        axis: GuiDrawingOrdinateAxis,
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
            text_template: "<<>>".into(),
            ordinate_set_id: None,
            set_options: GuiDrawingOrdinateSetOptions::default(),
            signed_delta_mm: None,
        }
    }

    pub fn effective_precision(&self, style: &GuiDrawingDimensionStyle) -> usize {
        self.precision.unwrap_or(style.linear_precision).min(8) as usize
    }

    pub fn display_value_mm(&self) -> f64 {
        if self.model_value_mm.abs() < 1.0e-6 {
            return 0.0;
        }
        if self.set_options.positive_both_directions {
            return self.model_value_mm;
        }
        let raw = self.signed_delta_mm.unwrap_or(self.model_value_mm);
        let eff = if self.set_options.reverse_direction {
            -raw
        } else {
            raw
        };
        if eff < 0.0 {
            -self.model_value_mm
        } else {
            self.model_value_mm
        }
    }

    pub fn format(&self, style: &GuiDrawingDimensionStyle) -> String {
        let prec = self.effective_precision(style);
        let value = style.linear_unit.from_mm(self.display_value_mm());
        let unit = if style.unit_string {
            format!(" {}", style.linear_unit.suffix())
        } else {
            String::new()
        };
        let nominal = format!("{}{value:.prec$}{unit}", style.prefix);
        if self.text_template != "<<>>" && !self.text_template.is_empty() {
            self.text_template.replace("<<>>", &nominal)
        } else {
            nominal
        }
    }
}
