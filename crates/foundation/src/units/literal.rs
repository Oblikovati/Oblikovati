// SPDX-License-Identifier: GPL-2.0-only

use super::{UnitError, UnitsOfMeasure, registry};
use crate::quantity::{Dimension, Quantity};

impl UnitsOfMeasure {
    /// Parse a literal with optional units; example: `units.parse("25 mm", Dimension::Length)`.
    /// A suffix overrides the default category. This does not parse expressions.
    pub fn parse(&self, input: &str, default: Dimension) -> Result<Quantity, UnitError> {
        let (number, suffix) = split_literal(input);
        let value = number
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or_else(|| UnitError::InvalidNumber(input.to_owned()))?;
        if suffix.is_empty() {
            return Ok(self.from_preferred(value, default));
        }
        let unit = registry::lookup(suffix)?;
        Ok(self.to_working(value, unit.dimension, unit.factor))
    }

    /// Parse a finite literal in `dim`, returning finite `fallback` when `raw` is blank.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Dimension, UnitsOfMeasure};
    /// let units = UnitsOfMeasure::default();
    /// assert!((units.parse_working_or("25 mm", Dimension::Length, 1.0).unwrap() - 2.5).abs() < 1e-12);
    /// ```
    pub fn parse_working_or(
        &self,
        raw: &str,
        dim: Dimension,
        fallback: f64,
    ) -> Result<f64, UnitError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return finite_or_err(fallback, fallback.to_string());
        }
        let q = self.parse(trimmed, dim)?;
        if q.dimension != dim {
            return Err(UnitError::WrongCategory {
                name: trimmed.to_owned(),
                expected: dim,
            });
        }
        finite_or_err(q.value, trimmed.to_owned())
    }
}

fn finite_or_err(value: f64, label: String) -> Result<f64, UnitError> {
    value
        .is_finite()
        .then_some(value)
        .ok_or(UnitError::InvalidNumber(label))
}

fn split_literal(input: &str) -> (&str, &str) {
    let trimmed = input.trim();
    let end = numeric_prefix_len(trimmed);
    let (number, suffix) = trimmed.split_at(end);
    (number, suffix.trim())
}

/// Return the byte length of the leading numeric literal prefix in `input`.
pub fn numeric_prefix_len(input: &str) -> usize {
    input
        .bytes()
        .enumerate()
        .take_while(|&(index, byte)| number_byte(input.as_bytes(), index, byte))
        .count()
}

fn number_byte(input: &[u8], index: usize, byte: u8) -> bool {
    match byte {
        b'0'..=b'9' | b'.' => true,
        b'e' | b'E' => index > 0,
        b'+' | b'-' => index == 0 || matches!(input[index - 1], b'e' | b'E'),
        _ => false,
    }
}
