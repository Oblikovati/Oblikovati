// SPDX-License-Identifier: GPL-2.0-only
//! Monorail (parallel-transport frame) and Birail (proportional / non-proportional chord scaling)
//! swept NURBS surface generation with multi-generation curve support (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{
        averaged_clamped_knots, basis_functions, collocation_matrix, find_span, solve_linear_system,
    },
    make_curves_compatible, orthogonal_unit,
    skin::skin_surface,
    vec_add, vec_cross, vec_dot, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::{ContinuityOrder, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

/// Scaling mode for Birail sweeps between two rails (Alias Rail Transform Control, #4251).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RailTransformControl {
    /// Uniform 3D scaling of the generation profile proportional to rail-to-rail chord length.
    #[default]
    Proportional,
    /// Scale only along the rail-to-rail chord axis without distorting orthogonal height.
    NonProportional,
}

/// Full option set for `rail_surface_multi` (Alias Rail parity, #4251).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RailOptions {
    pub transform_control: RailTransformControl,
    pub max_new_spans: usize,
    pub start_continuity: ContinuityOrder,
    pub end_continuity: ContinuityOrder,
}

impl Default for RailOptions {
    fn default() -> Self {
        Self {
            transform_control: RailTransformControl::Proportional,
            max_new_spans: 10,
            start_continuity: ContinuityOrder::G0Position,
            end_continuity: ContinuityOrder::G0Position,
        }
    }
}

/// Sweep a generation `profile` curve along 1 rail (`rail2 == None`, parallel-transport frame)
/// or 2 rails (`rail2 == Some(r2)`, proportional chord scaling between rails), returning a
/// smooth skinned NURBS surface patch.
///
/// Example:
/// ```ignore
/// let mono = rail_surface(&profile, &rail1, None)?;
/// let bi = rail_surface(&profile, &rail1, Some(&rail2))?;
/// ```ignore
pub fn rail_surface(
    profile: &NurbsCurve3D,
    rail1: &NurbsCurve3D,
    rail2: Option<&NurbsCurve3D>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    rail_surface_multi(
        std::slice::from_ref(profile),
        rail1,
        rail2,
        &RailOptions::default(),
    )
}

/// Sweep 1, 2, or more generation curves along 1 rail (`rail_2 == None`) or 2 rails
/// (`rail_2 == Some(r2)`) with `Proportional` or `NonProportional` transform control and
/// span-limit control (`RailOptions`).
///
/// Example:
/// ```ignore
/// let opts = RailOptions { transform_control: RailTransformControl::NonProportional, ..Default::default() };
/// let patch = rail_surface_multi(&[gen0, gen1], &rail1, Some(&rail2), &opts)?;
/// ```ignore
pub fn rail_surface_multi(
    generations: &[NurbsCurve3D],
    rail_1: &NurbsCurve3D,
    rail_2: Option<&NurbsCurve3D>,
    options: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if generations.is_empty() {
        return Err(PrimarySurfaceError::InvalidInput(
            "rail_surface_multi requires at least 1 generation curve".into(),
        ));
    }
    if options.max_new_spans == 0 {
        return Err(PrimarySurfaceError::InvalidInput(
            "rail max_new_spans must be >= 1".into(),
        ));
    }

    let compat_gens = make_curves_compatible(generations)?;
    let r1 = rail_1.normalized_domain();
    validate_generations_on_rail(&compat_gens, &r1)?;
    match rail_2 {
        None => monorail_sweep_multi(&compat_gens, &r1, options),
        Some(r2) => birail_sweep_multi(&compat_gens, &r1, &r2.normalized_domain(), options),
    }
}

/// Closest parameter `v in [0, 1]` and Euclidean distance from `pt` to `rail`.
fn closest_param_on_rail(rail: &NurbsCurve3D, pt: [f64; 3]) -> (f64, f64) {
    let samples = 64usize;
    let mut best_v = 0.0;
    let mut best_d = f64::INFINITY;
    for i in 0..=samples {
        let v = (i as f64) / (samples as f64);
        let d = vec_norm(vec_sub(rail.eval(v), pt));
        if d < best_d {
            best_d = d;
            best_v = v;
        }
    }
    // Golden-section local refinement around `best_v`.
    let step = 1.0 / (samples as f64);
    let mut lo = (best_v - step).max(0.0);
    let mut hi = (best_v + step).min(1.0);
    for _ in 0..16 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        let d1 = vec_norm(vec_sub(rail.eval(m1), pt));
        let d2 = vec_norm(vec_sub(rail.eval(m2), pt));
        if d1 < d2 {
            hi = m2;
            if d1 < best_d {
                best_d = d1;
                best_v = m1;
            }
        } else {
            lo = m1;
            if d2 < best_d {
                best_d = d2;
                best_v = m2;
            }
        }
    }
    (best_v, best_d)
}

