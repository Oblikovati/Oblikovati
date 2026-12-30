// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Equation Curve model, sampling, validation, and recipe serialization.
#[path = "equation_curve_eval.rs"]
mod eval;
pub use eval::evaluate_sketch_equation_curve;
pub(crate) use eval::{equation_range, equation_texts, name_literal_units};

use super::equation_expr::EquationExprStatus;
use super::{Sketch2D, SketchEntityId, SketchError, SketchRecipe};
use oblikovati_api::types::SketchEntityKind;
use std::borrow::Cow;

/// Entity kind tag for 2D sketch equation curves.
pub const SKETCH_ENTITY_EQUATION_CURVE: SketchEntityKind =
    SketchEntityKind(Cow::Borrowed("equationCurve"));

/// Schema version introducing 2D equation curves.
pub const EQUATION_CURVE_RECIPE_VERSION: u32 = 25;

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
        self.validate_equation_curve_geometry(&updated)?;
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

    fn validate_equation_curve_geometry(
        &self,
        curve: &SketchEquationCurve2D,
    ) -> Result<(), SketchError> {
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
