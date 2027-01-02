// SPDX-License-Identifier: GPL-2.0-only
//! Validation, field metadata, and sampling for 2D sketch equation curves.
use super::{
    SketchEquationCoordinateSystem, SketchEquationCurveEvaluation, SketchEquationCurveInput,
    SketchEquationRepresentation,
};
use crate::{
    parameter::ParameterCollection,
    quantity::Dimension,
    sketch::equation_expr::{
        EquationExprStatus, EquationVarSpec, ExpectedEquationUnit, analyze_equation_expr,
        eval_bound_expr, eval_equation_expr,
    },
};

const SAMPLE_STEPS: usize = 64;
const CLOSED_TOLERANCE: f64 = 1.0e-6;
const DEGENERATE_LENGTH_TOLERANCE: f64 = 1.0e-7;

struct EquationFieldSpec {
    var: EquationVarSpec,
    bound_unit: ExpectedEquationUnit,
    field_a: &'static str,
    expected_a: ExpectedEquationUnit,
    field_b: Option<(&'static str, ExpectedEquationUnit)>,
}

/// Validate expressions, units, bounds, and sample a 2D equation curve in working units.
///
/// # Examples
/// ```ignore
/// let input = SketchEquationCurveInput {
///     representation: SketchEquationRepresentation::Explicit,
///     coordinate_system: SketchEquationCoordinateSystem::Cartesian,
///     expr_a: "x".into(),
///     expr_b: None,
///     min_expr: "0".into(),
///     max_expr: "10".into(),
///     offset: [0.0, 0.0],
///     rotation_deg: 0.0,
/// };
/// let eval = evaluate_sketch_equation_curve(&input, &ParameterCollection::new(Default::default()));
/// assert!(eval.can_accept && !eval.samples.is_empty());
/// ```
pub fn evaluate_sketch_equation_curve(
    input: &SketchEquationCurveInput,
    parameters: &ParameterCollection<u64>,
) -> SketchEquationCurveEvaluation {
    let spec = field_spec(input.representation, input.coordinate_system);
    let (status_a, status_b) = analyze_input_expressions(input, &spec, parameters);
    let bounds = valid_bounds(input, spec.bound_unit, parameters);
    let exprs_ok =
        status_a.is_valid() && status_b.as_ref().is_none_or(EquationExprStatus::is_valid);
    let constant_warning = detect_constant_warning(input, &status_a, status_b.as_ref());
    let Some((lo, hi)) = bounds
        .filter(|_| exprs_ok && !is_initial_zero_placeholder(input) && constant_warning.is_none())
    else {
        return failed_evaluation(status_a, status_b, constant_warning);
    };
    finish_sampled_evaluation(input, spec.var, (lo, hi), parameters, (status_a, status_b))
}

fn analyze_input_expressions(
    input: &SketchEquationCurveInput,
    spec: &EquationFieldSpec,
    parameters: &ParameterCollection<u64>,
) -> (EquationExprStatus, Option<EquationExprStatus>) {
    let status_a = analyze_equation_expr(
        spec.field_a,
        &input.expr_a,
        spec.var,
        spec.expected_a,
        parameters,
    );
    let status_b = spec.field_b.map(|(label, exp)| {
        let src = input.expr_b.as_deref().unwrap_or("0");
        analyze_equation_expr(label, src, spec.var, exp, parameters)
    });
    (status_a, status_b)
}

/// The first and the last value of the variable in preferred units; `None` when they give no range.
pub(crate) fn equation_range(
    input: &SketchEquationCurveInput,
    parameters: &ParameterCollection<u64>,
) -> Option<[f64; 2]> {
    let unit = field_spec(input.representation, input.coordinate_system).bound_unit;
    valid_bounds(input, unit, parameters).map(|(low, high)| [low, high])
}

/// The two equations and the two bounds with all their units. An input that is not correct has no
/// such text.
pub(crate) fn equation_texts(
    input: &SketchEquationCurveInput,
    parameters: &ParameterCollection<u64>,
) -> [Option<String>; 4] {
    let spec = field_spec(input.representation, input.coordinate_system);
    let no_variable = EquationVarSpec {
        name: "",
        ..spec.var
    };
    let text =
        |source: &str, variable, expected| text_with_units(source, variable, expected, parameters);
    let second = input.expr_b.as_deref().zip(spec.field_b);
    [
        text(&input.expr_a, spec.var, spec.expected_a),
        second.and_then(|(source, (_, expected))| text(source, spec.var, expected)),
        text(&input.min_expr, no_variable, spec.bound_unit),
        text(&input.max_expr, no_variable, spec.bound_unit),
    ]
}

fn text_with_units(
    source: &str,
    variable: EquationVarSpec,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> Option<String> {
    literal_with_unit(source, expected, parameters).or_else(|| {
        match analyze_equation_expr("", source, variable, expected, parameters) {
            EquationExprStatus::Valid { with_units, .. } => Some(with_units),
            _ => None,
        }
    })
}

/// Give each plain number its unit, thus the editor of the curve shows it. An expression stays as
/// the user typed it.
pub(crate) fn name_literal_units(
    input: &mut SketchEquationCurveInput,
    parameters: &ParameterCollection<u64>,
) {
    let spec = field_spec(input.representation, input.coordinate_system);
    let name = |source: &mut String, expected| {
        if let Some(text) = literal_with_unit(source, expected, parameters) {
            *source = text;
        }
    };
    name(&mut input.expr_a, spec.expected_a);
    if let Some((source, (_, expected))) = input.expr_b.as_mut().zip(spec.field_b) {
        name(source, expected);
    }
    name(&mut input.min_expr, spec.bound_unit);
    name(&mut input.max_expr, spec.bound_unit);
}

fn literal_with_unit(
    source: &str,
    expected: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> Option<String> {
    let number = source.trim();
    number.parse::<f64>().ok()?;
    let units = parameters.units();
    let unit = match expected {
        ExpectedEquationUnit::Length => units.preferred_name(Dimension::Length),
        ExpectedEquationUnit::Angle => units.preferred_name(Dimension::Angle),
        ExpectedEquationUnit::Dimensionless => "ul",
    };
    Some(format!("{number} {unit}"))
}

fn valid_bounds(
    input: &SketchEquationCurveInput,
    bound_unit: ExpectedEquationUnit,
    parameters: &ParameterCollection<u64>,
) -> Option<(f64, f64)> {
    let lo = eval_bound_expr(&input.min_expr, bound_unit, parameters).ok()?;
    let hi = eval_bound_expr(&input.max_expr, bound_unit, parameters).ok()?;
    (hi - lo > crate::tolerances::PARAMETRIC_TOL).then_some((lo, hi))
}

fn finish_sampled_evaluation(
    input: &SketchEquationCurveInput,
    var: EquationVarSpec,
    bounds: (f64, f64),
    parameters: &ParameterCollection<u64>,
    statuses: (EquationExprStatus, Option<EquationExprStatus>),
) -> SketchEquationCurveEvaluation {
    let (status_a, status_b) = statuses;
    let Ok(samples) = sample_points(input, var, bounds, parameters) else {
        return failed_evaluation(status_a, status_b, None);
    };
    if polyline_length(&samples) <= DEGENERATE_LENGTH_TOLERANCE {
        let msg = Some("Expression evaluates to a single point.".to_owned());
        return failed_evaluation(status_a, status_b, msg);
    }
    accepted_evaluation(status_a, status_b, samples)
}

fn accepted_evaluation(
    status_a: EquationExprStatus,
    status_b: Option<EquationExprStatus>,
    samples: Vec<[f64; 2]>,
) -> SketchEquationCurveEvaluation {
    let closed = is_closed_polyline(&samples);
    SketchEquationCurveEvaluation {
        status_a,
        status_b,
        constant_warning: None,
        samples,
        closed,
        can_accept: true,
    }
}

fn is_closed_polyline(samples: &[[f64; 2]]) -> bool {
    samples
        .first()
        .zip(samples.last())
        .is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) <= CLOSED_TOLERANCE)
}

fn failed_evaluation(
    status_a: EquationExprStatus,
    status_b: Option<EquationExprStatus>,
    constant_warning: Option<String>,
) -> SketchEquationCurveEvaluation {
    SketchEquationCurveEvaluation {
        status_a,
        status_b,
        constant_warning,
        samples: Vec::new(),
        closed: false,
        can_accept: false,
    }
}

fn field_spec(
    repr: SketchEquationRepresentation,
    coords: SketchEquationCoordinateSystem,
) -> EquationFieldSpec {
    match (repr, coords) {
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Cartesian) => {
            parametric_cartesian_spec()
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => {
            explicit_cartesian_spec()
        }
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Polar) => {
            parametric_polar_spec()
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
            explicit_polar_spec()
        }
    }
}

