// SPDX-License-Identifier: GPL-2.0-only
//! Tolerance and ISO 286 fit formatting helpers for [`DrawingDimensionDefinition`].

use super::dimension::{
    DrawingDimensionDefinition, DrawingInspectionShape, DrawingToleranceMethod,
    FormattedDrawingDimension,
};
use super::dimension_style::DrawingDimensionStyle;

/// Context bundled for tolerance formatting to keep helper signatures compact.
pub(super) struct ToleranceFormatCtx<'a> {
    pub(super) nominal: String,
    pub(super) symbol: &'static str,
    pub(super) nominal_val: f64,
    pub(super) prec: usize,
    pub(super) tol_prec: usize,
    pub(super) style: &'a DrawingDimensionStyle,
    pub(super) inspection_shape: DrawingInspectionShape,
}

impl DrawingDimensionDefinition {
    pub(super) fn apply_tolerance(&self, ctx: ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let shape = ctx.inspection_shape;
        match self.tolerance_method {
            DrawingToleranceMethod::Default => plain_formatted(ctx.nominal, false, shape),
            DrawingToleranceMethod::Basic => plain_formatted(ctx.nominal, true, shape),
            DrawingToleranceMethod::Reference => {
                plain_formatted(format!("({})", ctx.nominal), false, shape)
            }
            DrawingToleranceMethod::Symmetric => self.format_symmetric(&ctx),
            DrawingToleranceMethod::Max => {
                plain_formatted(format!("{} MAX", ctx.nominal), false, shape)
            }
            DrawingToleranceMethod::Min => {
                plain_formatted(format!("{} MIN", ctx.nominal), false, shape)
            }
            DrawingToleranceMethod::Deviation => self.format_deviation(&ctx),
            DrawingToleranceMethod::LimitsStacked => self.format_limits_stacked(&ctx),
            DrawingToleranceMethod::LimitsLinear => self.format_limits_linear(&ctx),
            _ => self.apply_fit_tolerance(&ctx),
        }
    }

    fn format_symmetric(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let tol_prec = ctx.tol_prec;
        plain_formatted(
            format!(
                "{} \u{00B1} {:.tol_prec$}",
                ctx.nominal,
                self.upper_tolerance.abs()
            ),
            false,
            ctx.inspection_shape,
        )
    }

    fn format_deviation(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let tol_prec = ctx.tol_prec;
        stacked_formatted(
            ctx.nominal.clone(),
            format!("+{:.tol_prec$}", self.upper_tolerance.abs()),
            format!("-{:.tol_prec$}", self.lower_tolerance.abs()),
            false,
            false,
            ctx.inspection_shape,
        )
    }

    fn format_limits_stacked(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        if self.effective_override().is_some() {
            return plain_formatted(ctx.nominal.clone(), false, ctx.inspection_shape);
        }
        let prec = ctx.prec;
        stacked_formatted(
            ctx.symbol.to_owned(),
            format!("{:.prec$}", ctx.nominal_val + self.upper_tolerance),
            format!("{:.prec$}", ctx.nominal_val - self.lower_tolerance.abs()),
            false,
            false,
            ctx.inspection_shape,
        )
    }

    fn format_limits_linear(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        if self.effective_override().is_some() {
            return plain_formatted(ctx.nominal.clone(), false, ctx.inspection_shape);
        }
        let prec = ctx.prec;
        plain_formatted(
            format!(
                "{}{:.prec$} - {:.prec$}",
                ctx.symbol,
                ctx.nominal_val - self.lower_tolerance.abs(),
                ctx.nominal_val + self.upper_tolerance
            ),
            false,
            ctx.inspection_shape,
        )
    }

    fn apply_fit_tolerance(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        match self.tolerance_method {
            DrawingToleranceMethod::LimitsFitsStacked => stacked_formatted(
                ctx.nominal.clone(),
                self.hole_fit.clone(),
                self.shaft_fit.clone(),
                false,
                true,
                ctx.inspection_shape,
            ),
            DrawingToleranceMethod::LimitsFitsLinear => plain_formatted(
                format!("{} {}/{}", ctx.nominal, self.hole_fit, self.shaft_fit),
                false,
                ctx.inspection_shape,
            ),
            _ => self.apply_fit_deviations(ctx),
        }
    }

    fn apply_fit_deviations(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let (up_mm, lo_mm) = iso_hole_fit_deviations_mm(&self.hole_fit, self.model_value_mm);
        let (up, lo) = (
            ctx.style.linear_unit.from_mm(up_mm),
            ctx.style.linear_unit.from_mm(lo_mm),
        );
        let primary = format!("{} {}", ctx.nominal, self.hole_fit);
        let (top, bot) = if self.tolerance_method == DrawingToleranceMethod::LimitsFitsShowSize {
            let prec = ctx.prec;
            (
                format!("{:.prec$}", ctx.nominal_val + up),
                format!("{:.prec$}", ctx.nominal_val + lo),
            )
        } else {
            (
                format_signed(up, ctx.tol_prec),
                format_signed(lo, ctx.tol_prec),
            )
        };
        stacked_formatted(primary, top, bot, true, false, ctx.inspection_shape)
    }
}

const ISO_IT6_BANDS_MM: &[(f64, f64)] = &[
    (3.0, 0.006),
    (6.0, 0.008),
    (10.0, 0.009),
    (18.0, 0.011),
    (30.0, 0.013),
    (50.0, 0.016),
    (80.0, 0.019),
    (120.0, 0.022),
];

/// Approximate ISO 286 hole fit deviations `(upper_mm, lower_mm)` for common designations.
///
/// # Example
/// ```ignore
/// use oblikovati_drawing::model::iso_hole_fit_deviations_mm;
/// let (upper, lower) = iso_hole_fit_deviations_mm("H7", 20.0);
/// assert!(upper > 0.0 && lower == 0.0);
/// ```
pub fn iso_hole_fit_deviations_mm(designation: &str, nominal_mm: f64) -> (f64, f64) {
    let it_base = ISO_IT6_BANDS_MM
        .iter()
        .find(|&&(upper, _)| nominal_mm <= upper)
        .map_or(0.025, |&(_, v)| v);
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

pub(super) fn plain_formatted(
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

fn stacked_formatted(
    primary_text: String,
    upper: String,
    lower: String,
    stacked_in_parens: bool,
    stacked_divider: bool,
    inspection_shape: DrawingInspectionShape,
) -> FormattedDrawingDimension {
    FormattedDrawingDimension {
        primary_text,
        stacked_upper: Some(upper),
        stacked_lower: Some(lower),
        stacked_in_parens,
        stacked_divider,
        basic_frame: false,
        inspection_shape,
    }
}

fn format_signed(value: f64, precision: usize) -> String {
    if value < -crate::tolerances::MODEL_EPS {
        format!("-{:.precision$}", value.abs())
    } else {
        format!("+{:.precision$}", value.abs())
    }
}
