// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Equation Curve model, sampling, validation, and recipe serialization.
use super::equation_expr::{
    EquationExprStatus, EquationVarSpec, ExpectedEquationUnit, analyze_equation_expr,
    eval_bound_expr, eval_equation_expr,
};
use super::{Sketch2D, SketchEntityId, SketchError, SketchRecipe};
use crate::{parameter::ParameterCollection, quantity::Dimension};
use oblikovati_api::types::SketchEntityKind;
use std::borrow::Cow;

/// Entity kind tag for 2D sketch equation curves.
pub const SKETCH_ENTITY_EQUATION_CURVE: SketchEntityKind =
    SketchEntityKind(Cow::Borrowed("equationCurve"));

/// Schema version introducing 2D equation curves.
pub const EQUATION_CURVE_RECIPE_VERSION: u32 = 25;

const SAMPLE_STEPS: usize = 64;
const CLOSED_TOLERANCE: f64 = 1.0e-6;
const DEGENERATE_LENGTH_TOLERANCE: f64 = 1.0e-7;

/// Equation representation mode for a 2D sketch equation curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SketchEquationRepresentation {
    #[default]
    Parametric,
    Explicit,
}

/// Coordinate system for a 2D sketch equation curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SketchEquationCoordinateSystem {
    #[default]
    Cartesian,
    Polar,
}

/// Authored definition for creating or editing a 2D sketch equation curve.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchEquationCurveInput {
    pub representation: SketchEquationRepresentation,
    pub coordinate_system: SketchEquationCoordinateSystem,
    pub expr_a: String,
    pub expr_b: Option<String>,
    pub min_expr: String,
    pub max_expr: String,
    #[serde(default)]
    pub offset: [f64; 2],
    #[serde(default)]
    pub rotation_deg: f64,
}

/// Persisted 2D sketch equation curve entity.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchEquationCurve2D {
    pub id: SketchEntityId,
    pub ordinal: u64,
    pub representation: SketchEquationRepresentation,
    pub coordinate_system: SketchEquationCoordinateSystem,
    pub expr_a: String,
    pub expr_b: Option<String>,
    pub min_expr: String,
    pub max_expr: String,
    #[serde(default)]
    pub offset: [f64; 2],
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoints: Option<[SketchEntityId; 2]>,
    pub samples: Vec<[f64; 2]>,
}

impl SketchEquationCurve2D {
    /// Browser display name such as `"Equation Curve1"`.
    pub fn browser_name(&self) -> String {
        format!("Equation Curve{}", self.ordinal)
    }

    /// True when the curve is closed (has no distinct open endpoints).
    pub fn is_closed(&self) -> bool {
        self.endpoints.is_none()
    }

    /// Authored input snapshot for reopening the equation editor.
    pub fn to_input(&self) -> SketchEquationCurveInput {
        SketchEquationCurveInput {
            representation: self.representation,
            coordinate_system: self.coordinate_system,
            expr_a: self.expr_a.clone(),
            expr_b: self.expr_b.clone(),
            min_expr: self.min_expr.clone(),
            max_expr: self.max_expr.clone(),
            offset: self.offset,
            rotation_deg: self.rotation_deg,
        }
    }
}

/// Complete live validation and sampling result for an equation curve draft.
#[derive(Clone, Debug)]
pub struct SketchEquationCurveEvaluation {
    pub status_a: EquationExprStatus,
    pub status_b: Option<EquationExprStatus>,
    pub min_error: bool,
    pub max_error: bool,
    pub constant_warning: Option<String>,
    pub samples: Vec<[f64; 2]>,
    pub closed: bool,
    pub can_accept: bool,
}

impl SketchEquationCurveEvaluation {
    /// Return the first unit warning message, if any.
    pub fn unit_warning(&self) -> Option<&str> {
        self.status_a
            .unit_error_message()
            .or_else(|| {
                self.status_b
                    .as_ref()
                    .and_then(EquationExprStatus::unit_error_message)
            })
            .or(self.constant_warning.as_deref())
    }
}