fn parametric_cartesian_spec() -> EquationFieldSpec {
    EquationFieldSpec {
        var: EquationVarSpec {
            name: "t",
            unit: ExpectedEquationUnit::Dimensionless,
        },
        bound_unit: ExpectedEquationUnit::Dimensionless,
        field_a: "x(t)",
        expected_a: ExpectedEquationUnit::Length,
        field_b: Some(("y(t)", ExpectedEquationUnit::Length)),
    }
}

fn explicit_cartesian_spec() -> EquationFieldSpec {
    EquationFieldSpec {
        var: EquationVarSpec {
            name: "x",
            unit: ExpectedEquationUnit::Length,
        },
        bound_unit: ExpectedEquationUnit::Length,
        field_a: "y(x)",
        expected_a: ExpectedEquationUnit::Length,
        field_b: None,
    }
}

fn parametric_polar_spec() -> EquationFieldSpec {
    EquationFieldSpec {
        var: EquationVarSpec {
            name: "t",
            unit: ExpectedEquationUnit::Dimensionless,
        },
        bound_unit: ExpectedEquationUnit::Dimensionless,
        field_a: "r(t)",
        expected_a: ExpectedEquationUnit::Length,
        field_b: Some(("a(t)", ExpectedEquationUnit::Angle)),
    }
}

