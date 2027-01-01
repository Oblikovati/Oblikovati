// SPDX-License-Identifier: GPL-2.0-only
//! The text of the label of a measured value (#4405).

use super::{
    Locator, LocatorKind,
    measurement::{LocatorValue, ValueUnit},
    patch_precision::precision_text,
    pick::amount_text,
};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

/// What an annotation shows until the user types its words.
const NEW_NOTE: &str = "Text";

/// The text of a locator that has no measured value.
fn own_words(locator: &Locator) -> Option<String> {
    let typed = locator.options.text.as_str();
    match locator.kind {
        LocatorKind::Annotation if typed.is_empty() => Some(NEW_NOTE.to_owned()),
        LocatorKind::Annotation => Some(typed.to_owned()),
        LocatorKind::PatchPrecision => Some(precision_text(&locator.options)),
        LocatorKind::Horizon => Some("Horizon".to_owned()),
        _ => None,
    }
}

impl LocatorValue {
    /// The value in the units of the document. A star tells that a different place is as near.
    pub(crate) fn text(&self, units: &UnitsOfMeasure, locator: &Locator) -> String {
        if let Some(words) = own_words(locator) {
            return words;
        }
        if locator.options.show_prefix || locator.kind.has_named_values() {
            return self.named_text(units);
        }
        self.starred_number(units)
    }

    /// The text of the row in the browser, which always has the name of the value.
    pub(crate) fn row_text(&self, units: &UnitsOfMeasure, locator: &Locator) -> String {
        own_words(locator).unwrap_or_else(|| self.named_text(units))
    }

    fn named_text(&self, units: &UnitsOfMeasure) -> String {
        format!("{}: {}", self.name, self.starred_number(units))
    }

    fn starred_number(&self, units: &UnitsOfMeasure) -> String {
        let star = if self.is_tie { " *" } else { "" };
        format!("{}{star}", self.number_text(units))
    }

    fn number_text(&self, units: &UnitsOfMeasure) -> String {
        let Some(amount) = self.amount else {
            return "infinity".into();
        };
        self.unit.text(amount, units)
    }
}

impl ValueUnit {
    pub(crate) fn text(self, amount: f64, units: &UnitsOfMeasure) -> String {
        match self {
            Self::Length => amount_text(amount, Dimension::Length, units),
            Self::Angle => amount_text(amount, Dimension::Angle, units),
            Self::Percent => format!("{:.1} %", 100.0 * amount),
            Self::Curvature => per_length(amount, 1, units),
            Self::GaussianCurvature => per_length(amount, 2, units),
        }
    }
}

/// A curvature has the inverse of the unit of a length. "0.1 1/mm" looks as "0.11/mm" in the view.
fn per_length(amount: f64, power: i32, units: &UnitsOfMeasure) -> String {
    let unit = units.preferred_name(Dimension::Length);
    let one = units.from_preferred(1.0, Dimension::Length).value;
    let number = four_digits(amount * one.powi(power));
    match power {
        1 => format!("{number}/{unit}"),
        _ => format!("{number}/{unit}^{power}"),
    }
}

/// A small value needs the digits after its zeros.
fn four_digits(value: f64) -> String {
    if value.abs() < LEAST_CURVATURE {
        return "0".into();
    }
    let digits = (3 - value.abs().log10().floor() as i32).max(0);
    let number = format!("{value:.*}", digits as usize);
    match number.contains('.') {
        true => number.trim_end_matches('0').trim_end_matches('.').into(),
        false => number,
    }
}

/// A smaller curvature is a rounding error.
const LEAST_CURVATURE: f64 = 1.0e-9; // tol:display
