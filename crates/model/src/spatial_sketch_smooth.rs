// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Smooth (G2) curvature-continuity constraint and alignment math.
use std::collections::BTreeSet;

use super::{SpatialSketch, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Smooth (G2) relation constraining a spatial control-vertex spline to a connected curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchSmoothConstraint {
    pub id: SketchEntityId,
    pub spline: SketchEntityId,
    pub connected_curve: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn norm3(v: [f64; 3]) -> f64 {
    dot3(v, v).sqrt()
}

fn normalize3(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(format!(
            "3D smooth (G2): {label} has non-finite coordinates"
        ));
    }
    let len = norm3(v);
    if !len.is_finite() || len < 1e-9 {
        return Err(format!("3D smooth (G2): {label} has degenerate length"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

/// Align a clamped open-uniform 3D B-spline's endpoint control vertices for G2 curvature continuity.
///
/// `target_tangent` is the desired unit direction pointing into the spline from the shared endpoint.
/// `target_curvature` is the desired 3D curvature vector (zero for a connected line, or inward
/// `radial_unit / radius` for a connected arc).
/// Example: `align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])?`.
pub fn align_spline_cv_smooth_g2(
    positions: &[[f64; 3]],
    at_end: bool,
    target_tangent: [f64; 3],
    target_curvature: [f64; 3],
) -> Result<Vec<[f64; 3]>, String> {
    let n = positions.len();
    if n < 3 {
        return Err("3D smooth (G2): spline requires at least 3 control vertices".into());
    }
    if !positions.iter().all(|p| p.iter().all(|c| c.is_finite()))
        || !target_curvature.iter().all(|c| c.is_finite())
    {
        return Err("3D smooth (G2): non-finite spline or curvature coordinates".into());
    }
    let unit_t = normalize3(target_tangent, "target tangent")?;
    let mut out = positions.to_vec();
    let (i0, i1, i2) = if at_end {
        (n - 1, n - 2, n - 3)
    } else {
        (0, 1, 2)
    };
    let p0 = out[i0];
    let v01 = sub3(out[i1], p0);
    let d1 = norm3(v01).max(1e-3);
    let sign = if dot3(v01, unit_t) < 0.0 { -1.0 } else { 1.0 };
    let t_dir = scale3(unit_t, sign);
    let p1 = add3(p0, scale3(t_dir, d1));
    out[i1] = p1;

    // Clamped open-uniform B-spline knot intervals at the endpoint:
    // degree p = min(3, n - 1), interior = n - (p + 1), h1 = u_{p+1}, h2 = u_{p+2}.
    let degree = 3.min(n - 1);
    let interior = n.saturating_sub(degree + 1);
    let h1 = 1.0 / (interior + 1) as f64;
    let h2 = if interior >= 1 { 2.0 * h1 } else { 1.0 };
    let ratio = (degree as f64 / (degree - 1) as f64) * (h2 / h1);

    // Project target curvature orthogonal to t_dir so G1 is preserved.
    let k_dot_t = dot3(target_curvature, t_dir);
    let k_perp = sub3(target_curvature, scale3(t_dir, k_dot_t));
    let v12 = sub3(out[i2], p1);
    let proj_t = dot3(v12, t_dir).max(d1 * 0.25);
    let normal_offset = scale3(k_perp, ratio * d1 * d1);
    out[i2] = add3(add3(p1, scale3(t_dir, proj_t)), normal_offset);
    Ok(out)
}

impl SpatialSketch {
    /// Return all 3D Smooth (G2) constraints in this sketch.
    pub fn smooth_constraints(&self) -> &[SpatialSketchSmoothConstraint] {
        &self.smooth_constraints
    }

    /// Replace Smooth (G2) constraints while preserving all other sketch geometry.
    pub fn with_smooth_constraints(
        mut self,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<Self, String> {
        self.set_validated_smooth_constraints(smooth_constraints)?;
        Ok(self)
    }

    /// Replace points and Smooth (G2) constraints while preserving all other sketch geometry.
    pub fn with_points_and_smooth_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<Self, String> {
        let on_face = self.on_face_constraints;
        let dimensions = self.dimensions;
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
        built.set_validated_dimensions(dimensions)?;
        built.set_validated_smooth_constraints(smooth_constraints)?;
        Ok(built)
    }

    pub(super) fn set_validated_smooth_constraints(
        &mut self,
        smooth_constraints: Vec<SpatialSketchSmoothConstraint>,
    ) -> Result<(), String> {
        let line_ids: BTreeSet<SketchEntityId> = self.lines.iter().map(|l| l.id).collect();
        let arc_ids: BTreeSet<SketchEntityId> = self.arcs.iter().map(|a| a.id).collect();
        let spline_ids: BTreeSet<SketchEntityId> = self.splines.iter().map(|s| s.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for rel in &smooth_constraints {
            if rel.id.0 == 0 || !ids.insert(rel.id) {
                return Err(format!(
                    "spatial smooth constraint {:?}: expected a unique nonzero identity",
                    rel.id
                ));
            }
            if !spline_ids.contains(&rel.spline) {
                return Err(format!(
                    "spatial smooth constraint {:?} spline {:?}: expected a spline in the same sketch",
                    rel.id, rel.spline
                ));
            }
            let curve_valid = line_ids.contains(&rel.connected_curve)
                || arc_ids.contains(&rel.connected_curve)
                || spline_ids.contains(&rel.connected_curve);
            if !curve_valid || rel.connected_curve == rel.spline {
                return Err(format!(
                    "spatial smooth constraint {:?} ({:?}, {:?}): expected a distinct connected curve in the same sketch",
                    rel.id, rel.spline, rel.connected_curve
                ));
            }
        }
        self.smooth_constraints = smooth_constraints;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;
    use crate::spatial_sketch::{SpatialSketchControlVertexSpline, SpatialSketchLine};

    #[test]
    fn aligns_spline_control_vertices_for_zero_curvature_line_g2() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.6, 0.2],
            [2.0, 1.5, 0.8],
            [3.0, 1.0, 0.0],
        ];
        let aligned =
            align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])
                .expect("g2 alignment");
        assert!(aligned[1][1].abs() < 1e-9 && aligned[1][2].abs() < 1e-9);
        assert!(aligned[2][1].abs() < 1e-9 && aligned[2][2].abs() < 1e-9);
        assert!(aligned[1][0] > 0.0 && aligned[2][0] > aligned[1][0]);
    }

    #[test]
    fn aligns_spline_control_vertices_for_nonzero_arc_curvature_g2() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
        ];
        // Radius 2.0 arc curving toward +Y -> curvature = [0, 0.5, 0].
        let aligned =
            align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.5, 0.0])
                .expect("g2 arc alignment");
        // For cubic Bezier (n=4, interior=0, h1=1, h2=1), ratio = 3/2 = 1.5, d1 = 1 -> y2 = 0.75.
        assert!((aligned[2][1] - 0.75).abs() < 1e-9);
        assert!(aligned[1][1].abs() < 1e-9);
    }

    #[test]
    fn persists_and_validates_smooth_constraints_on_spatial_sketch() {
        let points = vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [-2.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(3),
                position: [1.0, 0.5, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(4),
                position: [2.0, 1.0, 0.0],
            },
        ];
        let lines = vec![SpatialSketchLine {
            id: SketchEntityId(10),
            endpoints: [SketchEntityId(1), SketchEntityId(2)],
            construction: false,
        }];
        let splines = vec![SpatialSketchControlVertexSpline {
            id: SketchEntityId(11),
            control_vertices: vec![SketchEntityId(2), SketchEntityId(3), SketchEntityId(4)],
            construction: false,
            polygon_visible: true,
            kind: Default::default(),
        }];
        let sketch = SpatialSketch::with_complete_spatial_geometry(
            DocumentSketchId(1),
            Some("3D Sketch1".into()),
            points,
            lines,
            Vec::new(),
            splines,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            true,
        )
        .expect("valid sketch");
        let updated = sketch
            .with_smooth_constraints(vec![SpatialSketchSmoothConstraint {
                id: SketchEntityId(20),
                spline: SketchEntityId(11),
                connected_curve: SketchEntityId(10),
                hidden: false,
            }])
            .expect("smooth constraint");
        assert_eq!(updated.smooth_constraints().len(), 1);
        let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("round-trip");
        assert!(updated.same_recipe(&restored));
    }
}