/// Validate that every generation curve touches `rail_1` and that multiple generation curves
/// are ordered monotonically along `rail_1`.
fn validate_generations_on_rail(
    generations: &[NurbsCurve3D],
    rail: &NurbsCurve3D,
) -> Result<(), PrimarySurfaceError> {
    const CONTACT_TOL: f64 = 1e-2;
    let mut rail_params = Vec::with_capacity(generations.len());
    for (idx, gen_curve) in generations.iter().enumerate() {
        let (v0, d0) = closest_param_on_rail(rail, gen_curve.eval(0.0));
        let (v1, d1) = closest_param_on_rail(rail, gen_curve.eval(1.0));
        let (v_touch, min_d) = if d0 <= d1 { (v0, d0) } else { (v1, d1) };
        if min_d > CONTACT_TOL {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "generation curve G{} and rail must intersect (minimum gap {min_d:.4} > {CONTACT_TOL})",
                idx + 1
            )));
        }
        rail_params.push(v_touch);
    }
    for i in 1..rail_params.len() {
        if rail_params[i] + 1e-4 < rail_params[i - 1] {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "generation curves are out of order along rail: G{} (v={:.3}) precedes G{} (v={:.3})",
                i + 1,
                rail_params[i],
                i,
                rail_params[i - 1]
            )));
        }
    }
    Ok(())
}

fn station_params_for_rails(
    max_rail_poles: usize,
    gen_count: usize,
    max_new_spans: usize,
) -> Vec<f64> {
    let base = (max_rail_poles * 2 + 1).max(9);
    let cap = max_new_spans.saturating_add(3).max(4);
    let count = base.min(cap).max(gen_count.max(2));
    (0..count)
        .map(|k| (k as f64) / ((count - 1) as f64))
        .collect()
}

fn generation_v_params(gen_count: usize) -> Vec<f64> {
    if gen_count <= 1 {
        vec![0.0]
    } else {
        (0..gen_count)
            .map(|m| (m as f64) / ((gen_count - 1) as f64))
            .collect()
    }
}

/// Merge `stations` and `gen_v` into a sorted deduplicated parameter list and return
/// `(merged, station_indices, gen_indices)`.
fn merge_param_grids(stations: &[f64], gen_v: &[f64]) -> (Vec<f64>, Vec<usize>, Vec<usize>) {
    let mut merged: Vec<f64> = stations.iter().chain(gen_v.iter()).copied().collect();
    merged.sort_by(|a, b| a.total_cmp(b));
    let mut unique: Vec<f64> = Vec::with_capacity(merged.len());
    for v in merged {
        if unique
            .last()
            .is_none_or(|&prev| (v - prev).abs() > crate::tolerances::DIRECTION_TOL)
        {
            unique.push(v);
        }
    }
    let find_idx = |target: f64| -> usize {
        unique
            .iter()
            .position(|&x| (x - target).abs() <= crate::tolerances::DIRECTION_TOL)
            .unwrap_or(0)
    };
    let s_idx = stations.iter().map(|&v| find_idx(v)).collect();
    let g_idx = gen_v.iter().map(|&v| find_idx(v)).collect();
    (unique, s_idx, g_idx)
}

/// Build B-spline blended local CV coordinates at each `v` in `eval_params` from `M` generation
/// local-coordinate arrays at `gen_v`.
fn blend_local_profiles(
    gen_locals: &[Vec<[f64; 3]>],
    gen_v: &[f64],
    eval_params: &[f64],
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let m = gen_locals.len();
    let poles_u = gen_locals[0].len();
    if m == 1 {
        return Ok(vec![gen_locals[0].clone(); eval_params.len()]);
    }
    let degree = (m - 1).min(3);
    let knots = averaged_clamped_knots(gen_v, degree);
    let mat = collocation_matrix(gen_v, degree, &knots);

    let mut solved_per_u = Vec::with_capacity(poles_u);
    for iu in 0..poles_u {
        let rhs: Vec<[f64; 3]> = gen_locals.iter().map(|g| g[iu]).collect();
        solved_per_u.push(solve_linear_system(mat.clone(), rhs)?);
    }

    let mut out = Vec::with_capacity(eval_params.len());
    for &v in eval_params {
        let vc = v.clamp(0.0, 1.0);
        let span = find_span(m, degree, vc, &knots);
        let basis = basis_functions(span, vc, degree, &knots);
        let mut prof = Vec::with_capacity(poles_u);
        for cvs in &solved_per_u {
            let mut acc = [0.0; 3];
            for (a, &na) in basis.iter().enumerate() {
                let p = cvs[span - degree + a];
                acc[0] += na * p[0];
                acc[1] += na * p[1];
                acc[2] += na * p[2];
            }
            prof.push(acc);
        }
        out.push(prof);
    }
    Ok(out)
}

