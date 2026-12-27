// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch parametric Equation Curve geometry, expression evaluator, and validation.
use std::collections::BTreeSet;

#[path = "spatial_sketch_equation_expr.rs"]
mod expr;
pub use expr::eval_parametric_expr;

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// Coordinate system used to interpret the three parametric equation expressions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialEquationCoordinateSystem {
    #[default]
    Cartesian,
    Cylindrical,
    Spherical,
}

impl SpatialEquationCoordinateSystem {
    pub const ALL: [Self; 3] = [Self::Cartesian, Self::Cylindrical, Self::Spherical];

    /// Display label in the coordinate-system selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cartesian => "Cartesian",
            Self::Cylindrical => "Cylindrical",
            Self::Spherical => "Spherical",
        }
    }
}

/// A parametric 3D Equation Curve defined over `[t_min, t_max]` with explicit endpoint points.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchEquationCurve {
    pub id: SketchEntityId,
    pub coordinate_system: SpatialEquationCoordinateSystem,
    pub expr_1: String,
    pub expr_2: String,
    pub expr_3: String,
    pub t_min: f64,
    pub t_max: f64,
    pub start_point: SketchEntityId,
    pub end_point: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchEquationCurve {
    /// Validate curve identity, endpoints, parameter range, and evaluable equations.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial equation curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if !self.t_min.is_finite() || !self.t_max.is_finite() || self.t_min >= self.t_max {
            return Err(format!(
                "spatial equation curve {:?}: expected finite t_min < t_max",
                self.id
            ));
        }
        self.validate_endpoints(points)?;
        self.sample_points(8).map(|_| ())
    }

    fn validate_endpoints(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if !points.contains(&self.start_point) {
            return Err(format!(
                "spatial equation curve {:?}: start point {:?} not in sketch",
                self.id, self.start_point
            ));
        }
        if !points.contains(&self.end_point) {
            return Err(format!(
                "spatial equation curve {:?}: end point {:?} not in sketch",
                self.id, self.end_point
            ));
        }
        Ok(())
    }

    /// Sample points along this equation curve in document working units (cm for metric mm input).
    pub fn sample_points(&self, steps: usize) -> Result<Vec<[f64; 3]>, String> {
        sample_equation_curve(
            self.coordinate_system,
            &self.expr_1,
            &self.expr_2,
            &self.expr_3,
            self.t_min,
            self.t_max,
            steps,
            0.1,
        )
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.coordinate_system == other.coordinate_system
            && self.expr_1 == other.expr_1
            && self.expr_2 == other.expr_2
            && self.expr_3 == other.expr_3
            && self.t_min.to_bits() == other.t_min.to_bits()
            && self.t_max.to_bits() == other.t_max.to_bits()
            && self.start_point == other.start_point
            && self.end_point == other.end_point
            && self.construction == other.construction
    }
}

/// Sample a 3D parametric equation curve over `[t_min, t_max]` and reject degenerate zero-length curves.
#[allow(clippy::too_many_arguments)]
pub fn sample_equation_curve(
    system: SpatialEquationCoordinateSystem,
    expr_1: &str,
    expr_2: &str,
    expr_3: &str,
    t_min: f64,
    t_max: f64,
    steps: usize,
    length_scale: f64,
) -> Result<Vec<[f64; 3]>, String> {
    validate_equation_range(t_min, t_max, length_scale)?;
    let out = sample_equation_points(
        system,
        [expr_1, expr_2, expr_3],
        (t_min, t_max),
        steps.max(4),
        length_scale,
    )?;
    if polyline_arc_length(&out) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("equation curve has zero length".to_owned());
    }
    Ok(out)
}

fn sample_equation_points(
    system: SpatialEquationCoordinateSystem,
    exprs: [&str; 3],
    (t_min, t_max): (f64, f64),
    count: usize,
    scale: f64,
) -> Result<Vec<[f64; 3]>, String> {
    (0..=count)
        .map(|i| {
            let t = t_min + (t_max - t_min) * (i as f64 / count as f64);
            eval_equation_point(system, exprs, t, scale)
        })
        .collect()
}

fn validate_equation_range(t_min: f64, t_max: f64, length_scale: f64) -> Result<(), String> {
    if !t_min.is_finite() || !t_max.is_finite() || t_min >= t_max {
        return Err("parameter range requires finite tmin < tmax".to_owned());
    }
    if !length_scale.is_finite() || length_scale <= 0.0 {
        return Err("length scale must be positive and finite".to_owned());
    }
    Ok(())
}

fn eval_equation_point(
    system: SpatialEquationCoordinateSystem,
    exprs: [&str; 3],
    t: f64,
    scale: f64,
) -> Result<[f64; 3], String> {
    let vals = [
        eval_parametric_expr(exprs[0], t)?,
        eval_parametric_expr(exprs[1], t)?,
        eval_parametric_expr(exprs[2], t)?,
    ];
    let pt = map_equation_coords(system, vals, scale);
    pt.iter()
        .all(|c| c.is_finite())
        .then_some(pt)
        .ok_or_else(|| "non-finite curve point".to_owned())
}

fn map_equation_coords(
    system: SpatialEquationCoordinateSystem,
    [v1, v2, v3]: [f64; 3],
    scale: f64,
) -> [f64; 3] {
    match system {
        SpatialEquationCoordinateSystem::Cartesian => [v1 * scale, v2 * scale, v3 * scale],
        SpatialEquationCoordinateSystem::Cylindrical => {
            let r = v1 * scale;
            [r * v2.cos(), r * v2.sin(), v3 * scale]
        }
        SpatialEquationCoordinateSystem::Spherical => {
            let r = v1 * scale;
            [
                r * v2.sin() * v3.cos(),
                r * v2.sin() * v3.sin(),
                r * v2.cos(),
            ]
        }
    }
}

fn polyline_arc_length(pts: &[[f64; 3]]) -> f64 {
    pts.windows(2)
        .map(|s| {
            let (dx, dy, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1], s[1][2] - s[0][2]);
            (dx * dx + dy * dy + dz * dz).sqrt()
        })
        .sum()
}

impl SpatialSketch {
    /// Return all 3D Equation Curves in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.equation_curves(); }
    /// ```
    pub fn equation_curves(&self) -> &[SpatialSketchEquationCurve] {
        &self.extended.equation_curves
    }

    /// Look up a 3D Equation Curve by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.equation_curve(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn equation_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchEquationCurve> {
        self.extended.equation_curves.iter().find(|c| c.id == id)
    }

    /// Replace Equation Curves while preserving all other sketch geometry.
    pub fn with_equation_curves(
        mut self,
        equation_curves: Vec<SpatialSketchEquationCurve>,
    ) -> Result<Self, String> {
        self.set_validated_equation_curves(equation_curves)?;
        Ok(self)
    }

    pub(super) fn set_validated_equation_curves(
        &mut self,
        equation_curves: Vec<SpatialSketchEquationCurve>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &equation_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial equation curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate(&point_ids)?;
        }
        self.extended.equation_curves = equation_curves;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_equation_curve_tests.rs"]
mod tests;
