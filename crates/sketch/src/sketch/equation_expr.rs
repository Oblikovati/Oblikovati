// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional checker, evaluator, and unit formatter for 2D Sketch Equation Curves.
#[path = "equation_expr_parse.rs"]
pub(crate) mod parse;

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
    /// Return whether the equation expression parsed and type-checked cleanly.
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Valid { .. })
    }

    /// Return the unit mismatch diagnostic message when status is `UnitError`.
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
    match check_node(&ast, var, parameters) {
        Ok(check) => resolve_analyzed_units(field, &ast, check, expected, parameters),
        Err(err) => EquationExprStatus::SyntaxError(err),
    }
}

fn resolve_analyzed_units(
    field: &str,
    ast: &ExprNode,
    check: CheckInfo,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> EquationExprStatus {
    let units = parameters.units();
    let len = units.preferred_name(Dimension::Length);
    let ang = units.preferred_name(Dimension::Angle);
    if let Some(with_units) = implicit_unit_rewrite(ast, check.powers, expected, len, ang) {
        return valid_status(check.depends_on_var, with_units);
    }
    if check.powers != expected.powers() {
        return unit_error_status(field, expected);
    }
    valid_status(check.depends_on_var, format_node(ast))
}

fn valid_status(depends_on_var: bool, with_units: String) -> EquationExprStatus {
    EquationExprStatus::Valid {
        depends_on_var,
        with_units,
    }
}

fn unit_error_status(field: &str, expected: ExpectedEquationUnit) -> EquationExprStatus {
    EquationExprStatus::UnitError {
        field: field.to_owned(),
        expected,
        message: format!(
            "{field} contains unit errors. Expected units are {}.",
            expected.label()
        ),
    }
}

fn implicit_unit_rewrite(
    ast: &ExprNode,
    actual: (i8, i8),
    expected: ExpectedEquationUnit,
    len_unit: &str,
    ang_unit: &str,
) -> Option<String> {
    let target = expected.powers();
    // Apply Inventor's implicit denominator length rule: e.g. `x*x / 1` -> `x * x / 1 mm`.
    if actual != target
        && let Some(rewritten) = try_implicit_div_unit(ast, actual, target, len_unit)
    {
        return Some(rewritten);
    }
    // Dimensionless expressions (e.g. `5`, `t`, `90*t`) adopt the expected output unit.
    (actual == (0, 0) && target != (0, 0))
        .then(|| format_with_implicit_unit(ast, expected, len_unit, ang_unit))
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
    let ast = parse_nonempty_expr(src, "empty bound")?;
    let spec = EquationVarSpec {
        name: "",
        unit: ExpectedEquationUnit::Dimensionless,
    };
    check_bound_units(src, &ast, spec, expected, parameters)?;
    let len_unit = parameters.units().preferred_name(Dimension::Length);
    let value = eval_node(&ast, spec, 0.0, parameters, len_unit)?;
    value
        .is_finite()
        .then_some(value)
        .ok_or_else(|| format!("non-finite bound {src:?}"))
}

fn parse_nonempty_expr(src: &str, empty_msg: &str) -> Result<ExprNode, String> {
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return Err(empty_msg.to_owned());
    }
    parse_expr(trimmed)
}