fn monorail_sweep_multi(
    generations: &[NurbsCurve3D],
    rail: &NurbsCurve3D,
    options: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let stations = station_params_for_rails(
        rail.control_points.len(),
        generations.len(),
        options.max_new_spans,
    );
    let gen_v = generation_v_params(generations.len());
    let (merged, s_idx, g_idx) = merge_param_grids(&stations, &gen_v);
    let frames = parallel_transport_frames(rail, &merged, &generations[0])?;

    let mut gen_locals = Vec::with_capacity(generations.len());
    for (g, &fi) in generations.iter().zip(&g_idx) {
        let (o, t, n, b) = frames[fi];
        let local = g
            .control_points
            .iter()
            .map(|&p| {
                let d = vec_sub(p, o);
                [vec_dot(d, t), vec_dot(d, n), vec_dot(d, b)]
            })
            .collect();
        gen_locals.push(local);
    }

    let blended = blend_local_profiles(&gen_locals, &gen_v, &stations)?;
    let template = &generations[0];
    let mut sections = Vec::with_capacity(stations.len());
    for (si, local_prof) in s_idx.iter().zip(&blended) {
        let (origin, t, n, b) = frames[*si];
        let cps = local_prof
            .iter()
            .map(|&[alpha, beta, gamma]| {
                vec_add(
                    origin,
                    vec_add(
                        vec_scale(t, alpha),
                        vec_add(vec_scale(n, beta), vec_scale(b, gamma)),
                    ),
                )
            })
            .collect();
        sections.push(NurbsCurve3D {
            degree: template.degree,
            control_points: cps,
            weights: template.weights.clone(),
            knots: template.knots.clone(),
            periodic: template.periodic,
        });
    }
    skin_surface(&sections)
}

