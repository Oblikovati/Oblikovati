// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing operations: Set Planar, Constant & Variable Surface Offset,
//! and Multi-Surface Draft (Milestone M49 Step 6B-1, #4251, #4252, #4261).

use super::super::{
    curves::NurbsCurve3D,
    fillets_blends::{FlangeDirection, FlangeSpec, SurfaceEdgeSide, build_flange},
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{collocation_matrix, greville_abscissae, solve_linear_system},
        orthogonal_unit, primitive_plane,
    },
    trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;
const SMOOTH_BOUNDARY_SAMPLES: usize = 160;

/// Build a trimmed planar B-Rep sheet body enclosed by a closed planar 3D NURBS curve.
///
/// Verifies closure and planarity against the best-fit PCA/Newell plane within `planarity_tol`,
/// constructs a bounding planar `NurbsSurfacePatch`, projects the boundary into 2D UV space,
/// and trims with `TrimKeepRegion::KeepInside`.
///
/// Example: `let body = set_planar(&closed_circle, 1e-4)?;`
pub fn set_planar(boundary: &NurbsCurve3D, planarity_tol: f64) -> Result<BrepBodyModel, String> {
    if !planarity_tol.is_finite() || planarity_tol <= 0.0 {
        return Err(format!(
            "set_planar planarity_tol ({planarity_tol}) must be finite and > 0"
        ));
    }

    let (t0, t1) = boundary.domain();
    let p_start = boundary.eval(t0);
    let p_end = boundary.eval(t1);
    let closure_gap = vec3::norm(vec3::sub(p_end, p_start));
    let closure_tol = planarity_tol.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    if closure_gap > closure_tol {
        return Err(format!(
            "set_planar boundary curve is not closed: endpoint gap {closure_gap:.3e} > {closure_tol:.3e}"
        ));
    }

    let samples = sample_closed_boundary(boundary)?;
    let (centroid, normal) = best_fit_plane(&samples)?;

    let mut max_dev = 0.0_f64;
    for &p in &samples {
        let dev = vec3::dot(vec3::sub(p, centroid), normal).abs();
        max_dev = max_dev.max(dev);
    }
    if max_dev > planarity_tol {
        return Err(format!(
            "set_planar boundary out-of-plane deviation {max_dev:.3e} exceeds tolerance {planarity_tol:.3e}"
        ));
    }

    let u_axis = orthogonal_unit(normal);
    let v_axis = vec3::normalize(vec3::cross(normal, u_axis), GEOM_EPS)
        .ok_or_else(|| "set_planar failed to construct orthonormal plane frame".to_string())?;

    let mut xy: Vec<[f64; 2]> = Vec::with_capacity(samples.len());
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for &p in &samples {
        let rel = vec3::sub(p, centroid);
        let x = vec3::dot(rel, u_axis);
        let y = vec3::dot(rel, v_axis);
        x_min = x_min.min(x);
        x_max = x_max.max(x);
        y_min = y_min.min(y);
        y_max = y_max.max(y);
        xy.push([x, y]);
    }

    let span_x = x_max - x_min;
    let span_y = y_max - y_min;
    if span_x < crate::tolerances::DIRECTION_TOL || span_y < crate::tolerances::DIRECTION_TOL {
        return Err("set_planar boundary encloses degenerate zero-area region".into());
    }

    let pad = 0.1 * span_x.max(span_y).max(0.1);
    let u0 = x_min - pad;
    let v0 = y_min - pad;
    let width = span_x + 2.0 * pad;
    let height = span_y + 2.0 * pad;

    let origin = vec3::add(
        centroid,
        vec3::add(vec3::scale(u_axis, u0), vec3::scale(v_axis, v0)),
    );
    let plane_patch =
        primitive_plane(origin, u_axis, v_axis, width, height).map_err(|e| e.to_string())?;

    let uv_loop: Vec<[f64; 2]> = xy
        .into_iter()
        .map(|[x, y]| [(x - u0) / width, (y - v0) / height])
        .collect();

    trim_surface_with_uv_loop(&plane_patch, &uv_loop, TrimKeepRegion::KeepInside)
        .map_err(|e| format!("set_planar trim failed: {e}"))
}

