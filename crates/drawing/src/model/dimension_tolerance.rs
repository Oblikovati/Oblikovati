// SPDX-License-Identifier: GPL-2.0-only
//! Tolerance and ISO 286 fit formatting helpers for [`DrawingDimensionDefinition`].

use super::dimension::{
    DrawingDimensionDefinition, DrawingInspectionShape, DrawingToleranceMethod,
    FormattedDrawingDimension,
};
use super::dimension_style::DrawingDimensionStyle;
use super::iso_fits::hole_deviations_mm;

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
        match self.method_in(ctx.style) {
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

    /// The method of the dimension; `Default` leaves the choice to the style.
    fn method_in(&self, style: &DrawingDimensionStyle) -> DrawingToleranceMethod {
        match self.tolerance_method {
            DrawingToleranceMethod::Default => style.tolerance_method,
            own => own,
        }
    }

    fn format_symmetric(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let tol_prec = ctx.tol_prec;
        plain_formatted(
            format!(
                "{} \u{00B1} {}",
                ctx.nominal,
                ctx.style.number(self.upper_tolerance.abs(), tol_prec)
            ),
            false,
            ctx.inspection_shape,
        )
    }

    fn format_deviation(&self, ctx: &ToleranceFormatCtx<'_>) -> FormattedDrawingDimension {
        let tol_prec = ctx.tol_prec;
        stacked_formatted(
            ctx.nominal.clone(),
            format!(
                "+{}",
                ctx.style.number(self.upper_tolerance.abs(), tol_prec)
            ),
            format!(
                "-{}",
                ctx.style.number(self.lower_tolerance.abs(), tol_prec)
            ),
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
            ctx.style
                .number(ctx.nominal_val + self.upper_tolerance, prec),
            ctx.style
                .number(ctx.nominal_val - self.lower_tolerance.abs(), prec),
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
                "{}{} - {}",
                ctx.symbol,
                ctx.style
                    .number(ctx.nominal_val - self.lower_tolerance.abs(), prec),
                ctx.style
                    .number(ctx.nominal_val + self.upper_tolerance, prec)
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
        let limits = hole_deviations_mm(&self.hole_fit, self.model_value_mm);
        let Some([up_mm, lo_mm]) = limits else {
            // The model can grow out of the ranges of the standard after the user chose the fit.
            let text = format!("{} {} (N/A)", ctx.nominal, self.hole_fit);
            return plain_formatted(text, false, ctx.inspection_shape);
        };
        let (up, lo) = (
            ctx.style.linear_unit.from_mm(up_mm),
            ctx.style.linear_unit.from_mm(lo_mm),
        );
        let primary = format!("{} {}", ctx.nominal, self.hole_fit);
        let (top, bot) = if self.tolerance_method == DrawingToleranceMethod::LimitsFitsShowSize {
            let prec = ctx.prec;
            (
                ctx.style.number(ctx.nominal_val + up, prec),
                ctx.style.number(ctx.nominal_val + lo, prec),
            )
        } else {
            (
                format_signed(ctx.style, up, ctx.tol_prec),
                format_signed(ctx.style, lo, ctx.tol_prec),
            )
        };
        stacked_formatted(primary, top, bot, true, false, ctx.inspection_shape)
    }
}

pub(super) fn plain_formatted(
    primary_text: String,
    basic_frame: bool,
    inspection_shape: DrawingInspectionShape,
) -> FormattedDrawingDimension {
    FormattedDrawingDimension {
        primary_text,
        trailing_text: String::new(),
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
        trailing_text: String::new(),
        stacked_upper: Some(upper),
        stacked_lower: Some(lower),
        stacked_in_parens,
        stacked_divider,
        basic_frame: false,
        inspection_shape,
    }
}

fn format_signed(style: &DrawingDimensionStyle, value: f64, precision: usize) -> String {
    let is_negative = value < -crate::tolerances::MODEL_EPS;
    let sign = if is_negative { '-' } else { '+' };
    format!("{sign}{}", style.number(value.abs(), precision))
}
