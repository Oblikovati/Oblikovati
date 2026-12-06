// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing operations: Bridge Fillet, Ball Corner, Planarize Hull,
//! and exact NURBS-to-Bézier decomposition (Milestone M49 Step 6B-1, #4251, #4252, #4261).

use super::super::{
    fillets_blends::{
        FreeformBlendSpec, SurfaceEdgeSide, build_freeform_blend, edge_eval::eval_edge_frame,
    },
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{compress_knots, insert_knot_4d},
        orthogonal_unit,
    },
    tool_contract::ContinuityOrder,
};
use super::planar_offset::smallest_eigenvector_3x3;
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;

/// Build a Class-A bridge surface across two disjoint surface edges with automatic
/// edge-direction alignment and verified G0/G1/G2/G3 continuity.
///
/// Example:
/// `let bridge = bridge_fillet(&sa, SurfaceEdgeSide::UMax, &sb, SurfaceEdgeSide::UMin, ContinuityOrder::G2, ContinuityOrder::G2, 1.0, 1.0)?;`
#[allow(clippy::too_many_arguments)]
pub fn bridge_fillet(
    surf_a: &NurbsSurfacePatch,
    edge_a: SurfaceEdgeSide,
    surf_b: &NurbsSurfacePatch,
    edge_b: SurfaceEdgeSide,
    continuity_a: ContinuityOrder,
    continuity_b: ContinuityOrder,
    scale_a: f64,
    scale_b: f64,
) -> Result<NurbsSurfacePatch, String> {
    let a0 = eval_edge_frame(surf_a, edge_a, 0.0)?.point;
    let a1 = eval_edge_frame(surf_a, edge_a, 1.0)?.point;
    let b0 = eval_edge_frame(surf_b, edge_b, 0.0)?.point;
    let b1 = eval_edge_frame(surf_b, edge_b, 1.0)?.point;

    let direct = vec3::norm(vec3::sub(a0, b0)) + vec3::norm(vec3::sub(a1, b1));
    let flipped = vec3::norm(vec3::sub(a0, b1)) + vec3::norm(vec3::sub(a1, b0));
    let flip_edge_b = flipped + crate::tolerances::DIRECTION_TOL < direct;

    let spec = FreeformBlendSpec {
        surface_a: surf_a.clone(),
        edge_a,
        surface_b: surf_b.clone(),
        edge_b,
        continuity_a,
        continuity_b,
        scale_a,
        scale_b,
        crown: 0.0,
        flip_edge_b,
    };
    build_freeform_blend(&spec)
}

/// Build a 3-sided spherical rational Class-A ball corner NURBS patch meeting three fillet
/// boundaries around `(center, radius)`.
///
/// Selects the fillet boundary edge closest to the sphere `(center, radius)` on each of
/// `fillet_a`, `fillet_b`, and `fillet_c`, extracts their three shared spherical corner
/// directions, and constructs an exact rational biquadratic spherical triangle patch
/// (degenerate apex at `v = 1`) whose three boundary arcs lie on the sphere to `< 1e-12`.
///
/// Example: `let corner = ball_corner(&fa, &fb, &fc, [0.0, 0.0, 0.0], 2.0)?;`
pub fn ball_corner(
    fillet_a: &NurbsSurfacePatch,
    fillet_b: &NurbsSurfacePatch,
    fillet_c: &NurbsSurfacePatch,
    center: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, String> {
    if !center.iter().all(|c| c.is_finite()) {
        return Err("ball_corner center must be finite".into());
    }
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err(format!(
            "ball_corner radius ({radius}) must be finite and > 0"
        ));
    }

    let ea = closest_sphere_edge_endpoints(fillet_a, center, radius)?;
    let eb = closest_sphere_edge_endpoints(fillet_b, center, radius)?;
    let ec = closest_sphere_edge_endpoints(fillet_c, center, radius)?;

    let p_ab = closest_endpoint_midpoint(ea, eb);
    let p_bc = closest_endpoint_midpoint(eb, ec);
    let p_ca = closest_endpoint_midpoint(ec, ea);

    let mut u0 = unit_from_center(p_ab, center)?;
    let mut u1 = unit_from_center(p_bc, center)?;
    let u2 = unit_from_center(p_ca, center)?;

    let det = vec3::dot(vec3::cross(u0, u1), u2);
    if det.abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "ball_corner fillet boundaries do not span a non-degenerate spherical triangle".into(),
        );
    }
    if det < 0.0 {
        std::mem::swap(&mut u0, &mut u1);
    }

    let (t01, w01) = great_circle_mid_pole(u0, u1)?;
    let (t02, w02) = great_circle_mid_pole(u0, u2)?;
    let (t12, w12) = great_circle_mid_pole(u1, u2)?;

    let delta_02 = vec3::sub(t02, u0);
    let delta_12 = vec3::sub(t12, u1);
    let t_center = vec3::add(t01, vec3::scale(vec3::add(delta_02, delta_12), 0.5));
    let w_center = (w01 * 0.5 * (w02 + w12)).max(1e-4);

    let to_world = |u: [f64; 3]| vec3::add(center, vec3::scale(u, radius));
    let cv_grid = vec![
        vec![to_world(u0), to_world(t02), to_world(u2)],
        vec![to_world(t01), to_world(t_center), to_world(u2)],
        vec![to_world(u1), to_world(t12), to_world(u2)],
    ];
    let weights = vec![
        vec![1.0, w02, 1.0],
        vec![w01, w_center, w01],
        vec![1.0, w12, 1.0],
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, cv_grid, Some(weights))
        .map_err(|e| e.to_string())
}