/// Offset a NURBS surface along its unit normal by a constant signed `distance` (`cm`).
///
/// Evaluates `S(u_i, v_j) + distance * n(u_i, v_j)` at the Greville abscissae and solves
/// the tensor-product B-spline interpolation system, preserving degrees and knot vectors.
///
/// Example: `let off = offset_surface(&patch, 1.5)?;`
pub fn offset_surface(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, String> {
    if !distance.is_finite() {
        return Err("offset_surface distance must be finite".into());
    }
    variable_offset_surface(patch, [[distance, distance], [distance, distance]])
}

/// Offset a NURBS surface along its unit normal with bilinearly varying `corner_distances`:
/// `corner_distances[0][0]` at `(u_min, v_min)`, `[0][1]` at `(u_min, v_max)`,
/// `[1][0]` at `(u_max, v_min)`, and `[1][1]` at `(u_max, v_max)`.
///
/// Preserves the source patch's U/V degrees and knot vectors via Greville interpolation.
///
/// Example: `let var = variable_offset_surface(&patch, [[0.5, 1.0], [1.5, 2.0]])?;`
pub fn variable_offset_surface(
    patch: &NurbsSurfacePatch,
    corner_distances: [[f64; 2]; 2],
) -> Result<NurbsSurfacePatch, String> {
    for row in &corner_distances {
        for &d in row {
            if !d.is_finite() {
                return Err("variable_offset_surface corner distances must be finite".into());
            }
        }
    }

    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let gu = greville_abscissae(nu, patch.u_degree, &patch.u_knots);
    let gv = greville_abscissae(nv, patch.v_degree, &patch.v_knots);
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let u_span = (u_max - u_min).max(GEOM_EPS);
    let v_span = (v_max - v_min).max(GEOM_EPS);

    let d00 = corner_distances[0][0];
    let d01 = corner_distances[0][1];
    let d10 = corner_distances[1][0];
    let d11 = corner_distances[1][1];

    let mut samples = vec![vec![[0.0; 3]; nv]; nu];
    for (iu, &u) in gu.iter().enumerate() {
        let s = ((u - u_min) / u_span).clamp(0.0, 1.0);
        for (iv, &v) in gv.iter().enumerate() {
            let t = ((v - v_min) / v_span).clamp(0.0, 1.0);
            let dist = (1.0 - s) * (1.0 - t) * d00
                + (1.0 - s) * t * d01
                + s * (1.0 - t) * d10
                + s * t * d11;
            let p = patch.eval(u, v);
            let n = safe_surface_normal(patch, u, v)?;
            samples[iu][iv] = vec3::add(p, vec3::scale(n, dist));
        }
    }

    // Solve tensor-product interpolation: first along U, then along V.
    let mat_u = collocation_matrix(&gu, patch.u_degree, &patch.u_knots);
    let mut mid = vec![vec![[0.0; 3]; nv]; nu];
    for iv in 0..nv {
        let rhs: Vec<[f64; 3]> = (0..nu).map(|iu| samples[iu][iv]).collect();
        let solved = solve_linear_system(mat_u.clone(), rhs).map_err(|e| e.to_string())?;
        for iu in 0..nu {
            mid[iu][iv] = solved[iu];
        }
    }

    let mat_v = collocation_matrix(&gv, patch.v_degree, &patch.v_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for iu in 0..nu {
        let solved =
            solve_linear_system(mat_v.clone(), mid[iu].clone()).map_err(|e| e.to_string())?;
        cv_grid[iu] = solved;
    }

    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        cv_grid,
        None,
    )
    .map_err(|e| e.to_string())
}

/// Build coordinated draft flanges along a multi-surface chain sharing a common die-pull direction.
///
/// Each `(patches[i], edge_sides[i])` produces a draft flange tilted by `draft_angle_deg`
/// from `pull_dir` with ruling length `length` (`cm`).
///
/// Example: `let flanges = multi_surface_draft(&[p0, p1], &[SurfaceEdgeSide::VMax, SurfaceEdgeSide::VMax], [0.,0.,1.], 5.0, 2.0)?;`
pub fn multi_surface_draft(
    patches: &[NurbsSurfacePatch],
    edge_sides: &[SurfaceEdgeSide],
    pull_dir: [f64; 3],
    draft_angle_deg: f64,
    length: f64,
) -> Result<Vec<NurbsSurfacePatch>, String> {
    if patches.is_empty() {
        return Err("multi_surface_draft requires at least one surface patch".into());
    }
    if patches.len() != edge_sides.len() {
        return Err(format!(
            "multi_surface_draft patches length ({}) != edge_sides length ({})",
            patches.len(),
            edge_sides.len()
        ));
    }
    if !pull_dir.iter().all(|c| c.is_finite()) || vec3::norm(pull_dir) <= GEOM_EPS {
        return Err("multi_surface_draft pull_dir must be finite and non-zero".into());
    }

    let mut result = Vec::with_capacity(patches.len());
    for (idx, (patch, &edge)) in patches.iter().zip(edge_sides.iter()).enumerate() {
        let spec = FlangeSpec {
            base_surface: patch.clone(),
            edge,
            direction: FlangeDirection::PullDirection(pull_dir),
            draft_angle_deg,
            length,
            crown: 0.0,
            flip: false,
        };
        let flange = build_flange(&spec)
            .map_err(|e| format!("multi_surface_draft patch[{idx}] failed: {e}"))?;
        result.push(flange);
    }
    Ok(result)
}

fn sample_closed_boundary(boundary: &NurbsCurve3D) -> Result<Vec<[f64; 3]>, String> {
    let mut pts = Vec::new();
    if boundary.degree == 1 && boundary.weights.is_none() {
        for &p in &boundary.control_points {
            if let Some(&prev) = pts.last()
                && vec3::norm(vec3::sub(p, prev)) <= crate::tolerances::SOLVER_RELATIVE_TOL
            {
                continue;
            }
            pts.push(p);
        }
        if pts.len() >= 2
            && vec3::norm(vec3::sub(*pts.last().unwrap(), pts[0]))
                <= crate::tolerances::SOLVER_RELATIVE_TOL
        {
            pts.pop();
        }
    } else {
        let (t0, t1) = boundary.domain();
        for i in 0..SMOOTH_BOUNDARY_SAMPLES {
            let t = t0 + (t1 - t0) * (i as f64) / (SMOOTH_BOUNDARY_SAMPLES as f64);
            let p = boundary.eval(t);
            if let Some(&prev) = pts.last()
                && vec3::norm(vec3::sub(p, prev)) <= crate::tolerances::SOLVER_RELATIVE_TOL
            {
                continue;
            }
            pts.push(p);
        }
    }
    if pts.len() < 3 {
        return Err(format!(
            "set_planar boundary needs at least 3 distinct points, got {}",
            pts.len()
        ));
    }
    Ok(pts)
}

fn best_fit_plane(points: &[[f64; 3]]) -> Result<([f64; 3], [f64; 3]), String> {
    let n = points.len() as f64;
    let mut centroid = [0.0; 3];
    for &p in points {
        centroid[0] += p[0];
        centroid[1] += p[1];
        centroid[2] += p[2];
    }
    centroid = [centroid[0] / n, centroid[1] / n, centroid[2] / n];

    // Newell normal for consistent polygon orientation.
    let mut newell = [0.0; 3];
    for i in 0..points.len() {
        let a = vec3::sub(points[i], centroid);
        let b = vec3::sub(points[(i + 1) % points.len()], centroid);
        newell[0] += (a[1] - b[1]) * (a[2] + b[2]);
        newell[1] += (a[2] - b[2]) * (a[0] + b[0]);
        newell[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }

    // 3x3 symmetric covariance matrix for exact PCA plane normal.
    let mut cov = [[0.0_f64; 3]; 3];
    for &p in points {
        let d = vec3::sub(p, centroid);
        for r in 0..3 {
            for c in 0..3 {
                cov[r][c] += d[r] * d[c];
            }
        }
    }
    let mut normal = smallest_eigenvector_3x3(cov);
    if vec3::norm(normal) <= GEOM_EPS {
        normal = vec3::normalize(newell, GEOM_EPS)
            .ok_or_else(|| "set_planar boundary points are collinear or degenerate".to_string())?;
    } else if vec3::norm(newell) > GEOM_EPS && vec3::dot(normal, newell) < 0.0 {
        normal = vec3::scale(normal, -1.0);
    }
    Ok((centroid, normal))
}

/// Jacobi eigensolver for a 3x3 symmetric matrix, returning the unit eigenvector
/// corresponding to the smallest eigenvalue.
pub(super) fn smallest_eigenvector_3x3(mut a: [[f64; 3]; 3]) -> [f64; 3] {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..24 {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = a[0][1].abs();
        if a[0][2].abs() > max_off {
            p = 0;
            q = 2;
            max_off = a[0][2].abs();
        }
        if a[1][2].abs() > max_off {
            p = 1;
            q = 2;
            max_off = a[1][2].abs();
        }
        if max_off < crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
        let r = 3 - p - q;
        let arp = a[r][p];
        let arq = a[r][q];
        a[r][p] = c * arp - s * arq;
        a[p][r] = a[r][p];
        a[r][q] = s * arp + c * arq;
        a[q][r] = a[r][q];
        for row in &mut v {
            let vp = row[p];
            let vq = row[q];
            row[p] = c * vp - s * vq;
            row[q] = s * vp + c * vq;
        }
    }

    let mut min_idx = 0usize;
    if a[1][1] < a[min_idx][min_idx] {
        min_idx = 1;
    }
    if a[2][2] < a[min_idx][min_idx] {
        min_idx = 2;
    }
    vec3::normalize([v[0][min_idx], v[1][min_idx], v[2][min_idx]], GEOM_EPS)
        .unwrap_or([0.0, 0.0, 1.0])
}

fn safe_surface_normal(patch: &NurbsSurfacePatch, u: f64, v: f64) -> Result<[f64; 3], String> {
    if let Some(n) = patch.normal(u, v) {
        return Ok(n);
    }
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let uc = 0.5 * (u_min + u_max);
    let vc = 0.5 * (v_min + v_max);
    for &eps in &[1e-4, 1e-3, 1e-2] {
        let nu = u + (uc - u) * eps;
        let nv = v + (vc - v) * eps;
        if let Some(n) = patch.normal(nu, nv) {
            return Ok(n);
        }
    }
    Err(format!(
        "surface normal is degenerate near ({u:.4}, {v:.4})"
    ))
}
