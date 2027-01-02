// SPDX-License-Identifier: GPL-2.0-only

//! Compile authored formulas and bind references to caller-owned stable identities.
mod binding;
mod conditional;
mod display;
mod error;
mod evaluate;
mod functions;
mod node;
mod parser;
mod rename;
mod token;

pub use binding::BoundExpression;
pub use conditional::{ConditionalValue, conditional_expression};
pub use error::ExpressionError;
use node::Node;
use oblikovati_foundation::{Quantity, UnitsOfMeasure};
pub(crate) use token::reference_name;

#[derive(Clone, Debug)]
struct ReferenceSpan {
    start: usize,
    end: usize,
    reference: usize,
}

/// An owned expression snapshot. Syntax nodes are flat to keep evaluation and drop stack-safe.
#[derive(Clone, Debug)]
pub struct Expression {
    source: String,
    nodes: Vec<Node>,
    references: Vec<String>,
    spans: Vec<ReferenceSpan>,
    root: usize,
}

impl Expression {
    /// Format explicit scalar units for an editor; example: `formula.scalar_display(&units, "mm", false)`.
    pub fn scalar_display(
        &self,
        units: &UnitsOfMeasure,
        bare_unit: &str,
        promote_first: bool,
    ) -> String {
        display::scalar_display(&self.source, units, bare_unit, promote_first)
    }
    /// Store an already measured quantity without parsing it; for example `Expression::constant(area)`.
    pub fn constant(quantity: Quantity) -> Self {
        Self {
            source: format!(
                "{} {}",
                quantity.value,
                oblikovati_foundation::category_name(quantity.dimension)
            ),
            nodes: vec![Node::Literal(quantity)],
            references: Vec::new(),
            spans: Vec::new(),
            root: 0,
        }
    }

    /// Compile in document working units; for example `Expression::parse("2 * width", &units)`.
    /// Bare expression numbers are unitless, independent of display preferences.
    pub fn parse(source: &str, units: &UnitsOfMeasure) -> Result<Self, ExpressionError> {
        parser::compile(source, units)
    }

    /// Compile a reference-free unitless result in its captured unit; formula operands stay unitless.
    /// Example: `Expression::parse_with_bare_unit("10", &units, "mm")?` retains source `10`.
    pub fn parse_with_bare_unit(
        source: &str,
        units: &UnitsOfMeasure,
        unit: &str,
    ) -> Result<Self, ExpressionError> {
        let expression = Self::parse(source, units)?;
        if unit.is_empty() || !expression.references.is_empty() {
            return Ok(expression);
        }
        let Some(value) = bare_unitless_value(&expression) else {
            return Ok(expression);
        };
        let mut converted = Self::parse(&format!("{value} {unit}"), units)?;
        converted.source = source.into();
        Ok(converted)
    }

    /// Evaluate a conditional interval expression over the shared formula syntax.
    pub fn evaluate_interval(
        source: &str,
        units: &UnitsOfMeasure,
        reference: impl FnMut(&str) -> Result<ConditionalValue, String>,
    ) -> Result<ConditionalValue, String> {
        conditional::conditional_expression(source, units, reference)
    }

    /// Return the authored source unchanged; for example `assert_eq!(formula.source(), "width");`.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Read distinct names in source order; for example `formula.references()`.
    pub fn references(&self) -> &[String] {
        &self.references
    }

    /// Evaluate a reference-free formula; for example `formula.evaluate()`.
    pub fn evaluate(&self) -> Result<Quantity, ExpressionError> {
        self.evaluate_with(|index| {
            Err(ExpressionError::Reference {
                name: self.references[index].clone(),
                expected: "a binding to a stable parameter ID",
            })
        })
    }

    /// Bind an independent snapshot; for example `formula.bind(|name| parameter_ids.get(name).copied())`.
    pub fn bind<Id: Copy + Ord>(
        &self,
        mut resolve: impl FnMut(&str) -> Option<Id>,
    ) -> BoundExpression<Id> {
        let bindings = self.references.iter().map(|name| resolve(name)).collect();
        BoundExpression {
            expression: self.clone(),
            bindings,
        }
    }
}

fn bare_unitless_value(expression: &Expression) -> Option<f64> {
    let value = expression.evaluate().ok()?;
    if value.dimension != oblikovati_foundation::Dimension::Unitless {
        return None;
    }
    value.value.is_finite().then_some(value.value)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
