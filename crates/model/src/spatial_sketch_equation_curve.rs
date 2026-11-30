// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch parametric Equation Curve geometry, expression evaluator, and validation.
use std::collections::BTreeSet;

#[path = "spatial_sketch_equation_expr.rs"]
mod expr;
pub use expr::eval_parametric_expr;

use super::{SpatialSketch, SpatialSketchPoint};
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

    /// Labels for the three parametric equation input fields.
    pub const fn field_labels(self) -> [&'static str; 3] {
        match self {
            Self::Cartesian => ["x(t)", "y(t)", "z(t)"],
            Self::Cylindrical => ["r(t)", "θ(t)", "z(t)"],
            Self::Spherical => ["r(t)", "φ(t)", "θ(t)"],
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
        sample_equation_curve(
            self.coordinate_system,
            &self.expr_1,
            &self.expr_2,
            &self.expr_3,
            self.t_min,
            self.t_max,
            8,
            0.1,
        )?;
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
    if !t_min.is_finite() || !t_max.is_finite() || t_min >= t_max {
        return Err("parameter range requires finite tmin < tmax".to_owned());
    }
    if !length_scale.is_finite() || length_scale <= 0.0 {
        return Err("length scale must be positive and finite".to_owned());
    }
    let count = steps.max(4);
    let mut out = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let u = i as f64 / count as f64;
        let t = t_min + (t_max - t_min) * u;
        let v1 = eval_parametric_expr(expr_1, t)?;
        let v2 = eval_parametric_expr(expr_2, t)?;
        let v3 = eval_parametric_expr(expr_3, t)?;
        let pt = match system {
            SpatialEquationCoordinateSystem::Cartesian => {
                [v1 * length_scale, v2 * length_scale, v3 * length_scale]
            }
            SpatialEquationCoordinateSystem::Cylindrical => {
                let r = v1 * length_scale;
                [r * v2.cos(), r * v2.sin(), v3 * length_scale]
            }
            SpatialEquationCoordinateSystem::Spherical => {
                let r = v1 * length_scale;
                [
                    r * v2.sin() * v3.cos(),
                    r * v2.sin() * v3.sin(),
                    r * v2.cos(),
                ]
            }
        };
        if !pt.iter().all(|c| c.is_finite()) {
            return Err("non-finite curve point".to_owned());
        }
        out.push(pt);
    }
    let arc_len: f64 = out
        .windows(2)
        .map(|seg| {
            let dx = seg[1][0] - seg[0][0];
            let dy = seg[1][1] - seg[0][1];
            let dz = seg[1][2] - seg[0][2];
            (dx * dx + dy * dy + dz * dz).sqrt()
        })
        .sum();
    if arc_len <= 1e-6 {
        return Err("equation curve has zero length".to_owned());
    }
    Ok(out)
}

impl SpatialSketch {
    /// Return all 3D Equation Curves in this sketch.
    pub fn equation_curves(&self) -> &[SpatialSketchEquationCurve] {
        &self.equation_curves
    }

    /// Look up a 3D Equation Curve by entity identity.
    pub fn equation_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchEquationCurve> {
        self.equation_curves.iter().find(|curve| curve.id == id)
    }

    /// Replace Equation Curves while preserving all other sketch geometry.
    pub fn with_equation_curves(
        mut self,
        equation_curves: Vec<SpatialSketchEquationCurve>,
    ) -> Result<Self, String> {
        self.set_validated_equation_curves(equation_curves)?;
        Ok(self)
    }

    /// Replace points and Equation Curves while preserving all other sketch geometry.
    pub fn with_points_and_equation_curves(
        self,
        points: Vec<SpatialSketchPoint>,
        equation_curves: Vec<SpatialSketchEquationCurve>,
    ) -> Result<Self, String> {
        let on_face = self.on_face_constraints;
        let smooth = self.smooth_constraints;
        let dimensions = self.dimensions;
        let curves_on_face = self.curves_on_face;
        let mut built = Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )?;
        built.set_validated_on_face_constraints(on_face)?;
        built.set_validated_smooth_constraints(smooth)?;
        built.set_validated_dimensions(dimensions)?;
        built.set_validated_curves_on_face(curves_on_face)?;
        built.set_validated_equation_curves(equation_curves)?;
        Ok(built)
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
        self.equation_curves = equation_curves;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;

    #[test]
    fn evaluates_cartesian_and_rejects_degenerate_zero_curve() {
        assert!(
            sample_equation_curve(
                SpatialEquationCoordinateSystem::Cartesian,
                "0",
                "0",
                "0",
                0.0,
                1.0,
                16,
                0.1
            )
            .is_err()
        );
        let pts = sample_equation_curve(
            SpatialEquationCoordinateSystem::Cartesian,
            "t",
            "t^2",
            "0",
            -1.0,
            1.0,
            16,
            0.1,
        )
        .expect("parabola");
        assert_eq!(pts.len(), 17);
        assert!((pts[0][0] + 0.1).abs() < 1e-9);
        assert!((pts[0][1] - 0.1).abs() < 1e-9);
        assert!((pts[8][0]).abs() < 1e-9);
        assert!((pts[8][1]).abs() < 1e-9);
    }

    #[test]
    fn equation_curve_recipe_round_trips() {
        let p0 = SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [0.0, 0.0, 0.0],
        };
        let p1 = SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [2.0, 0.0, 2.0],
        };
        let curve = SpatialSketchEquationCurve {
            id: SketchEntityId(3),
            coordinate_system: SpatialEquationCoordinateSystem::Cartesian,
            expr_1: "20*t".into(),
            expr_2: "0".into(),
            expr_3: "20*t".into(),
            t_min: 0.0,
            t_max: 1.0,
            start_point: p0.id,
            end_point: p1.id,
            construction: false,
        };
        let sketch = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch1".into()),
            vec![p0, p1],
            Vec::new(),
        )
        .expect("sketch")
        .with_equation_curves(vec![curve.clone()])
        .expect("equation curve");
        let restored = SpatialSketch::from_recipe(&sketch.recipe()).expect("restore");
        assert!(sketch.same_recipe(&restored));
        assert_eq!(restored.equation_curves(), &[curve]);
    }
}