fn explicit_polar_spec() -> EquationFieldSpec {
    EquationFieldSpec {
        var: EquationVarSpec {
            name: "a",
            unit: ExpectedEquationUnit::Angle,
        },
        bound_unit: ExpectedEquationUnit::Angle,
        field_a: "r(a)",
        expected_a: ExpectedEquationUnit::Length,
        field_b: None,
    }
}

fn is_initial_zero_placeholder(input: &SketchEquationCurveInput) -> bool {
    let a_zero = input.expr_a.trim() == "0";
    match input.representation {
        SketchEquationRepresentation::Explicit => a_zero,
        SketchEquationRepresentation::Parametric => {
            a_zero && input.expr_b.as_deref().map(str::trim) == Some("0")
        }
    }
}

fn detect_constant_warning(
    input: &SketchEquationCurveInput,
    status_a: &EquationExprStatus,
    status_b: Option<&EquationExprStatus>,
) -> Option<String> {
    if input.representation != SketchEquationRepresentation::Parametric {
        return None;
    }
    let (Some(a_varies), Some(b_varies)) =
        (depends_on_var(status_a), status_b.and_then(depends_on_var))
    else {
        return None;
    };
    (!a_varies && !b_varies && !is_initial_zero_placeholder(input))
        .then(|| "Expression must vary over the parameter range.".to_owned())
}

fn depends_on_var(status: &EquationExprStatus) -> Option<bool> {
    match status {
        EquationExprStatus::Valid { depends_on_var, .. } => Some(*depends_on_var),
        _ => None,
    }
}

fn sample_points(
    input: &SketchEquationCurveInput,
    var: EquationVarSpec,
    (lo, hi): (f64, f64),
    parameters: &ParameterCollection<u64>,
) -> Result<Vec<[f64; 2]>, String> {
    let rot = input.rotation_deg.to_radians().sin_cos();
    let mut out = Vec::with_capacity(SAMPLE_STEPS + 1);
    for step in 0..=SAMPLE_STEPS {
        let param = lo + (hi - lo) * (step as f64 / SAMPLE_STEPS as f64);
        let pref = eval_preferred_point(input, var, param, parameters)?;
        out.push(transform_sample(pref, input.offset, rot, parameters)?);
    }
    Ok(out)
}

fn eval_preferred_point(
    input: &SketchEquationCurveInput,
    var: EquationVarSpec,
    param: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<(f64, f64), String> {
    let first = eval_equation_expr(&input.expr_a, var, param, parameters)?;
    let second = input.expr_b.as_deref().unwrap_or("0");
    let repr = input.representation;
    match input.coordinate_system {
        SketchEquationCoordinateSystem::Cartesian => {
            eval_cartesian_point(repr, first, second, var, param, parameters)
        }
        SketchEquationCoordinateSystem::Polar => {
            eval_polar_point(repr, first, second, var, param, parameters)
        }
    }
}

fn eval_cartesian_point(
    repr: SketchEquationRepresentation,
    first: f64,
    second_src: &str,
    var: EquationVarSpec,
    param: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<(f64, f64), String> {
    match repr {
        SketchEquationRepresentation::Parametric => Ok((
            first,
            eval_equation_expr(second_src, var, param, parameters)?,
        )),
        SketchEquationRepresentation::Explicit => Ok((param, first)),
    }
}

fn eval_polar_point(
    repr: SketchEquationRepresentation,
    radius: f64,
    second_src: &str,
    var: EquationVarSpec,
    param: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<(f64, f64), String> {
    let angle_deg = match repr {
        SketchEquationRepresentation::Parametric => {
            eval_equation_expr(second_src, var, param, parameters)?
        }
        SketchEquationRepresentation::Explicit => param,
    };
    let rad = angle_deg.to_radians();
    Ok((radius * rad.cos(), radius * rad.sin()))
}

fn transform_sample(
    pref: (f64, f64),
    offset: [f64; 2],
    (sin_r, cos_r): (f64, f64),
    parameters: &ParameterCollection<u64>,
) -> Result<[f64; 2], String> {
    let units = parameters.units();
    let x_work = units.from_preferred(pref.0, Dimension::Length).value;
    let y_work = units.from_preferred(pref.1, Dimension::Length).value;
    let rx = x_work * cos_r - y_work * sin_r + offset[0];
    let ry = x_work * sin_r + y_work * cos_r + offset[1];
    if !rx.is_finite() || !ry.is_finite() {
        return Err("non-finite curve sample".to_owned());
    }
    Ok([rx, ry])
}

fn polyline_length(samples: &[[f64; 2]]) -> f64 {
    samples
        .windows(2)
        .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
        .sum()
}
