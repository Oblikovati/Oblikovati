// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional checker, evaluator, and unit formatter for 2D Sketch Equation Curves.
#[path = "equation_expr_parse.rs"]
mod parse;

use crate::{parameter::ParameterCollection, quantity::Dimension};
use parse::{ExplicitUnit, ExprNode, parse_expr};

/// Expected physical dimension for an equation curve expression or bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpectedEquationUnit {
    Length,
    Angle,
    Dimensionless,
}

impl ExpectedEquationUnit {
    /// Human-readable unit category name for diagnostics.
    pub fn label(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Angle => "angle",
            Self::Dimensionless => "unitless",
        }
    }

    fn powers(self) -> (i8, i8) {
        match self {
            Self::Length => (1, 0),
            Self::Angle => (0, 1),
            Self::Dimensionless => (0, 0),
        }
    }
}

/// Validation outcome for a single equation expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EquationExprStatus {
    Valid {
        depends_on_var: bool,
        with_units: String,
    },
    SyntaxError(String),
    UnitError {
        field: String,
        expected: ExpectedEquationUnit,
        message: String,
    },
}

impl EquationExprStatus {
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Valid { .. })
    }

    pub fn is_syntax_error(&self) -> bool {
        matches!(self, Self::SyntaxError(_))
    }

    pub fn unit_error_message(&self) -> Option<&str> {
        match self {
            Self::UnitError { message, .. } => Some(message.as_str()),
            _ => None,
        }
    }
}

/// Variable binding specification for evaluating an equation expression.
#[derive(Clone, Copy, Debug)]
pub struct EquationVarSpec {
    pub name: &'static str,
    pub unit: ExpectedEquationUnit,
}

/// Parse, validate units, and format an equation expression with implicit units shown.
pub fn analyze_equation_expr(
    field: &str,
    src: &str,
    var: EquationVarSpec,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> EquationExprStatus {
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return EquationExprStatus::SyntaxError("empty expression".to_owned());
    }
    let ast = match parse_expr(trimmed) {
        Ok(ast) => ast,
        Err(err) => return EquationExprStatus::SyntaxError(err),
    };
    let len_unit = parameters.units().preferred_name(Dimension::Length);
    let ang_unit = parameters.units().preferred_name(Dimension::Angle);
    let mut check = match check_node(&ast, var, parameters) {
        Ok(c) => c,
        Err(err) => return EquationExprStatus::SyntaxError(err),
    };
    let target = expected.powers();
    // Apply Inventor's implicit denominator length rule: e.g. `x*x / 1` -> `x * x / 1 mm`.
    if check.powers != target
        && let Some(rewritten) = try_implicit_div_unit(&ast, check.powers, target, len_unit)
    {
        return EquationExprStatus::Valid {
            depends_on_var: check.depends_on_var,
            with_units: rewritten,
        };
    }
    // Dimensionless expressions (e.g. `5`, `t`, `90*t`) adopt the expected output unit.
    if check.powers == (0, 0) && target != (0, 0) {
        let with_units = format_with_implicit_unit(&ast, expected, len_unit, ang_unit);
        return EquationExprStatus::Valid {
            depends_on_var: check.depends_on_var,
            with_units,
        };
    }
    if check.powers != target {
        return EquationExprStatus::UnitError {
            field: field.to_owned(),
            expected,
            message: format!(
                "{field} contains unit errors. Expected units are {}.",
                expected.label()
            ),
        };
    }
    check.formatted = format_node(&ast, len_unit, ang_unit);
    EquationExprStatus::Valid {
        depends_on_var: check.depends_on_var,
        with_units: check.formatted,
    }
}

/// Evaluate a validated equation expression at `var_value` (in preferred units: `mm`, `deg`, or `ul`).
/// Returns the value in preferred output units (`mm` for Length, `deg` for Angle, `ul` for Dimensionless).
pub fn eval_equation_expr(
    src: &str,
    var: EquationVarSpec,
    var_value: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, String> {
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return Err("empty expression".to_owned());
    }
    let ast = parse_expr(trimmed)?;
    let len_unit = parameters.units().preferred_name(Dimension::Length);
    let value = eval_node(&ast, var, var_value, parameters, len_unit)?;
    if !value.is_finite() {
        return Err(format!("non-finite result evaluating {src:?}"));
    }
    Ok(value)
}

