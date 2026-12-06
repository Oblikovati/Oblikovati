// SPDX-License-Identifier: GPL-2.0-only
//! 3D NURBS curve authoring, Cox-de Boor evaluation, analytical derivatives,
//! differential geometry, and ADR-0044 B-Rep conversion (Milestone M49, #4250).

use super::curves_math::{
    GAUSS5_NODES, GAUSS5_WEIGHTS, averaged_knots, basis_funs_ders, binomial, clamped_uniform_knots,
    find_span, solve_linear_system_3d,
};
pub use super::curves_options::{CvCurveSpec, EditPointCurveSpec, KnotSpacing};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepLumpModel, BrepVertexModel, BrepWireModel,
    BsplineCurveModel, BsplinePoint3,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;
const MIN_WEIGHT: f64 = 1e-12;
const GEOM_EPS: f64 = 1e-12;

/// 3D rational or non-rational NURBS curve of degree `1..=7` in database units (`cm`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "super::curves_math::NurbsCurve3DRaw")]
pub struct NurbsCurve3D {
    pub degree: usize,
    pub control_points: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
    pub knots: Vec<f64>,
    #[serde(default)]
    pub periodic: bool,
}

impl NurbsCurve3D {
    /// Construct a clamped-uniform CV curve of degree `1..=7` on `[0.0, 1.0]`.
    /// Example: `NurbsCurve3D::from_cvs(3, vec![[0.,0.,0.], [1.,1.,0.], [2.,1.,0.], [3.,0.,0.]], None)?`.
    pub fn from_cvs(
        degree: usize,
        cvs: Vec<[f64; 3]>,
        weights: Option<Vec<f64>>,
    ) -> Result<Self, String> {
        validate_degree_and_poles(degree, &cvs, weights.as_deref())?;
        let knots = clamped_uniform_knots(cvs.len(), degree);
        Ok(Self {
            degree,
            control_points: cvs,
            weights,
            knots,
            periodic: false,
        })
    }

    /// Construct a 3D NURBS curve with an explicit non-decreasing knot vector.
    /// Example: `NurbsCurve3D::from_explicit(1, vec![[0.; 3], [1., 0., 0.]], None, vec![0., 0., 1., 1.])?`.
    pub fn from_explicit(
        degree: usize,
        cvs: Vec<[f64; 3]>,
        weights: Option<Vec<f64>>,
        knots: Vec<f64>,
    ) -> Result<Self, String> {
        validate_degree_and_poles(degree, &cvs, weights.as_deref())?;
        validate_knots(&knots, cvs.len(), degree)?;
        Ok(Self {
            degree,
            control_points: cvs,
            weights,
            knots,
            periodic: false,
        })
    }

