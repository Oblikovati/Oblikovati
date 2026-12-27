// SPDX-License-Identifier: GPL-2.0-only

use super::{CustomPropertyFormat, UnitError, trim_decimal};
use oblikovati_api::types::*;
use oblikovati_foundation::{angle_ticks, format_fixed_decimal};

pub(super) fn format(degrees: f64, options: &CustomPropertyFormat) -> Result<String, UnitError> {
    let precision = options.precision;
    let decimals = (precision.0 - PRECISION_SECONDS_ANGLE.0).max(0) as u32;
    let subsecond = 10u64.pow(decimals);
    let per_degree = match precision {
        PRECISION_DEGREES_ANGLE => 1,
        PRECISION_MINUTES_ANGLE => 60,
        _ => 3600 * subsecond,
    };
    let ticks = angle_ticks(degrees, per_degree)?;
    let body = components(ticks, per_degree, subsecond, decimals, options)?;
    Ok(if degrees.is_sign_negative() {
        format!("-{body}")
    } else {
        body
    })
}

fn components(
    ticks: u64,
    per_degree: u64,
    subsecond: u64,
    decimals: u32,
    options: &CustomPropertyFormat,
) -> Result<String, UnitError> {
    let degree = if options.show_units_string { "°" } else { "" };
    let whole = format!("{}{degree}", ticks / per_degree);
    if options.precision == PRECISION_DEGREES_ANGLE {
        return Ok(whole);
    }
    format_minutes_and_seconds(&whole, ticks % per_degree, subsecond, decimals, options)
}

fn format_minutes_and_seconds(
    whole: &str,
    remainder: u64,
    subsecond: u64,
    decimals: u32,
    options: &CustomPropertyFormat,
) -> Result<String, UnitError> {
    let mark = if options.show_units_string { "'" } else { "" };
    if options.precision == PRECISION_MINUTES_ANGLE {
        return Ok(format!("{whole} {remainder}{mark}"));
    }
    let prefix = format!("{whole} {}{mark}", remainder / (60 * subsecond));
    let rem = remainder % (60 * subsecond);
    format_seconds(&prefix, rem, subsecond, decimals, options)
}

fn format_seconds(
    prefix: &str,
    subsecond_ticks: u64,
    subsecond: u64,
    decimals: u32,
    options: &CustomPropertyFormat,
) -> Result<String, UnitError> {
    let second = subsecond_ticks as f64 / subsecond as f64;
    let text = trim_decimal(format_fixed_decimal(second, decimals.into())?, options);
    let second_mark = if options.show_units_string { "\"" } else { "" };
    Ok(format!("{prefix} {text}{second_mark}"))
}
