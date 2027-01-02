// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_foundation::{Dimension, Quantity};

/// The order of the multiplications changes only the last bits of a number.
const ROUNDING: f64 = 4.0 * f64::EPSILON;

fn same_quantity(left: Quantity, right: Quantity) -> bool {
    let difference = (left.value - right.value).abs();
    left.dimension == right.dimension && difference <= ROUNDING * right.value.abs()
}

impl<Id: Copy + Ord + Debug> ParameterCollection<Id> {
    /// Attach display units to unitless input; for example `parameters.qualify_authored("7", Dimension::Length)`.
    /// Failed or already dimensioned expressions retain their source and downstream diagnostics.
    pub fn qualify_authored(&self, source: &str, dimension: Dimension) -> String {
        let unit = self.units.preferred_name(dimension);
        if unit.is_empty() || !self.authored_is_unitless(source) {
            return source.into();
        }
        let trimmed = source.trim();
        if trimmed.parse::<f64>().is_ok() {
            return format!("{trimmed} {unit}");
        }
        self.promoted_source(trimmed, unit, dimension)
            .unwrap_or_else(|| format!("({trimmed}) * 1 {unit}"))
    }

    /// A calculation with numbers only gets its unit at the first number: `2*6` is
    /// `2 mm * 6 ul`. `None` when the value then differs, as for `1 + 2`.
    fn promoted_source(&self, source: &str, unit: &str, dimension: Dimension) -> Option<String> {
        let expression = Expression::parse(source, &self.units).ok()?;
        if !expression.references().is_empty() {
            return None;
        }
        let number = expression.evaluate().ok()?.value;
        let promoted = expression.scalar_display(&self.units, unit, true);
        let value = self.evaluate_expression(&promoted).ok()?;
        same_quantity(value, self.units.from_preferred(number, dimension)).then_some(promoted)
    }

    /// Add user-authored numeric input; for example `parameters.insert_authored_expression(id, "width", USER_PARAM, "7", Dimension::Length)`.
    pub fn insert_authored_expression(
        &mut self,
        id: Id,
        name: &str,
        kind: ParameterKind,
        source: &str,
        dimension: Dimension,
    ) -> Result<(), ParameterError<Id>> {
        let qualified = self.qualify_authored(source, dimension);
        self.insert_expression(id, name, kind, &qualified)
    }

    /// Edit user-authored numeric input; for example `parameters.set_authored_expression(id, "7", Dimension::Length)`.
    /// The requested category supplies a display unit, not a permanent dimension constraint.
    pub fn set_authored_expression(
        &mut self,
        id: Id,
        source: &str,
        dimension: Dimension,
    ) -> Result<(), ParameterError<Id>> {
        let qualified = self.qualify_authored(source, dimension);
        self.set_expression(id, &qualified)
    }

    fn authored_is_unitless(&self, source: &str) -> bool {
        self.evaluate_expression(source)
            .is_ok_and(|quantity| quantity.dimension == Dimension::Unitless)
    }
}
