// SPDX-License-Identifier: GPL-2.0-only
//! Format sketch dimension annotation text for document display modes and tolerance bands.
use oblikovati_api::types::{
    DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME, DIMENSION_DISPLAY_PRECISE_VALUE,
    DIMENSION_DISPLAY_TOLERANCE, TOLERANCE_BASIC, TOLERANCE_DEFAULT, TOLERANCE_DEVIATION,
    TOLERANCE_LIMIT_LINEAR, TOLERANCE_LIMITS_FITS_LINEAR, TOLERANCE_LIMITS_FITS_SHOW_SIZE,
    TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE, TOLERANCE_LIMITS_FITS_STACKED, TOLERANCE_LIMITS_STACKED,
    TOLERANCE_MAX, TOLERANCE_MIN, TOLERANCE_SYMMETRIC, Tolerance,
};
use oblikovati_model::{
    history::DocumentSnapshot,
    parameter::{ParameterState, standard_tolerance_for_precision},
    quantity::{Dimension, Quantity},
};

/// Result of formatting one driving dimension's canvas annotation.
pub(super) struct FormattedAnnotation {
    pub text: String,
    pub basic_box: bool,
}

/// Format a healthy driving dimension according to its tolerance and document display settings.
pub(super) fn format_driving_annotation(
    snapshot: &DocumentSnapshot,
    quantity: Quantity,
    state: &ParameterState<u64>,
    stored_expression: &str,
    has_drivers: bool,
) -> FormattedAnnotation {
    let settings = snapshot.parameters.settings();
    let is_angle = quantity.dimension == Dimension::Angle;
    let doc_prec = if is_angle {
        settings.angular_dimension_precision
    } else {
        settings.linear_dimension_precision
    };
    let precision = if state.annotations.precision > 0 {
        state.annotations.precision
    } else {
        doc_prec
    }
    .clamp(0, 8) as usize;
    let nominal_qty = state.current_value().unwrap_or(quantity);
    let display_val = to_display_value(snapshot, nominal_qty);
    let base = format_scalar(display_val, precision, is_angle);
    if settings.dimension_display_type == DIMENSION_DISPLAY_NAME {
        return plain(state.name.clone());
    }
    if settings.dimension_display_type == DIMENSION_DISPLAY_EXPRESSION {
        return plain(format!("{} = {stored_expression}", state.name));
    }
    if settings.dimension_display_type == DIMENSION_DISPLAY_PRECISE_VALUE {
        let precise = snapshot
            .parameters
            .units()
            .format_precise(quantity)
            .unwrap_or_else(|_| base.clone());
        return plain(precise);
    }
    let show_tol = settings.dimension_display_type == DIMENSION_DISPLAY_TOLERANCE;
    let tol = &state.tolerance;
    let formatted = match tol.type_ {
        TOLERANCE_BASIC => FormattedAnnotation {
            text: base,
            basic_box: true,
        },
        TOLERANCE_MAX => plain(format!("{base} MAX")),
        TOLERANCE_MIN => plain(format!("{base} MIN")),
        TOLERANCE_SYMMETRIC if show_tol => {
            let band = to_display_delta(snapshot, quantity.dimension, tol.upper.abs());
            let band_text = format_scalar(band, precision, is_angle);
            plain(format!("{base} \u{00B1} {band_text}"))
        }
        TOLERANCE_DEVIATION => {
            let up = to_display_delta(snapshot, quantity.dimension, tol.upper);
            let lo = to_display_delta(snapshot, quantity.dimension, tol.lower);
            plain(format!(
                "{base} {} / {}",
                format_signed(up, precision, is_angle),
                format_signed(lo, precision, is_angle),
            ))
        }
        TOLERANCE_LIMITS_STACKED => {
            let up = display_val + to_display_delta(snapshot, quantity.dimension, tol.upper);
            let lo = display_val + to_display_delta(snapshot, quantity.dimension, tol.lower);
            plain(format!(
                "{} / {}",
                format_scalar(up, precision, is_angle),
                format_scalar(lo, precision, is_angle),
            ))
        }
        TOLERANCE_LIMIT_LINEAR => {
            let up = display_val + to_display_delta(snapshot, quantity.dimension, tol.upper);
            let lo = display_val + to_display_delta(snapshot, quantity.dimension, tol.lower);
            plain(format!(
                "{} - {}",
                format_scalar(lo, precision, is_angle),
                format_scalar(up, precision, is_angle),
            ))
        }
        TOLERANCE_LIMITS_FITS_STACKED | TOLERANCE_LIMITS_FITS_LINEAR => {
            plain(format!("{base} {}", fit_tag(tol)))
        }
        TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE => {
            let up = to_display_delta(snapshot, quantity.dimension, tol.upper);
            let lo = to_display_delta(snapshot, quantity.dimension, tol.lower);
            plain(format!(
                "{base} {} {} / {}",
                fit_tag(tol),
                format_signed(up, precision, is_angle),
                format_signed(lo, precision, is_angle),
            ))
        }
        TOLERANCE_LIMITS_FITS_SHOW_SIZE => {
            let up = display_val + to_display_delta(snapshot, quantity.dimension, tol.upper);
            let lo = display_val + to_display_delta(snapshot, quantity.dimension, tol.lower);
            plain(format!(
                "{base} {} {} / {}",
                fit_tag(tol),
                format_scalar(up, precision, is_angle),
                format_scalar(lo, precision, is_angle),
            ))
        }
        kind if (kind == TOLERANCE_DEFAULT || kind.0 == 0)
            && show_tol
            && settings.use_standard_tolerances =>
        {
            let raw = if is_angle {
                &settings.angular_standard_tolerance
            } else {
                &settings.linear_standard_tolerance
            };
            if let Some(std_tol) = standard_tolerance_for_precision(raw, precision as i64) {
                let mag = parse_magnitude(&std_tol);
                let mag_text = match mag {
                    Some(v) => format_scalar(v, precision, is_angle),
                    None => std_tol,
                };
                plain(format!("{base} \u{00B1} {mag_text}"))
            } else {
                plain(base)
            }
        }
        _ => plain(base),
    };
    if has_drivers && !formatted.basic_box && tol.type_.0 <= 1 {
        return plain(format!("fx:{}", formatted.text));
    }
    formatted
}