/// Project each CV row (`is_u_rows == true`: fixed `iu`, varying `iv`) or each CV column
/// (`is_u_rows == false`: fixed `iv`, varying `iu`) onto its best-fit plane while preserving
/// the row/column endpoints exactly.
///
/// Example: `let smooth = planarize_hull(&patch, true)?;`
pub fn planarize_hull(
    patch: &NurbsSurfacePatch,
    is_u_rows: bool,
) -> Result<NurbsSurfacePatch, String> {
    let nv = patch.poles_v();
    let mut cv_grid = patch.cv_grid.clone();

    if is_u_rows {
        for row in &mut cv_grid {
            planarize_cv_chain(row);
        }
    } else {
        for iv in 0..nv {
            let mut col: Vec<[f64; 3]> = cv_grid.iter().map(|row| row[iv]).collect();
            planarize_cv_chain(&mut col);
            for (row, pt) in cv_grid.iter_mut().zip(col) {
                row[iv] = pt;
            }
        }
    }

    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        cv_grid,
        patch.weights.clone(),
    )
    .map_err(|e| e.to_string())
}

/// Exact knot-insertion decomposition splitting a multi-span `NurbsSurfacePatch` into
/// single-span Bézier patches whose geometry matches the original patch to `< 1e-11`.
///
/// Preserves rational weights if present and returns `spans_u * spans_v` patches in U-major order.
///
/// Example: `let beziers = nurbs_to_bezier_patches(&multi_span_patch)?;`
pub fn nurbs_to_bezier_patches(
    patch: &NurbsSurfacePatch,
) -> Result<Vec<NurbsSurfacePatch>, String> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let is_rational = patch.weights.is_some();

    // 1. Lift CVs to homogeneous 4D coordinates [w*x, w*y, w*z, w].
    let mut pw: Vec<Vec<[f64; 4]>> = Vec::with_capacity(nu);
    for iu in 0..nu {
        let mut row = Vec::with_capacity(nv);
        for iv in 0..nv {
            let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
            let p = patch.cv_grid[iu][iv];
            row.push([p[0] * w, p[1] * w, p[2] * w, w]);
        }
        pw.push(row);
    }

    // 2. Insert every interior U knot up to multiplicity `u_degree`.
    let (unique_u, mults_u) = compress_knots(&patch.u_knots);
    let mut cur_u_knots = patch.u_knots.clone();
    if unique_u.len() > 2 {
        for (&uk, &m) in unique_u
            .iter()
            .zip(&mults_u)
            .skip(1)
            .take(unique_u.len() - 2)
        {
            for _ in m..patch.u_degree {
                let mut next_u_knots = Vec::new();
                let mut new_cols: Vec<Vec<[f64; 4]>> = Vec::with_capacity(nv);
                for iv in 0..nv {
                    let col: Vec<[f64; 4]> = pw.iter().map(|r| r[iv]).collect();
                    let (nk, np) = insert_knot_4d(patch.u_degree, &cur_u_knots, &col, uk);
                    if iv == 0 {
                        next_u_knots = nk;
                    }
                    new_cols.push(np);
                }
                let new_nu = new_cols[0].len();
                let mut next_pw = vec![vec![[0.0; 4]; nv]; new_nu];
                for iv in 0..nv {
                    for iu in 0..new_nu {
                        next_pw[iu][iv] = new_cols[iv][iu];
                    }
                }
                cur_u_knots = next_u_knots;
                pw = next_pw;
            }
        }
    }

    // 3. Insert every interior V knot up to multiplicity `v_degree`.
    let (unique_v, mults_v) = compress_knots(&patch.v_knots);
    let mut cur_v_knots = patch.v_knots.clone();
    if unique_v.len() > 2 {
        for (&vk, &m) in unique_v
            .iter()
            .zip(&mults_v)
            .skip(1)
            .take(unique_v.len() - 2)
        {
            for _ in m..patch.v_degree {
                let mut next_v_knots = Vec::new();
                let mut next_pw: Vec<Vec<[f64; 4]>> = Vec::with_capacity(pw.len());
                for (iu, row) in pw.iter().enumerate() {
                    let (nk, np) = insert_knot_4d(patch.v_degree, &cur_v_knots, row, vk);
                    if iu == 0 {
                        next_v_knots = nk;
                    }
                    next_pw.push(np);
                }
                cur_v_knots = next_v_knots;
                pw = next_pw;
            }
        }
    }

    // 4. Extract each single-span Bézier patch on its exact parameter sub-domain [u_a, u_b] x [v_a, v_b].
    let spans_u = unique_u.len() - 1;
    let spans_v = unique_v.len() - 1;
    let mut result = Vec::with_capacity(spans_u * spans_v);

    for su in 0..spans_u {
        let u_start = su * patch.u_degree;
        let u_a = unique_u[su];
        let u_b = unique_u[su + 1];
        let mut bez_u_knots = vec![u_a; patch.u_degree + 1];
        bez_u_knots.extend(std::iter::repeat_n(u_b, patch.u_degree + 1));

        for sv in 0..spans_v {
            let v_start = sv * patch.v_degree;
            let v_a = unique_v[sv];
            let v_b = unique_v[sv + 1];
            let mut bez_v_knots = vec![v_a; patch.v_degree + 1];
            bez_v_knots.extend(std::iter::repeat_n(v_b, patch.v_degree + 1));

            let mut cv_grid = Vec::with_capacity(patch.u_degree + 1);
            let mut weights = is_rational.then(|| Vec::with_capacity(patch.u_degree + 1));

            for du in 0..=patch.u_degree {
                let mut cv_row = Vec::with_capacity(patch.v_degree + 1);
                let mut w_row = is_rational.then(|| Vec::with_capacity(patch.v_degree + 1));
                for dv in 0..=patch.v_degree {
                    let h = pw[u_start + du][v_start + dv];
                    let w = h[3];
                    if w.abs() <= GEOM_EPS {
                        return Err(
                            "nurbs_to_bezier_patches encountered zero rational weight".into()
                        );
                    }
                    cv_row.push([h[0] / w, h[1] / w, h[2] / w]);
                    if let Some(ref mut wr) = w_row {
                        wr.push(w);
                    }
                }
                cv_grid.push(cv_row);
                if let (Some(wg), Some(wr)) = (weights.as_mut(), w_row) {
                    wg.push(wr);
                }
            }

            let bez = NurbsSurfacePatch::new(
                patch.u_degree,
                patch.v_degree,
                bez_u_knots.clone(),
                bez_v_knots,
                cv_grid,
                weights,
            )
            .map_err(|e| e.to_string())?;
            result.push(bez);
        }
    }

    Ok(result)
}

