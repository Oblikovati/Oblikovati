// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export; canonical home is `oblikovati-parameters`.
pub use oblikovati_parameters::{BoundExpression, ConditionalValue, Expression, ExpressionError};

pub(crate) fn conditional_expression(
    source: &str,
    units: &oblikovati_foundation::UnitsOfMeasure,
    reference: impl FnMut(&str) -> Result<ConditionalValue, String>,
) -> Result<ConditionalValue, String> {
    Expression::evaluate_interval(source, units, reference)
}