/// Parse a scalar bound expression (no independent variable) in the expected unit.
pub fn eval_bound_expr(
    src: &str,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, String> {
    let spec = EquationVarSpec {
        name: "",
        unit: ExpectedEquationUnit::Dimensionless,
    };
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return Err("empty bound".to_owned());
    }
    let ast = parse_expr(trimmed)?;
    let check = check_node(&ast, spec, parameters)?;
    if check.powers != (0, 0) && check.powers != expected.powers() {
        return Err(format!(
            "bound {src:?}: expected {} units",
            expected.label()
        ));
    }
    let len_unit = parameters.units().preferred_name(Dimension::Length);
    let value = eval_node(&ast, spec, 0.0, parameters, len_unit)?;
    if !value.is_finite() {
        return Err(format!("non-finite bound {src:?}"));
    }
    Ok(value)
}

/// Format a bound value with its unit suffix for display (e.g. `0 ul`, `0 deg`, `360 deg`).
pub fn format_bound_with_unit(
    src: &str,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> String {
    let trimmed = src.trim();
    let suffix = match expected {
        ExpectedEquationUnit::Length => parameters.units().preferred_name(Dimension::Length),
        ExpectedEquationUnit::Angle => parameters.units().preferred_name(Dimension::Angle),
        ExpectedEquationUnit::Dimensionless => "ul",
    };
    if trimmed.ends_with(suffix) {
        return trimmed.to_owned();
    }
    format!("{trimmed} {suffix}")
}

struct CheckInfo {
    powers: (i8, i8),
    depends_on_var: bool,
    formatted: String,
}

fn check_node(
    node: &ExprNode,
    var: EquationVarSpec,
    parameters: &ParameterCollection<u64>,
) -> Result<CheckInfo, String> {
    match node {
        ExprNode::Number { raw, unit, .. } => Ok(CheckInfo {
            powers: unit.map_or((0, 0), ExplicitUnit::powers),
            depends_on_var: false,
            formatted: raw.clone(),
        }),
        ExprNode::Var(name) => {
            if !var.name.is_empty() && name.eq_ignore_ascii_case(var.name) {
                return Ok(CheckInfo {
                    powers: var.unit.powers(),
                    depends_on_var: true,
                    formatted: name.clone(),
                });
            }
            if name.eq_ignore_ascii_case("pi") || name.eq_ignore_ascii_case("e") {
                return Ok(CheckInfo {
                    powers: (0, 0),
                    depends_on_var: false,
                    formatted: name.clone(),
                });
            }
            if let Some(id) = parameters.find(name)
                && let Ok(qty) = parameters.model_value(id)
            {
                let powers = match qty.dimension {
                    Dimension::Length => (1, 0),
                    Dimension::Angle => (0, 1),
                    _ => (0, 0),
                };
                return Ok(CheckInfo {
                    powers,
                    depends_on_var: false,
                    formatted: name.clone(),
                });
            }
            Err(format!("unknown identifier {name:?}"))
        }
        ExprNode::Unary { rhs, .. } => check_node(rhs, var, parameters),
        ExprNode::Binary { op, lhs, rhs } => {
            let l = check_node(lhs, var, parameters)?;
            let r = check_node(rhs, var, parameters)?;
            let powers = match *op {
                '*' => (l.powers.0 + r.powers.0, l.powers.1 + r.powers.1),
                '/' => (l.powers.0 - r.powers.0, l.powers.1 - r.powers.1),
                '+' | '-' => {
                    if l.powers == r.powers {
                        l.powers
                    } else if l.powers == (0, 0) {
                        r.powers
                    } else if r.powers == (0, 0) {
                        l.powers
                    } else {
                        // Unit mismatch in addition/subtraction -> force non-matching powers.
                        (99, 99)
                    }
                }
                '^' => {
                    if let ExprNode::Number { value, .. } = rhs.as_ref() {
                        let exp = value.round() as i8;
                        (
                            l.powers.0.saturating_mul(exp),
                            l.powers.1.saturating_mul(exp),
                        )
                    } else {
                        l.powers
                    }
                }
                _ => (0, 0),
            };
            Ok(CheckInfo {
                powers,
                depends_on_var: l.depends_on_var || r.depends_on_var,
                formatted: String::new(),
            })
        }
        ExprNode::Call { name, arg } => {
            let a = check_node(arg, var, parameters)?;
            let powers = match name.as_str() {
                "abs" => a.powers,
                "sqrt" => (a.powers.0 / 2, a.powers.1 / 2),
                "asin" | "acos" | "atan" => (0, 1),
                _ => (0, 0),
            };
            Ok(CheckInfo {
                powers,
                depends_on_var: a.depends_on_var,
                formatted: String::new(),
            })
        }
    }
}

fn try_implicit_div_unit(
    ast: &ExprNode,
    actual: (i8, i8),
    target: (i8, i8),
    len_unit: &str,
) -> Option<String> {
    if actual == (target.0 + 1, target.1)
        && let ExprNode::Binary { op: '/', lhs, rhs } = ast
        && let ExprNode::Number {
            raw, unit: None, ..
        } = rhs.as_ref()
    {
        let left_str = format_node(lhs, len_unit, "deg");
        return Some(format!("{left_str} / {raw} {len_unit}"));
    }
    None
}

fn format_with_implicit_unit(
    ast: &ExprNode,
    expected: ExpectedEquationUnit,
    len_unit: &str,
    ang_unit: &str,
) -> String {
    let unit = match expected {
        ExpectedEquationUnit::Length => len_unit,
        ExpectedEquationUnit::Angle => ang_unit,
        ExpectedEquationUnit::Dimensionless => "ul",
    };
    match ast {
        ExprNode::Number {
            raw, unit: None, ..
        } => format!("{raw} {unit}"),
        ExprNode::Var(name) => format!("1 {unit} * {name}"),
        ExprNode::Binary { op: '*', lhs, rhs } => {
            if let ExprNode::Number {
                raw, unit: None, ..
            } = lhs.as_ref()
            {
                let r = format_node(rhs, len_unit, ang_unit);
                return format!("{raw} {unit} * {r}");
            }
            let base = format_node(ast, len_unit, ang_unit);
            format!("{base} * 1 {unit}")
        }
        _ => {
            let base = format_node(ast, len_unit, ang_unit);
            format!("{base} {unit}")
        }
    }
}

fn format_node(node: &ExprNode, len_unit: &str, ang_unit: &str) -> String {
    match node {
        ExprNode::Number { raw, unit, .. } => match unit {
            Some(u) => format!("{raw} {}", u.suffix()),
            None => raw.clone(),
        },
        ExprNode::Var(name) => name.clone(),
        ExprNode::Unary { op, rhs } => format!("{op}{}", format_node(rhs, len_unit, ang_unit)),
        ExprNode::Binary { op, lhs, rhs } => format!(
            "{} {op} {}",
            format_node(lhs, len_unit, ang_unit),
            format_node(rhs, len_unit, ang_unit)
        ),
        ExprNode::Call { name, arg } => format!("{name}({})", format_node(arg, len_unit, ang_unit)),
    }
}

fn eval_node(
    node: &ExprNode,
    var: EquationVarSpec,
    var_value: f64,
    parameters: &ParameterCollection<u64>,
    len_unit: &str,
) -> Result<f64, String> {
    match node {
        ExprNode::Number { value, unit, .. } => {
            Ok(unit.map_or(*value, |u| u.to_preferred(*value, len_unit)))
        }
        ExprNode::Var(name) => {
            if !var.name.is_empty() && name.eq_ignore_ascii_case(var.name) {
                return Ok(var_value);
            }
            if name.eq_ignore_ascii_case("pi") {
                return Ok(std::f64::consts::PI);
            }
            if name.eq_ignore_ascii_case("e") {
                return Ok(std::f64::consts::E);
            }
            if let Some(id) = parameters.find(name)
                && let Ok(qty) = parameters.model_value(id)
            {
                return Ok(parameters.units().to_preferred(qty));
            }
            Err(format!("unknown identifier {name:?}"))
        }
        ExprNode::Unary { op, rhs } => {
            let v = eval_node(rhs, var, var_value, parameters, len_unit)?;
            Ok(if *op == '-' { -v } else { v })
        }
        ExprNode::Binary { op, lhs, rhs } => {
            let l = eval_node(lhs, var, var_value, parameters, len_unit)?;
            let r = eval_node(rhs, var, var_value, parameters, len_unit)?;
            match *op {
                '+' => Ok(l + r),
                '-' => Ok(l - r),
                '*' => Ok(l * r),
                '/' => {
                    if r.abs() < 1e-15 {
                        Err("division by zero".to_owned())
                    } else {
                        Ok(l / r)
                    }
                }
                '^' => Ok(l.powf(r)),
                _ => Err(format!("unknown operator {op}")),
            }
        }
        ExprNode::Call { name, arg } => {
            let v = eval_node(arg, var, var_value, parameters, len_unit)?;
            match name.as_str() {
                "sin" => Ok(v.to_radians().sin()),
                "cos" => Ok(v.to_radians().cos()),
                "tan" => Ok(v.to_radians().tan()),
                "asin" => Ok(v.asin().to_degrees()),
                "acos" => Ok(v.acos().to_degrees()),
                "atan" => Ok(v.atan().to_degrees()),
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