fn closest_sphere_edge_endpoints(
    patch: &NurbsSurfacePatch,
    center: [f64; 3],
    radius: f64,
) -> Result<([f64; 3], [f64; 3]), String> {
    let sides = [
        SurfaceEdgeSide::UMin,
        SurfaceEdgeSide::UMax,
        SurfaceEdgeSide::VMin,
        SurfaceEdgeSide::VMax,
    ];
    let mut best_score = f64::INFINITY;
    let mut best_ends = ([0.0; 3], [0.0; 3]);
    for side in sides {
        let p0 = eval_edge_frame(patch, side, 0.0)?.point;
        let pm = eval_edge_frame(patch, side, 0.5)?.point;
        let p1 = eval_edge_frame(patch, side, 1.0)?.point;
        let d0 = vec3::norm(vec3::sub(p0, center));
        let dm = vec3::norm(vec3::sub(pm, center));
        let d1 = vec3::norm(vec3::sub(p1, center));
        let radial_err = (d0 - radius).abs() + (dm - radius).abs() + (d1 - radius).abs();
        let score = radial_err + crate::tolerances::GEOMETRIC_COINCIDENCE_TOL * (d0 + dm + d1);
        if score < best_score {
            best_score = score;
            best_ends = (p0, p1);
        }
    }
    Ok(best_ends)
}

