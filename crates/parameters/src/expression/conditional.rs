// SPDX-License-Identifier: GPL-2.0-only
//! Conditional interval evaluation over the same syntax used by model formulas.
use super::{
    node::{BinaryOperator, Node},
    parser,
};
use oblikovati_foundation::{Dimension, Enclosure, Quantity, UnitsOfMeasure};

#[derive(Clone, Copy)]
pub struct ConditionalValue {
    pub bounds: Enclosure,
    pub dimension: Dimension,
}

/// Evaluate a model formula over interval enclosures using `reference` to resolve names.
pub fn conditional_expression(
    source: &str,
    units: &UnitsOfMeasure,
    mut reference: impl FnMut(&str) -> Result<ConditionalValue, String>,
) -> Result<ConditionalValue, String> {
    let (expr, spans) = parser::compile_unfolded(source, units).map_err(|e| e.to_string())?;
    let mut values = Vec::with_capacity(expr.nodes.len());
    for (index, node) in expr.nodes.iter().enumerate() {
        let value = eval_node(
            source,
            spans[index],
            node,
            &expr.references,
            &values,
            &mut reference,
        )?;
        values.push(value);
    }
    Ok(values[expr.root])
}

fn eval_node(
    source: &str,
    span: Option<(usize, usize)>,
    node: &Node,
    refs: &[String],
    values: &[ConditionalValue],
    reference: &mut impl FnMut(&str) -> Result<ConditionalValue, String>,
) -> Result<ConditionalValue, String> {
    match node {
        Node::Literal(q) => literal(source, span, q.dimension),
        Node::Reference(i) => reference(&refs[*i]),
        Node::Negate(c) => Ok(ConditionalValue {
            bounds: values[*c].bounds.negate(),
            ..values[*c]
        }),
        Node::Binary(op, l, r) => binary(*op, values[*l], values[*r]),
        Node::Call(name, _) => Err(unsupported_call(name)),
    }
}

fn unsupported_call(name: &str) -> String {
    format!("formula function {name:?}: expected an interval-supported operator")
}

fn literal(
    source: &str,
    span: Option<(usize, usize)>,
    dimension: Dimension,
) -> Result<ConditionalValue, String> {
    let (start, end) =
        span.ok_or_else(|| format!("literal in {source:?}: expected an authored source span"))?;
    let text = &source[start..end];
    let (number, suffix) = text.split_at(oblikovati_foundation::numeric_prefix_len(text));
    if number.len() > 128 {
        return Err(format!(
            "literal {text:?}: expected at most 128 numeric characters"
        ));
    }
    let factor = literal_unit_factor(text, suffix.trim())?;
    Ok(ConditionalValue {
        bounds: Enclosure::decimal(number)?.product(Enclosure::decimal(factor)?)?,
        dimension,
    })
}

fn literal_unit_factor(text: &str, suffix: &str) -> Result<&'static str, String> {
    match suffix {
        "" | "cm" => Ok("1"),
        "mm" => Ok("0.1"),
        "m" => Ok("100"),
        _ => Err(format!("literal {text:?}: expected unitless, mm, cm, or m")),
    }
}

fn binary(
    op: BinaryOperator,
    l: ConditionalValue,
    r: ConditionalValue,
) -> Result<ConditionalValue, String> {
    let q = op.apply(
        Quantity::new(1., l.dimension),
        Quantity::new(1., r.dimension),
    );
    let dimension = q.map_err(|e| e.to_string())?.dimension;
    let bounds = match op {
        BinaryOperator::Add => l.bounds.sum(r.bounds),
        BinaryOperator::Subtract => l.bounds.difference(r.bounds),
        BinaryOperator::Multiply => l.bounds.product(r.bounds),
        BinaryOperator::Divide => l.bounds.quotient(r.bounds),
    }?;
    Ok(ConditionalValue { bounds, dimension })
}