fn plain(text: String) -> FormattedAnnotation {
    FormattedAnnotation {
        text,
        basic_box: false,
    }
}

fn fit_tag(tol: &Tolerance) -> String {
    match (
        tol.hole_tolerance.is_empty(),
        tol.shaft_tolerance.is_empty(),
    ) {
        (false, false) => format!("{}/{}", tol.hole_tolerance, tol.shaft_tolerance),
        (false, true) => tol.hole_tolerance.clone(),
        (true, false) => tol.shaft_tolerance.clone(),
        (true, true) => String::new(),
    }
}

fn to_display_value(snapshot: &DocumentSnapshot, quantity: Quantity) -> f64 {
    if quantity.dimension == Dimension::Angle {
        return quantity.value.to_degrees();
    }
    snapshot.parameters.units().to_preferred(quantity)
}

fn to_display_delta(snapshot: &DocumentSnapshot, dimension: Dimension, working_delta: f64) -> f64 {
    if dimension == Dimension::Angle {
        return working_delta.to_degrees();
    }
    snapshot
        .parameters
        .units()
        .to_preferred(Quantity::new(working_delta, dimension))
}

fn format_scalar(value: f64, precision: usize, keep_trailing_zeros: bool) -> String {
    let cleaned = if value.abs() < 1e-12 { 0.0 } else { value };
    let fixed = format!("{cleaned:.precision$}");
    if keep_trailing_zeros || !fixed.contains('.') {
        return fixed;
    }
    fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn format_signed(value: f64, precision: usize, keep_trailing_zeros: bool) -> String {
    let sign = if value < -1e-12 { "-" } else { "+" };
    let mag = format_scalar(value.abs(), precision, keep_trailing_zeros);
    format!("{sign}{mag}")
}

fn parse_magnitude(raw: &str) -> Option<f64> {
    raw.split_whitespace().next()?.parse::<f64>().ok()
}