fn check_bound_units(
    src: &str,
    ast: &ExprNode,
    spec: EquationVarSpec,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> Result<(), String> {
    let check = check_node(ast, spec, parameters)?;
    if check.powers != (0, 0) && check.powers != expected.powers() {
        return Err(format!(
            "bound {src:?}: expected {} units",
            expected.label()
        ));
    }
    Ok(())
}

struct CheckInfo {
    powers: (i8, i8),
    depends_on_var: bool,
}

fn check_node(
    node: &ExprNode,
    var: EquationVarSpec,
    parameters: &ParameterCollection<u64>,
) -> Result<CheckInfo, String> {
    match node {
        ExprNode::Number { unit, .. } => Ok(CheckInfo {
            powers: unit.map_or((0, 0), ExplicitUnit::powers),
            depends_on_var: false,
        }),
        ExprNode::Var(name) => check_var_node(name, var, parameters),
        ExprNode::Unary { rhs, .. } => check_node(rhs, var, parameters),
        ExprNode::Binary { op, lhs, rhs } => check_binary_node(*op, lhs, rhs, var, parameters),
        ExprNode::Call { name, arg } => check_call_node(name, arg, var, parameters),
    }
}

fn check_var_node(
    name: &str,
    var: EquationVarSpec,
    parameters: &ParameterCollection<u64>,
) -> Result<CheckInfo, String> {
    if !var.name.is_empty() && name.eq_ignore_ascii_case(var.name) {
        return Ok(CheckInfo {
            powers: var.unit.powers(),
            depends_on_var: true,
        });
    }
    let powers = match builtin_constant(name) {
        Some(_) => (0, 0),
        None => parameter_unit_powers(name, parameters)?,
    };
    Ok(CheckInfo {
        powers,
        depends_on_var: false,
    })
}

fn parameter_unit_powers(
    name: &str,
    parameters: &ParameterCollection<u64>,
) -> Result<(i8, i8), String> {
    let id = parameters
        .find(name)
        .ok_or_else(|| format!("unknown identifier {name:?}"))?;
    let qty = super::nominal_size(parameters, id)
        .map_err(|_| format!("unknown identifier {name:?}"))?;
    Ok(match qty.dimension {
        Dimension::Length => (1, 0),
        Dimension::Angle => (0, 1),
        _ => (0, 0),
    })
}

fn check_binary_node(
    op: char,
    lhs: &ExprNode,
    rhs: &ExprNode,
    var: EquationVarSpec,
    parameters: &ParameterCollection<u64>,
) -> Result<CheckInfo, String> {
    let (l, r) = (
        check_node(lhs, var, parameters)?,
        check_node(rhs, var, parameters)?,
    );
    let powers = binary_powers(op, l.powers, r.powers, rhs);
    Ok(CheckInfo {
        powers,
        depends_on_var: l.depends_on_var || r.depends_on_var,
    })
}

fn binary_powers(op: char, l: (i8, i8), r: (i8, i8), rhs: &ExprNode) -> (i8, i8) {
    match op {
        '*' => (l.0 + r.0, l.1 + r.1),
        '/' => (l.0 - r.0, l.1 - r.1),
        '+' | '-' => add_powers(l, r),
        '^' => pow_powers(l, rhs),
        _ => (0, 0),
    }
}

fn add_powers(l: (i8, i8), r: (i8, i8)) -> (i8, i8) {
    if l == r || r == (0, 0) {
        l
    } else if l == (0, 0) {
        r
    } else {
        // Unit mismatch in addition/subtraction -> force non-matching powers.
        (99, 99)
    }
}

fn pow_powers(base: (i8, i8), rhs: &ExprNode) -> (i8, i8) {
    if let ExprNode::Number { value, .. } = rhs {
        let exp = value.round() as i8;
        (base.0.saturating_mul(exp), base.1.saturating_mul(exp))
    } else {
        base
    }
}

fn check_call_node(
    name: &str,
    arg: &ExprNode,
    var: EquationVarSpec,
    parameters: &ParameterCollection<u64>,
) -> Result<CheckInfo, String> {
    let a = check_node(arg, var, parameters)?;
    let powers = match name {
        "abs" => a.powers,
        "sqrt" => (a.powers.0 / 2, a.powers.1 / 2),
        "asin" | "acos" | "atan" => (0, 1),
        _ => (0, 0),
    };
    Ok(CheckInfo {
        powers,
        depends_on_var: a.depends_on_var,
    })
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
        let left_str = format_node(lhs);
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
        ExprNode::Binary { op: '*', lhs, rhs } => format_mul_with_unit(ast, lhs, rhs, unit),
        _ => format!("{} {unit}", format_node(ast)),
    }
}