fn closest_endpoint_midpoint(ea: ([f64; 3], [f64; 3]), eb: ([f64; 3], [f64; 3])) -> [f64; 3] {
    let pairs = [(ea.0, eb.0), (ea.0, eb.1), (ea.1, eb.0), (ea.1, eb.1)];
    let mut best_dist = f64::INFINITY;
    let mut best_mid = ea.0;
    for (a, b) in pairs {
        let d = vec3::norm(vec3::sub(a, b));
        if d < best_dist {
            best_dist = d;
            best_mid = vec3::scale(vec3::add(a, b), 0.5);
        }
    }
    best_mid
}

fn unit_from_center(p: [f64; 3], center: [f64; 3]) -> Result<[f64; 3], String> {
    vec3::normalize(vec3::sub(p, center), GEOM_EPS)
        .ok_or_else(|| "ball_corner vertex coincides with sphere center".to_string())
}

fn great_circle_mid_pole(ua: [f64; 3], ub: [f64; 3]) -> Result<([f64; 3], f64), String> {
    let cos_th = vec3::dot(ua, ub).clamp(-1.0, 1.0);
    if cos_th < -0.999 {
        return Err("ball_corner arc angle approaches 180 degrees".into());
    }
    let w = ((1.0 + cos_th) * 0.5).sqrt();
    let mid = vec3::scale(vec3::add(ua, ub), 1.0 / (1.0 + cos_th));
    Ok((mid, w))
}

/// Project a chain of CVs onto the best-fit plane containing both endpoints `pts[0]` and `pts[n-1]`.
fn planarize_cv_chain(pts: &mut [[f64; 3]]) {
    let n = pts.len();
    if n <= 2 {
        return;
    }
    let start = pts[0];
    let end = pts[n - 1];
    let chord = vec3::sub(end, start);
    let chord_len = vec3::norm(chord);

    let normal = if chord_len > GEOM_EPS {
        let d = vec3::scale(chord, 1.0 / chord_len);
        let e1 = orthogonal_unit(d);
        let e2 = vec3::normalize(vec3::cross(d, e1), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
        // 2x2 covariance in the subspace orthogonal to `d`.
        let mut s11 = 0.0;
        let mut s12 = 0.0;
        let mut s22 = 0.0;
        for &p in &pts[1..n - 1] {
            let rel = vec3::sub(p, start);
            let x = vec3::dot(rel, e1);
            let y = vec3::dot(rel, e2);
            s11 += x * x;
            s12 += x * y;
            s22 += y * y;
        }
        if s11 + s22 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
            return;
        }
        // Smallest eigenvector of [[s11, s12], [s12, s22]] is the plane normal orthogonal to `d`.
        let angle = 0.5 * (2.0 * s12).atan2(s11 - s22);
        // Principal axis is (cos(angle), sin(angle)); normal is (-sin(angle), cos(angle)).
        let nx = -angle.sin();
        let ny = angle.cos();
        vec3::normalize(
            vec3::add(vec3::scale(e1, nx), vec3::scale(e2, ny)),
            GEOM_EPS,
        )
        .unwrap_or(e2)
    } else {
        let mut cov = [[0.0_f64; 3]; 3];
        for &p in pts.iter() {
            let rel = vec3::sub(p, start);
            for r in 0..3 {
                for c in 0..3 {
                    cov[r][c] += rel[r] * rel[c];
                }
            }
        }
        smallest_eigenvector_3x3(cov)
    };

    for p in &mut pts[1..n - 1] {
        let dist = vec3::dot(vec3::sub(*p, start), normal);
        *p = vec3::sub(*p, vec3::scale(normal, dist));
    }
}