/// Validate expressions, units, bounds, and sample a 2D equation curve in working units.
pub fn evaluate_sketch_equation_curve(
    input: &SketchEquationCurveInput,
    parameters: &ParameterCollection<u64>,
) -> SketchEquationCurveEvaluation {
    let (var_spec, bound_unit, field_a, expected_a, field_b, expected_b) =
        field_specs(input.representation, input.coordinate_system);
    let status_a = analyze_equation_expr(field_a, &input.expr_a, var_spec, expected_a, parameters);
    let status_b = field_b.zip(expected_b).map(|(label, exp)| {
        let src = input.expr_b.as_deref().unwrap_or("0");
        analyze_equation_expr(label, src, var_spec, exp, parameters)
    });
    let min_val = eval_bound_expr(&input.min_expr, bound_unit, parameters);
    let max_val = eval_bound_expr(&input.max_expr, bound_unit, parameters);
    let (mut min_error, mut max_error) = (min_val.is_err(), max_val.is_err());
    if let (Ok(lo), Ok(hi)) = (&min_val, &max_val) {
        if (hi - lo).abs() <= crate::tolerances::PARAMETRIC_TOL {
            min_error = true;
        } else if *lo > *hi {
            max_error = true;
        }
    }
    let exprs_ok =
        status_a.is_valid() && status_b.as_ref().is_none_or(EquationExprStatus::is_valid);
    let bounds_ok = !min_error && !max_error;
    let is_zero_placeholder = is_initial_zero_placeholder(input);
    let constant_warning = detect_constant_warning(input, &status_a, status_b.as_ref());
    if !exprs_ok || !bounds_ok || is_zero_placeholder || constant_warning.is_some() {
        return SketchEquationCurveEvaluation {
            status_a,
            status_b,
            min_error,
            max_error,
            constant_warning,
            samples: Vec::new(),
            closed: false,
            can_accept: false,
        };
    }
    let (Ok(lo), Ok(hi)) = (min_val, max_val) else {
        return SketchEquationCurveEvaluation {
            status_a,
            status_b,
            min_error: true,
            max_error: true,
            constant_warning: None,
            samples: Vec::new(),
            closed: false,
            can_accept: false,
        };
    };
    let Ok(samples) = sample_points(input, var_spec, lo, hi, parameters) else {
        return SketchEquationCurveEvaluation {
            status_a,
            status_b,
            min_error,
            max_error,
            constant_warning: None,
            samples: Vec::new(),
            closed: false,
            can_accept: false,
        };
    };
    let arc_len = polyline_length(&samples);
    if arc_len <= DEGENERATE_LENGTH_TOLERANCE {
        return SketchEquationCurveEvaluation {
            status_a,
            status_b,
            min_error,
            max_error,
            constant_warning: Some("Expression evaluates to a single point.".to_owned()),
            samples: Vec::new(),
            closed: false,
            can_accept: false,
        };
    }
    let closed = samples
        .first()
        .zip(samples.last())
        .is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) <= CLOSED_TOLERANCE);
    SketchEquationCurveEvaluation {
        status_a,
        status_b,
        min_error,
        max_error,
        constant_warning: None,
        samples,
        closed,
        can_accept: true,
    }
}

fn field_specs(
    repr: SketchEquationRepresentation,
    coords: SketchEquationCoordinateSystem,
) -> (
    EquationVarSpec,
    ExpectedEquationUnit,
    &'static str,
    ExpectedEquationUnit,
    Option<&'static str>,
    Option<ExpectedEquationUnit>,
) {
    match (repr, coords) {
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Cartesian) => (
            EquationVarSpec {
                name: "t",
                unit: ExpectedEquationUnit::Dimensionless,
            },
            ExpectedEquationUnit::Dimensionless,
            "x(t)",
            ExpectedEquationUnit::Length,
            Some("y(t)"),
            Some(ExpectedEquationUnit::Length),
        ),
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => (
            EquationVarSpec {
                name: "x",
                unit: ExpectedEquationUnit::Length,
            },
            ExpectedEquationUnit::Length,
            "y(x)",
            ExpectedEquationUnit::Length,
            None,
            None,
        ),
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Polar) => (
            EquationVarSpec {
                name: "t",
                unit: ExpectedEquationUnit::Dimensionless,
            },
            ExpectedEquationUnit::Dimensionless,
            "r(t)",
            ExpectedEquationUnit::Length,
            Some("a(t)"),
            Some(ExpectedEquationUnit::Angle),
        ),
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => (
            EquationVarSpec {
                name: "a",
                unit: ExpectedEquationUnit::Angle,
            },
            ExpectedEquationUnit::Angle,
            "r(a)",
            ExpectedEquationUnit::Length,
            None,
            None,
        ),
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
    let EquationExprStatus::Valid {
        depends_on_var: a_varies,
        ..
    } = status_a
    else {
        return None;
    };
    let Some(EquationExprStatus::Valid {
        depends_on_var: b_varies,
        ..
    }) = status_b
    else {
        return None;
    };
    if !a_varies && !b_varies && !is_initial_zero_placeholder(input) {
        return Some("Expression must vary over the parameter range.".to_owned());
    }
    None
}