fn format_mul_with_unit(ast: &ExprNode, lhs: &ExprNode, rhs: &ExprNode, unit: &str) -> String {
    if let ExprNode::Number {
        raw, unit: None, ..
    } = lhs
    {
        return format!("{raw} {unit} * {}", format_node(rhs));
    }
    format!("{} * 1 {unit}", format_node(ast))
}

fn format_node(node: &ExprNode) -> String {
    match node {
        ExprNode::Number { raw, unit, .. } => match unit {
            Some(u) => format!("{raw} {}", u.suffix()),
            None => raw.clone(),
        },
        ExprNode::Var(name) => name.clone(),
        ExprNode::Unary { op, rhs } => format!("{op}{}", format_node(rhs)),
        ExprNode::Binary { op, lhs, rhs } => {
            format!("{} {op} {}", format_node(lhs), format_node(rhs))
        }
        ExprNode::Call { name, arg } => format!("{name}({})", format_node(arg)),
    }
}

fn eval_node(
    node: &ExprNode,
    var: EquationVarSpec,
    var_value: f64,
    parameters: &ParameterCollection<u64>,
    len_unit: &str,
) -> Result<f64, String> {
    let eval = |n| eval_node(n, var, var_value, parameters, len_unit);
    match node {
        ExprNode::Number { value, unit, .. } => {
            Ok(unit.map_or(*value, |u| u.to_preferred(*value, len_unit)))
        }
        ExprNode::Var(name) => eval_var(name, var, var_value, parameters),
        ExprNode::Unary { op, rhs } => Ok(if *op == '-' { -eval(rhs)? } else { eval(rhs)? }),
        ExprNode::Binary { op, lhs, rhs } => eval_binary(*op, eval(lhs)?, eval(rhs)?),
        ExprNode::Call { name, arg } => eval_call(name, eval(arg)?),
    }
}

fn eval_var(
    name: &str,
    var: EquationVarSpec,
    var_value: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, String> {
    if !var.name.is_empty() && name.eq_ignore_ascii_case(var.name) {
        return Ok(var_value);
    }
    if let Some(constant) = builtin_constant(name) {
        return Ok(constant);
    }
    parameters
        .find(name)
        .and_then(|id| super::nominal_size(parameters, id).ok())
        .map(|qty| parameters.units().to_preferred(qty))
        .ok_or_else(|| format!("unknown identifier {name:?}"))
}

fn builtin_constant(name: &str) -> Option<f64> {
    if name.eq_ignore_ascii_case("pi") {
        Some(std::f64::consts::PI)
    } else if name.eq_ignore_ascii_case("e") {
        Some(std::f64::consts::E)
    } else {
        None
    }
}

fn eval_binary(op: char, l: f64, r: f64) -> Result<f64, String> {
    match op {
        '+' => Ok(l + r),
        '-' => Ok(l - r),
        '*' => Ok(l * r),
        '/' if r.abs() < crate::tolerances::SINGULARITY_TOL => Err("division by zero".to_owned()),
        '/' => Ok(l / r),
        '^' => Ok(l.powf(r)),
        _ => Err(format!("unknown operator {op}")),
    }
}

fn eval_call(name: &str, v: f64) -> Result<f64, String> {
    if let Some(trig) = eval_trig_call(name, v) {
        return Ok(trig);
    }
    match name {
        "sqrt" => Ok(v.sqrt()),
        "abs" => Ok(v.abs()),
        "exp" => Ok(v.exp()),
        "ln" => Ok(v.ln()),
        "log" => Ok(v.log10()),
        _ => Err(format!("unknown function {name:?}")),
    }
}

fn eval_trig_call(name: &str, v: f64) -> Option<f64> {
    Some(match name {
        "sin" => v.to_radians().sin(),
        "cos" => v.to_radians().cos(),
        "tan" => v.to_radians().tan(),
        "asin" => v.asin().to_degrees(),
        "acos" => v.acos().to_degrees(),
        "atan" => v.atan().to_degrees(),
        "sinh" => v.sinh(),
        "cosh" => v.cosh(),
        "tanh" => v.tanh(),
        _ => return None,
    })
}
