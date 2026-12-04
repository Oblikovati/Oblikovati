// SPDX-License-Identifier: GPL-2.0-only
//! Monorail (parallel-transport frame) and Birail (proportional chord scaling) swept
//! NURBS surface generation (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, orthogonal_unit, skin::skin_surface, vec_add,
    vec_cross, vec_dot, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::curves::NurbsCurve3D;

/// Sweep a generation `profile` curve along 1 rail (`rail2 == None`, parallel-transport frame)
/// or 2 rails (`rail2 == Some(r2)`, proportional chord scaling between rails), returning a
/// smooth skinned NURBS surface patch.
///
/// Example:
/// ```ignore
/// let mono = rail_surface(&profile, &rail1, None)?;
/// let bi = rail_surface(&profile, &rail1, Some(&rail2))?;
/// ```
pub fn rail_surface(
    profile: &NurbsCurve3D,
    rail1: &NurbsCurve3D,
    rail2: Option<&NurbsCurve3D>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let prof = profile.normalized_domain();
    let r1 = rail1.normalized_domain();
    match rail2 {
        None => monorail_sweep(&prof, &r1),
        Some(r2) => birail_sweep(&prof, &r1, &r2.normalized_domain()),
    }
}

fn monorail_sweep(
    profile: &NurbsCurve3D,
    rail: &NurbsCurve3D,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let station_count = (rail.control_points.len() * 2 + 1).max(9);
    let params: Vec<f64> = (0..station_count)
        .map(|k| (k as f64) / ((station_count - 1) as f64))
        .collect();

    let frames = parallel_transport_frames(rail, &params, profile)?;
    let (o0, t0, n0, b0) = frames[0];

    let local_coords: Vec<[f64; 3]> = profile
        .control_points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, o0);
            [vec_dot(d, t0), vec_dot(d, n0), vec_dot(d, b0)]
        })
        .collect();

    let mut sections = Vec::with_capacity(station_count);
    for (origin, t, n, b) in frames {
        let cps: Vec<[f64; 3]> = local_coords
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
            degree: profile.degree,
            control_points: cps,
            weights: profile.weights.clone(),
            knots: profile.knots.clone(),
            periodic: profile.periodic,
        });
    }
    skin_surface(&sections)
}

fn birail_sweep(
    profile: &NurbsCurve3D,
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let max_poles = rail1.control_points.len().max(rail2.control_points.len());
    let station_count = (max_poles * 2 + 1).max(9);
    let params: Vec<f64> = (0..station_count)
        .map(|k| (k as f64) / ((station_count - 1) as f64))
        .collect();

    let p1_0 = rail1.eval(0.0);
    let p2_0 = rail2.eval(0.0);
    let chord0 = vec_sub(p2_0, p1_0);
    let len0 = vec_norm(chord0);
    if len0 < 1e-9 {
        return Err(PrimarySurfaceError::DegenerateGeometry(
            "birail start points on rail1 and rail2 coincide".into(),
        ));
    }
    let x0 = vec_scale(chord0, 1.0 / len0);
    let tangent_avg = vec_add(rail1.d1(0.0), rail2.d1(0.0));
    let z0 = vec_normalize(vec_cross(x0, tangent_avg)).unwrap_or_else(|| orthogonal_unit(x0));
    let y0 = vec_cross(z0, x0);

    let local_norm: Vec<[f64; 3]> = profile
        .control_points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, p1_0);
            [
                vec_dot(d, x0) / len0,
                vec_dot(d, y0) / len0,
                vec_dot(d, z0) / len0,
            ]
        })
        .collect();

    let mut sections = Vec::with_capacity(station_count);
    let mut prev_z = z0;
    for &v in &params {
        let p1 = rail1.eval(v);
        let p2 = rail2.eval(v);
        let chord = vec_sub(p2, p1);
        let len = vec_norm(chord);
        if len < 1e-9 {
            return Err(PrimarySurfaceError::DegenerateGeometry(format!(
                "birail rails coincide at v={v:.4}"
            )));
        }
        let xk = vec_scale(chord, 1.0 / len);
        let proj = vec_sub(prev_z, vec_scale(xk, vec_dot(prev_z, xk)));
        let zk = vec_normalize(proj).unwrap_or_else(|| orthogonal_unit(xk));
        let yk = vec_cross(zk, xk);
        prev_z = zk;

        let cps: Vec<[f64; 3]> = local_norm
            .iter()
            .map(|&[ux, uy, uz]| {
                vec_add(
                    p1,
                    vec_scale(
                        vec_add(
                            vec_scale(xk, ux),
                            vec_add(vec_scale(yk, uy), vec_scale(zk, uz)),
                        ),
                        len,
                    ),
                )
            })
            .collect();
        sections.push(NurbsCurve3D {
            degree: profile.degree,
            control_points: cps,
            weights: profile.weights.clone(),
            knots: profile.knots.clone(),
            periodic: profile.periodic,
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
        if sin_a > 1e-10 {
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
