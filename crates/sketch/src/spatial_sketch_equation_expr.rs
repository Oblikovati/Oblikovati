// SPDX-License-Identifier: GPL-2.0-only
//! Scalar expression evaluator for 3D Sketch Equation Curve parameters.

use crate::sketch::equation_expr::parse::{ExprNode, parse_expr};

/// Evaluate a scalar parametric expression of `t`.
/// Supports `+`, `-`, `*`, `/`, `^`, unary `+/-`, parentheses, `t`, `pi`, `e`, and trig/math funcs.
pub fn eval_parametric_expr(expr: &str, t: f64) -> Result<f64, String> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Err("empty expression".to_owned());
    }
    let ast = parse_expr(trimmed)?;
    let value = eval_node(&ast, t)?;
    if !value.is_finite() {
        return Err(format!("non-finite result evaluating {expr:?} at t={t}"));
    }
    Ok(value)
}

fn eval_node(node: &ExprNode, t: f64) -> Result<f64, String> {
    match node {
        ExprNode::Number { value, .. } => Ok(*value),
        ExprNode::Var(name) => match name.to_ascii_lowercase().as_str() {
            "t" => Ok(t),
            "pi" => Ok(std::f64::consts::PI),
            "e" => Ok(std::f64::consts::E),
            other => Err(format!("unknown variable {other:?}")),
        },
        ExprNode::Unary { op, rhs } => {
            let v = eval_node(rhs, t)?;
            Ok(if *op == '-' { -v } else { v })
        }
        ExprNode::Binary { op, lhs, rhs } => {
            let l = eval_node(lhs, t)?;
            let r = eval_node(rhs, t)?;
            match op {
                '+' => Ok(l + r),
                '-' => Ok(l - r),
                '*' => Ok(l * r),
                '/' => {
                    if r.abs() < crate::tolerances::SINGULARITY_TOL {
                        return Err("division by zero".to_owned());
                    }
                    Ok(l / r)
                }
                '^' => Ok(l.powf(r)),
                _ => Err(format!("unknown operator {op:?}")),
            }
        }
        ExprNode::Call { name, arg } => {
            let v = eval_node(arg, t)?;
            match name.as_str() {
                "sin" => Ok(v.sin()),
                "cos" => Ok(v.cos()),
                "tan" => Ok(v.tan()),
                "asin" => Ok(v.asin()),
                "acos" => Ok(v.acos()),
                "atan" => Ok(v.atan()),
                "sinh" => Ok(v.sinh()),
                "cosh" => Ok(v.cosh()),
                "tanh" => Ok(v.tanh()),
                "sqrt" => Ok(v.sqrt()),
                "abs" => Ok(v.abs()),
                "exp" => Ok(v.exp()),
                "ln" => Ok(v.ln()),
                "log" => Ok(v.log10()),
                _ => Err(format!("unknown function {name:?}")),
            }
        }
    }
}