    /// Construct an Edit Point curve passing exactly through every point in `points`
    /// using centripetal chord-length parameterization and global B-spline interpolation.
    /// Example: `NurbsCurve3D::interpolate_edit_points(3, &[[0.,0.,0.], [1.,2.,0.], [3.,1.,0.], [4.,0.,0.]])?`.
    pub fn interpolate_edit_points(degree: usize, points: &[[f64; 3]]) -> Result<Self, String> {
        if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
            return Err(format!(
                "edit-point curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
            ));
        }
        if points.len() < degree + 1 {
            return Err(format!(
                "edit-point curve of degree {degree} needs at least {} points, got {}",
                degree + 1,
                points.len()
            ));
        }
        let params = centripetal_parameters(points)?;
        let knots = averaged_knots(&params, degree);
        let n = points.len();
        let mut matrix = vec![vec![0.0; n]; n];
        for (row, &u) in params.iter().enumerate() {
            let span = find_span(n - 1, degree, u, &knots);
            let basis = basis_funs_ders(span, u, degree, 0, &knots);
            for (j, &val) in basis[0].iter().enumerate() {
                matrix[row][span - degree + j] = val;
            }
        }
        let control_points = solve_linear_system_3d(matrix, points.to_vec())?;
        Self::from_explicit(degree, control_points, None, knots)
    }

    /// Return the active parameter domain `(t_min, t_max)`.
    /// Example: `let (t0, t1) = curve.domain();`.
    pub fn domain(&self) -> (f64, f64) {
        (
            self.knots[self.degree],
            self.knots[self.control_points.len()],
        )
    }

    /// Evaluate the 3D point `C(t)` using Cox-de Boor basis functions.
    /// Example: `let pt = curve.eval(0.5);`.
    pub fn eval(&self, t: f64) -> [f64; 3] {
        self.derivatives(t, 0)[0]
    }

    /// Evaluate the analytical first derivative `C'(t)`.
    /// Example: `let v = curve.d1(0.5);`.
    pub fn d1(&self, t: f64) -> [f64; 3] {
        self.derivatives(t, 1)[1]
    }

    /// Evaluate the analytical second derivative `C''(t)`.
    /// Example: `let a = curve.d2(0.5);`.
    pub fn d2(&self, t: f64) -> [f64; 3] {
        self.derivatives(t, 2)[2]
    }

    /// Evaluate the analytical third derivative `C'''(t)`.
    /// Example: `let j = curve.d3(0.5);`.
    pub fn d3(&self, t: f64) -> [f64; 3] {
        self.derivatives(t, 3)[3]
    }

    /// Evaluate `[C(t), C'(t), ..., C^(max_order)(t)]` analytically (rational or non-rational).
    /// Example: `let d = curve.derivatives(0.25, 3);`.
    pub fn derivatives(&self, t: f64, max_order: usize) -> Vec<[f64; 3]> {
        let order = max_order.min(3);
        let (t_min, t_max) = self.domain();
        let u = t.clamp(t_min, t_max);
        let n_last = self.control_points.len() - 1;
        let span = find_span(n_last, self.degree, u, &self.knots);
        let basis = basis_funs_ders(span, u, self.degree, order, &self.knots);

        let mut a_ders = vec![[0.0; 3]; order + 1];
        let mut w_ders = vec![0.0; order + 1];
        for (k, basis_row) in basis.iter().enumerate().take(order + 1) {
            for (j, &b_val) in basis_row.iter().enumerate().take(self.degree + 1) {
                let idx = span - self.degree + j;
                let w = self.weights.as_ref().map_or(1.0, |ws| ws[idx]);
                let coeff = b_val * w;
                let p = self.control_points[idx];
                a_ders[k][0] += coeff * p[0];
                a_ders[k][1] += coeff * p[1];
                a_ders[k][2] += coeff * p[2];
                w_ders[k] += coeff;
            }
        }

        // Piegl & Tiller Algorithm A4.2 (`RatCurveDerivs`).
        let mut c_ders = vec![[0.0; 3]; order + 1];
        let w0 = if w_ders[0].abs() > MIN_WEIGHT {
            w_ders[0]
        } else {
            1.0
        };
        for k in 0..=order {
            let mut v = a_ders[k];
            for i in 1..=k {
                let factor = binomial(k, i) * w_ders[i];
                v = vec3::sub(v, vec3::scale(c_ders[k - i], factor));
            }
            c_ders[k] = vec3::scale(v, 1.0 / w0);
        }
        c_ders
    }

    /// Evaluate the unit tangent vector `T(t) = C'(t) / ||C'(t)||`.
    /// Example: `let t_hat = curve.unit_tangent(0.5);`.
    pub fn unit_tangent(&self, t: f64) -> Option<[f64; 3]> {
        vec3::normalize(self.d1(t), GEOM_EPS)
    }

    /// Evaluate the curvature vector `kappa(t) * N(t)` orthogonal to the unit tangent.
    /// Example: `let k_vec = curve.curvature_vector(0.5);`.
    pub fn curvature_vector(&self, t: f64) -> [f64; 3] {
        let d = self.derivatives(t, 2);
        let speed_sq = vec3::norm_sq(d[1]);
        if speed_sq <= GEOM_EPS * GEOM_EPS {
            return [0.0; 3];
        }
        let proj = vec3::dot(d[2], d[1]) / speed_sq;
        let a_perp = vec3::sub(d[2], vec3::scale(d[1], proj));
        vec3::scale(a_perp, 1.0 / speed_sq)
    }

    /// Evaluate the scalar curvature `kappa(t) = ||C'(t) x C''(t)|| / ||C'(t)||^3`.
    /// Example: `let k = curve.curvature(0.5);`.
    pub fn curvature(&self, t: f64) -> f64 {
        let d = self.derivatives(t, 2);
        let speed = vec3::norm(d[1]);
        if speed <= GEOM_EPS {
            return 0.0;
        }
        vec3::norm(vec3::cross(d[1], d[2])) / (speed * speed * speed)
    }

    /// Evaluate the normal-plane component of the arc-length curvature-rate vector `(d kappa / ds)_perp`.
    /// Example: `let g3 = curve.curvature_rate_vector(0.0);`.
    pub fn curvature_rate_vector(&self, t: f64) -> [f64; 3] {
        let d = self.derivatives(t, 3);
        let speed = vec3::norm(d[1]);
        if speed <= GEOM_EPS {
            return [0.0; 3];
        }
        let t_hat = vec3::scale(d[1], 1.0 / speed);
        let s_prime = vec3::dot(d[2], t_hat);
        let a_perp = vec3::sub(d[2], vec3::scale(t_hat, s_prime));
        let k_vec = vec3::scale(a_perp, 1.0 / (speed * speed));
        let j_perp = vec3::sub(d[3], vec3::scale(t_hat, vec3::dot(d[3], t_hat)));
        let term1 = vec3::scale(j_perp, 1.0 / (speed * speed * speed));
        let term2 = vec3::scale(k_vec, 3.0 * s_prime / (speed * speed));
        vec3::sub(term1, term2)
    }

    /// Evaluate the scalar torsion `tau(t) = ((C' x C'') . C''') / ||C' x C''||^2`.
    /// Example: `let tau = curve.torsion(0.5);`.
    pub fn torsion(&self, t: f64) -> f64 {
        let d = self.derivatives(t, 3);
        let cross = vec3::cross(d[1], d[2]);
        let cross_sq = vec3::norm_sq(cross);
        if cross_sq <= GEOM_EPS * GEOM_EPS {
            return 0.0;
        }
        vec3::dot(cross, d[3]) / cross_sq
    }

    /// Compute total arc length using 5-point Gauss-Legendre quadrature over `segments` sub-intervals.
    /// Example: `let len = curve.arc_length(32);`.
    pub fn arc_length(&self, segments: usize) -> f64 {
        let (t0, t1) = self.domain();
        self.arc_length_between(t0, t1, segments.max(1))
    }

    /// Compute arc length over `[a, b]` using 5-point Gauss-Legendre quadrature.
    pub(crate) fn arc_length_between(&self, a: f64, b: f64, segments: usize) -> f64 {
        let n = segments.max(1);
        let h = (b - a) / n as f64;
        let mut total = 0.0;
        for i in 0..n {
            let x0 = a + i as f64 * h;
            let mid = x0 + 0.5 * h;
            let half = 0.5 * h;
            let mut seg = 0.0;
            for (&node, &weight) in GAUSS5_NODES.iter().zip(GAUSS5_WEIGHTS.iter()) {
                seg += weight * vec3::norm(self.d1(mid + half * node));
            }
            total += seg * half;
        }
        total
    }

    /// Sample `count` points equally spaced by arc length along the curve domain.
    /// Example: `let pts = curve.sample_by_arc_length(11);`.
    pub fn sample_by_arc_length(&self, count: usize) -> Vec<[f64; 3]> {
        if count == 0 {
            return Vec::new();
        }
        let (t0, t1) = self.domain();
        if count == 1 {
            return vec![self.eval(t0)];
        }
        let table_steps = (count * 8).max(64);
        let dt = (t1 - t0) / table_steps as f64;
        let mut ts = Vec::with_capacity(table_steps + 1);
        let mut cum = Vec::with_capacity(table_steps + 1);
        ts.push(t0);
        cum.push(0.0);
        for i in 0..table_steps {
            let a = t0 + i as f64 * dt;
            let b = a + dt;
            let seg_len = self.arc_length_between(a, b, 1);
            ts.push(b);
            cum.push(cum[i] + seg_len);
        }
        let total_len = *cum.last().unwrap_or(&0.0);
        let mut out = Vec::with_capacity(count);
        out.push(self.eval(t0));
        for k in 1..(count - 1) {
            let target = total_len * (k as f64 / (count - 1) as f64);
            let t = invert_arc_length(&ts, &cum, target, self);
            out.push(self.eval(t));
        }
        out.push(self.eval(t1));
        out
    }

    /// Convert to an ADR-0044 `BrepCurveModel` with `kind = "bspline"`.
    /// Example: `let def = curve.to_brep_curve_definition();`.
    pub fn to_brep_curve_definition(&self) -> BrepCurveModel {
        let poles = self
            .control_points
            .iter()
            .map(|&[x, y, z]| BsplinePoint3 { x, y, z })
            .collect();
        BrepCurveModel {
            kind: "bspline".to_string(),
            bspline: Some(BsplineCurveModel {
                degree: self.degree as i32,
                poles,
                weights: self.weights.clone(),
                knots: self.knots.clone(),
                periodic: self.periodic,
            }),
            ..Default::default()
        }
    }

    /// Wrap this curve as a single free-wire edge in an ADR-0044 `BrepBodyModel`.
    /// Example: `let body = curve.to_brep_body_model();`.
    pub fn to_brep_body_model(&self) -> BrepBodyModel {
        let (t0, t1) = self.domain();
        let p0 = self.eval(t0);
        let p1 = self.eval(t1);
        let closed = vec3::dist(p0, p1) <= crate::tolerances::DIRECTION_TOL;
        let vertices = if closed {
            vec![BrepVertexModel {
                position: p0.to_vec(),
                associative_id: 0,
            }]
        } else {
            vec![
                BrepVertexModel {
                    position: p0.to_vec(),
                    associative_id: 0,
                },
                BrepVertexModel {
                    position: p1.to_vec(),
                    associative_id: 0,
                },
            ]
        };
        let end_vertex = if closed { 0 } else { 1 };
        BrepBodyModel {
            solid: false,
            vertices,
            edges: vec![BrepEdgeModel {
                curve: self.to_brep_curve_definition(),
                start_vertex: 0,
                end_vertex,
                associative_id: 0,
            }],
            faces: Vec::new(),
            lumps: vec![BrepLumpModel {
                shells: Vec::new(),
                wires: vec![BrepWireModel { edges: vec![0] }],
            }],
        }
    }
}

