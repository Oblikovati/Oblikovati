// SPDX-License-Identifier: GPL-2.0-only

use crate::quantity::Dimension;
use std::fmt;

/// Invalid authored input or document unit configuration.
#[derive(Clone, Debug, PartialEq)]
pub enum UnitError {
    UnknownUnit(String),
    Display(String),
    WrongCategory {
        name: String,
        expected: Dimension,
    },
    InvalidNumber(String),
    InvalidScale(f64),
    Conversion {
        value: f64,
        from: String,
        to: String,
        expected: &'static str,
    },
}

impl fmt::Display for UnitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Display(found) => fmt_display_error(formatter, found),
            Self::UnknownUnit(name) => fmt_unknown_unit(formatter, name),
            Self::WrongCategory { name, expected } => {
                fmt_wrong_category(formatter, name, *expected)
            }
            Self::InvalidNumber(input) => fmt_invalid_number(formatter, input),
            Self::Conversion {
                value,
                from,
                to,
                expected,
            } => fmt_conversion(formatter, *value, from, to, expected),
            Self::InvalidScale(scale) => fmt_invalid_scale(formatter, *scale),
        }
    }
}

fn fmt_unknown_unit(formatter: &mut fmt::Formatter<'_>, name: &str) -> fmt::Result {
    write!(formatter, "unit {name:?}: expected a registered unit name")
}

fn fmt_wrong_category(
    formatter: &mut fmt::Formatter<'_>,
    name: &str,
    expected: Dimension,
) -> fmt::Result {
    write!(
        formatter,
        "unit {name:?}: expected a registered {expected:?} unit"
    )
}

fn fmt_conversion(
    formatter: &mut fmt::Formatter<'_>,
    value: f64,
    from: &str,
    to: &str,
    expected: &str,
) -> fmt::Result {
    write!(
        formatter,
        "conversion of {value} from {from:?} to {to:?}: expected {expected}"
    )
}

fn fmt_display_error(formatter: &mut fmt::Formatter<'_>, found: &str) -> fmt::Result {
    write!(
        formatter,
        "unit display: found {found}; expected a finite numeric value within the selected format limits"
    )
}

fn fmt_invalid_number(formatter: &mut fmt::Formatter<'_>, input: &str) -> fmt::Result {
    write!(
        formatter,
        "quantity {input:?}: expected a finite decimal number followed by an optional unit"
    )
}

fn fmt_invalid_scale(formatter: &mut fmt::Formatter<'_>, scale: f64) -> fmt::Result {
    write!(
        formatter,
        "working scale {scale}: expected positive finite centimetres per unit with representable square and cube"
    )
}
impl std::error::Error for UnitError {}