type BirailFrame = ([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64);

fn birail_frames(
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
    params: &[f64],
) -> Result<Vec<BirailFrame>, PrimarySurfaceError> {
    let p1_0 = rail1.eval(params[0]);
    let p2_0 = rail2.eval(params[0]);
    let chord0 = vec_sub(p2_0, p1_0);
    let len0 = vec_norm(chord0);
    if len0 < crate::tolerances::DIRECTION_TOL {
        return Err(PrimarySurfaceError::DegenerateGeometry(
            "birail start points on rail1 and rail2 coincide".into(),
        ));
    }
    let x0 = vec_scale(chord0, 1.0 / len0);
    let tangent_avg = vec_add(rail1.d1(params[0]), rail2.d1(params[0]));
    let z0 = vec_normalize(vec_cross(x0, tangent_avg)).unwrap_or_else(|| orthogonal_unit(x0));
    let y0 = vec_cross(z0, x0);

    let mut out = Vec::with_capacity(params.len());
    out.push((p1_0, x0, y0, z0, len0));
    let mut prev_z = z0;
    for &v in &params[1..] {
        let p1 = rail1.eval(v);
        let p2 = rail2.eval(v);
        let chord = vec_sub(p2, p1);
        let len = vec_norm(chord);
        if len < crate::tolerances::DIRECTION_TOL {
            return Err(PrimarySurfaceError::DegenerateGeometry(format!(
                "birail rails coincide at v={v:.4}"
            )));
        }
        let xk = vec_scale(chord, 1.0 / len);
        let proj = vec_sub(prev_z, vec_scale(xk, vec_dot(prev_z, xk)));
        let zk = vec_normalize(proj).unwrap_or_else(|| orthogonal_unit(xk));
        let yk = vec_cross(zk, xk);
        prev_z = zk;
        out.push((p1, xk, yk, zk, len));
    }
    Ok(out)
}

fn birail_sweep_multi(
    generations: &[NurbsCurve3D],
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
    options: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let max_poles = rail1.control_points.len().max(rail2.control_points.len());
    let stations = station_params_for_rails(max_poles, generations.len(), options.max_new_spans);
    let gen_v = generation_v_params(generations.len());
    let (merged, s_idx, g_idx) = merge_param_grids(&stations, &gen_v);
    let frames = birail_frames(rail1, rail2, &merged)?;

    let proportional = matches!(
        options.transform_control,
        RailTransformControl::Proportional
    );
    let mut gen_locals = Vec::with_capacity(generations.len());
    for (g, &fi) in generations.iter().zip(&g_idx) {
        let (p1, x, y, z, len) = frames[fi];
        let orth_div = if proportional { len } else { 1.0 };
        let local = g
            .control_points
            .iter()
            .map(|&p| {
                let d = vec_sub(p, p1);
                [
                    vec_dot(d, x) / len,
                    vec_dot(d, y) / orth_div,
                    vec_dot(d, z) / orth_div,
                ]
            })
            .collect();
        gen_locals.push(local);
    }

    let blended = blend_local_profiles(&gen_locals, &gen_v, &stations)?;
    let template = &generations[0];
    let mut sections = Vec::with_capacity(stations.len());
    for (si, local_prof) in s_idx.iter().zip(&blended) {
        let (p1, xk, yk, zk, len) = frames[*si];
        let orth_mul = if proportional { len } else { 1.0 };
        let cps = local_prof
            .iter()
            .map(|&[ux, uy, uz]| {
                vec_add(
                    p1,
                    vec_add(
                        vec_scale(xk, ux * len),
                        vec_add(vec_scale(yk, uy * orth_mul), vec_scale(zk, uz * orth_mul)),
                    ),
                )
            })
            .collect();
        sections.push(NurbsCurve3D {
            degree: template.degree,
            control_points: cps,
            weights: template.weights.clone(),
            knots: template.knots.clone(),
            periodic: template.periodic,
        });
    }
    skin_surface(&sections)
}

type FrameStation = ([f64; 3], [f64; 3], [f64; 3], [f64; 3]);

fn parallel_transport_frames(
    rail: &NurbsCurve3D,
    params: &[f64],
    profile: &NurbsCurve3D,
) -> Result<Vec<FrameStation>, PrimarySurfaceError> {
    let mut frames = Vec::with_capacity(params.len());
    let o0 = rail.eval(params[0]);
    let t0 = vec_normalize(rail.d1(params[0])).ok_or_else(|| {
        PrimarySurfaceError::DegenerateGeometry("zero rail tangent at v=0".into())
    })?;
    let prof_chord = vec_sub(profile.eval(1.0), profile.eval(0.0));
    let prof_proj = vec_sub(prof_chord, vec_scale(t0, vec_dot(prof_chord, t0)));
    let mut n_cur = vec_normalize(prof_proj).unwrap_or_else(|| orthogonal_unit(t0));
    let mut b_cur = vec_cross(t0, n_cur);
    let mut t_prev = t0;
    frames.push((o0, t0, n_cur, b_cur));

    for &v in &params[1..] {
        let ok = rail.eval(v);
        let tk = vec_normalize(rail.d1(v)).unwrap_or(t_prev);
        let rot_axis = vec_cross(t_prev, tk);
        let sin_a = vec_norm(rot_axis);
        if sin_a > crate::tolerances::SOLVER_RELATIVE_TOL {
            let axis = vec_scale(rot_axis, 1.0 / sin_a);
            let cos_a = vec_dot(t_prev, tk).clamp(-1.0, 1.0);
            let angle = sin_a.atan2(cos_a);
            n_cur = rotate_about_axis(n_cur, axis, angle);
        }
        // Re-orthogonalize against `tk` to prevent drift.
        n_cur = vec_normalize(vec_sub(n_cur, vec_scale(tk, vec_dot(n_cur, tk))))
            .unwrap_or_else(|| orthogonal_unit(tk));
        b_cur = vec_cross(tk, n_cur);
        t_prev = tk;
        frames.push((ok, tk, n_cur, b_cur));
    }
    Ok(frames)
}

fn rotate_about_axis(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    let term1 = vec_scale(v, c);
    let term2 = vec_scale(vec_cross(axis, v), s);
    let term3 = vec_scale(axis, vec_dot(axis, v) * (1.0 - c));
    vec_add(term1, vec_add(term2, term3))
}