fn invert_arc_length(ts: &[f64], cum: &[f64], target: f64, curve: &NurbsCurve3D) -> f64 {
    let idx = cum.partition_point(|&s| s < target).clamp(1, cum.len() - 1);
    let mut lo = ts[idx - 1];
    let mut hi = ts[idx];
    let base_s = cum[idx - 1];
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        let s = base_s + curve.arc_length_between(ts[idx - 1], mid, 1);
        if s < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn centripetal_parameters(points: &[[f64; 3]]) -> Result<Vec<f64>, String> {
    for (idx, p) in points.iter().enumerate() {
        if p.iter().any(|c| !c.is_finite()) {
            return Err(format!("edit point {idx} has non-finite coordinates {p:?}"));
        }
    }
    let mut chords = Vec::with_capacity(points.len() - 1);
    let mut total = 0.0;
    for (idx, pair) in points.windows(2).enumerate() {
        let d = vec3::dist(pair[0], pair[1]);
        if d <= GEOM_EPS {
            return Err(format!(
                "consecutive edit points {idx} and {} coincide (distance {d})",
                idx + 1
            ));
        }
        let c = d.sqrt();
        chords.push(c);
        total += c;
    }
    let mut params = Vec::with_capacity(points.len());
    params.push(0.0);
    let mut acc = 0.0;
    for c in &chords[..chords.len() - 1] {
        acc += *c;
        params.push(acc / total);
    }
    params.push(1.0);
    Ok(params)
}

fn validate_degree_and_poles(
    degree: usize,
    cvs: &[[f64; 3]],
    weights: Option<&[f64]>,
) -> Result<(), String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
        return Err(format!(
            "NURBS curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if cvs.len() < degree + 1 {
        return Err(format!(
            "NURBS curve of degree {degree} requires at least {} control points, got {}",
            degree + 1,
            cvs.len()
        ));
    }
    if let Some((idx, p)) = cvs
        .iter()
        .enumerate()
        .find(|(_, p)| p.iter().any(|c| !c.is_finite()))
    {
        return Err(format!(
            "control point {idx} has non-finite coordinates {p:?}"
        ));
    }
    if let Some(w) = weights {
        if w.len() != cvs.len() {
            return Err(format!(
                "weights length {} does not match control point count {}",
                w.len(),
                cvs.len()
            ));
        }
        if let Some((idx, &val)) = w
            .iter()
            .enumerate()
            .find(|(_, v)| !v.is_finite() || **v < MIN_WEIGHT)
        {
            return Err(format!(
                "weight {idx} ({val}) must be finite and >= {MIN_WEIGHT}"
            ));
        }
    }
    Ok(())
}

fn validate_knots(knots: &[f64], num_poles: usize, degree: usize) -> Result<(), String> {
    let expected = num_poles + degree + 1;
    if knots.len() != expected {
        return Err(format!(
            "expected {expected} knots (poles + degree + 1), got {}",
            knots.len()
        ));
    }
    if knots.iter().any(|k| !k.is_finite()) {
        return Err("knot vector contains non-finite value".into());
    }
    for pair in knots.windows(2) {
        if pair[1] < pair[0] - GEOM_EPS {
            return Err(format!(
                "knot vector must be non-decreasing ({} followed by {})",
                pair[0], pair[1]
            ));
        }
    }
    if knots[num_poles] <= knots[degree] + GEOM_EPS {
        return Err(format!(
            "knot domain [{}, {}] is degenerate",
            knots[degree], knots[num_poles]
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "curves_tests.rs"]
mod tests;
