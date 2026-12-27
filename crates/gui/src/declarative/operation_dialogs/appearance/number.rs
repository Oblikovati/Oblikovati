// SPDX-License-Identifier: GPL-2.0-only
//! The text of a number in a form: how it shows, and what the user can type.

use oblikovati_command_core::SurfaceNumber;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

/// A wheel moves a number by this many steps, as it moves a text by three lines.
const WHEEL_STEPS: f64 = 3.;

/// Example: `shown(&number)` is `304.80 mm`.
pub(super) fn shown(number: &SurfaceNumber) -> String {
    let text = format!("{:.*}", number.decimals, number.value);
    match number.unit {
        "" => text,
        "°" => format!("{text}°"),
        unit => format!("{text} {unit}"),
    }
}

/// The number that `text` tells; a length can have its own unit, for example `6 in`.
pub(super) fn typed(text: &str, number: &SurfaceNumber) -> Result<f64, String> {
    let text = text.trim();
    let value = match number.unit {
        "mm" => millimeters(text),
        "°" => text.trim_end_matches(['°', ' ']).parse().ok(),
        _ => text.parse().ok(),
    };
    let value = value.filter(|value: &f64| value.is_finite());
    value.ok_or_else(|| {
        let unit = Some(number.unit).filter(|unit| !unit.is_empty());
        let unit = unit.map(|unit| format!(" in {unit}")).unwrap_or_default();
        format!("{text:?}: expected a number{unit}")
    })
}

fn millimeters(text: &str) -> Option<f64> {
    let units = UnitsOfMeasure::default();
    let length = units.parse(text, Dimension::Length).ok()?;
    let is_length = length.dimension == Dimension::Length;
    is_length.then(|| units.to_preferred(length))
}

/// One unit of the last digit that the form shows.
pub(super) fn step(number: &SurfaceNumber) -> f64 {
    10_f64.powi(-(number.decimals as i32))
}

pub(super) fn after_wheel(number: &SurfaceNumber, turns: f32) -> f64 {
    number.value + f64::from(turns) * WHEEL_STEPS * step(number)
}

/// A share of a whole shows its place between nothing and all on a slider.
pub(super) fn is_share(number: &SurfaceNumber) -> bool {
    let whole = number.most == 1. || number.most == 100.;
    number.unit.is_empty() && number.least == 0. && whole
}