fn sample_points(
    input: &SketchEquationCurveInput,
    var: EquationVarSpec,
    lo: f64,
    hi: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<Vec<[f64; 2]>, String> {
    let units = parameters.units();
    let rot = input.rotation_deg.to_radians();
    let (sin_r, cos_r) = rot.sin_cos();
    let mut out = Vec::with_capacity(SAMPLE_STEPS + 1);
    for step in 0..=SAMPLE_STEPS {
        let u = step as f64 / SAMPLE_STEPS as f64;
        let param = lo + (hi - lo) * u;
        let (x_pref, y_pref) = match (input.representation, input.coordinate_system) {
            (
                SketchEquationRepresentation::Parametric,
                SketchEquationCoordinateSystem::Cartesian,
            ) => {
                let x = eval_equation_expr(&input.expr_a, var, param, parameters)?;
                let y = eval_equation_expr(
                    input.expr_b.as_deref().unwrap_or("0"),
                    var,
                    param,
                    parameters,
                )?;
                (x, y)
            }
            (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => {
                let y = eval_equation_expr(&input.expr_a, var, param, parameters)?;
                (param, y)
            }
            (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Polar) => {
                let r = eval_equation_expr(&input.expr_a, var, param, parameters)?;
                let a_deg = eval_equation_expr(
                    input.expr_b.as_deref().unwrap_or("0"),
                    var,
                    param,
                    parameters,
                )?;
                let rad = a_deg.to_radians();
                (r * rad.cos(), r * rad.sin())
            }
            (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
                let r = eval_equation_expr(&input.expr_a, var, param, parameters)?;
                let rad = param.to_radians();
                (r * rad.cos(), r * rad.sin())
            }
        };
        let x_work = units.from_preferred(x_pref, Dimension::Length).value;
        let y_work = units.from_preferred(y_pref, Dimension::Length).value;
        let rx = x_work * cos_r - y_work * sin_r + input.offset[0];
        let ry = x_work * sin_r + y_work * cos_r + input.offset[1];
        if !rx.is_finite() || !ry.is_finite() {
            return Err("non-finite curve sample".to_owned());
        }
        out.push([rx, ry]);
    }
    Ok(out)
}

fn polyline_length(samples: &[[f64; 2]]) -> f64 {
    samples
        .windows(2)
        .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
        .sum()
}

impl Sketch2D {
    /// Inspect all 2D equation curves in insertion order.
    pub fn equation_curves(&self) -> &[SketchEquationCurve2D] {
        &self.equation_curves
    }

    /// Resolve a 2D equation curve by local entity identity.
    pub fn equation_curve(
        &self,
        id: SketchEntityId,
    ) -> Result<&SketchEquationCurve2D, SketchError> {
        self.equation_curves
            .iter()
            .find(|curve| curve.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch equation curve {id:?}: expected an existing equation curve"
                ))
            })
    }

    /// Return the next 1-based ordinal for naming a new equation curve in this sketch.
    pub fn next_equation_curve_ordinal(&self) -> u64 {
        self.equation_curves
            .iter()
            .map(|c| c.ordinal)
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Add a validated 2D equation curve to this sketch.
    pub fn add_equation_curve(&mut self, curve: SketchEquationCurve2D) -> Result<(), SketchError> {
        self.require_new_entity(curve.id)?;
        if curve.samples.len() < 2 {
            return Err(SketchError::Definition(format!(
                "sketch equation curve {:?}: expected at least two samples",
                curve.id
            )));
        }
        if let Some(ends) = curve.endpoints {
            for pt in ends {
                self.point(pt)?;
            }
        }
        self.entity_order.push(curve.id);
        self.equation_curves.push(curve);
        Ok(())
    }

    /// Replace an existing equation curve's definition and samples in place.
    pub fn replace_equation_curve(
        &mut self,
        updated: SketchEquationCurve2D,
    ) -> Result<(), SketchError> {
        if updated.samples.len() < 2 {
            return Err(SketchError::Definition(format!(
                "sketch equation curve {:?}: expected at least two samples",
                updated.id
            )));
        }
        if let Some(ends) = updated.endpoints {
            for pt in ends {
                self.point(pt)?;
            }
        }
        let slot = self
            .equation_curves
            .iter_mut()
            .find(|c| c.id == updated.id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch equation curve {:?}: expected an existing equation curve",
                    updated.id
                ))
            })?;
        *slot = updated;
        Ok(())
    }

    /// Additional degrees of freedom contributed by closed equation curves (which have no point variables).
    pub fn equation_curve_extra_dof(&self) -> usize {
        self.equation_curves
            .iter()
            .filter(|curve| curve.endpoints.is_none())
            .count()
            * 3
    }

    pub(super) fn capture_equation_curve_recipe(&self, recipe: &mut SketchRecipe) {
        if self.equation_curves.is_empty() {
            return;
        }
        self.capture_point_ownership_metadata(recipe);
        recipe.equation_curves = Some(self.equation_curves.clone());
        recipe.version = recipe.version.max(EQUATION_CURVE_RECIPE_VERSION);
    }

    pub(super) fn restore_equation_curve_recipe(
        &mut self,
        curves: Option<Vec<SketchEquationCurve2D>>,
    ) -> Result<(), SketchError> {
        let Some(curves) = curves else {
            return Ok(());
        };
        for curve in curves {
            self.add_equation_curve(curve)?;
        }
        Ok(())
    }
}
