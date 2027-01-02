// SPDX-License-Identifier: GPL-2.0-only
//! P2/P3 curve authoring & editing tools: reverse, fillet, and planarize
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

use super::math::{GEOM_EPS, best_fit_plane, orthonormal_basis, validate_point};
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

/// Reverse the parameterization of `curve` (`u' = t_min + t_max - u`, i.e. `1 - u` on `[0, 1]`),
/// preserving exact geometry to `< 1e-12`.
/// Example: `let rev = reverse_curve(&curve);`.
pub fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let (t_min, t_max) = curve.domain();
    let control_points = curve.control_points.iter().rev().copied().collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().rev().copied().collect());
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots: reverse_knots(&curve.knots, t_min, t_max),
        periodic: curve.periodic,
    }
}

fn reverse_knots(knots: &[f64], t_min: f64, t_max: f64) -> Vec<f64> {
    let sum = t_min + t_max;
    let mut rev: Vec<f64> = knots.iter().rev().map(|&k| sum - k).collect();
    if let Some(first) = rev.first_mut() {
        *first = t_min;
    }
    if let Some(last) = rev.last_mut() {
        *last = t_max;
    }
    rev
}

/// Project `curve` control points onto an explicit plane or the best-fit PCA plane. A curve that
/// would become one point is refused.
/// Example: `let flat = planarize_curve(&curve, None, Some([0.0, 0.0, 1.0]))?;`.
pub fn planarize_curve(
    curve: &NurbsCurve3D,
    plane_origin: Option<[f64; 3]>,
    plane_normal: Option<[f64; 3]>,
) -> Result<NurbsCurve3D, String> {
    let (origin, n_hat) = resolve_plane(&curve.control_points, plane_origin, plane_normal)?;
    let proj = |&p: &[f64; 3]| {
        vec3::sub(
            p,
            vec3::scale(n_hat, vec3::dot(vec3::sub(p, origin), n_hat)),
        )
    };
    let projected: Vec<[f64; 3]> = curve.control_points.iter().map(proj).collect();
    refuse_collapse(&curve.control_points, &projected)?;
    let (w, k) = (curve.weights.clone(), curve.knots.clone());
    let mut out = NurbsCurve3D::from_explicit(curve.degree, projected, w, k)?;
    out.periodic = curve.periodic;
    Ok(out)
}

/// Flatten `curve` into the plane that is nearest to it and that contains both of its ends, thus
/// the ends keep their places. A closed curve has one end.
/// Example: `let flat = planarize_with_locked_ends(&curve)?;`.
pub fn planarize_with_locked_ends(curve: &NurbsCurve3D) -> Result<NurbsCurve3D, String> {
    let (start, normal) = plane_with_locked_ends(&curve.control_points)?;
    planarize_curve(curve, Some(start), Some(normal))
}

/// The plane that contains the first and the last point and is nearest to all `points`.
/// Example: `let (start, normal) = plane_with_locked_ends(&points)?;`.
pub(crate) fn plane_with_locked_ends(points: &[[f64; 3]]) -> Result<([f64; 3], [f64; 3]), String> {
    let [Some(&start), Some(&end)] = [points.first(), points.last()] else {
        return Err("planarize: got 0 points, expected at least 2".into());
    };
    let normal = match vec3::normalize(vec3::sub(end, start), GEOM_EPS) {
        Some(axis) => nearest_normal_about(points, start, axis),
        None => normal_at_fixed_point(points, start)?,
    };
    Ok((start, normal))
}

/// The normal of the plane that contains the line through `start` along `axis` and is nearest to
/// `points`. Only the offsets across the line are free, thus the widest direction has a closed form.
fn nearest_normal_about(points: &[[f64; 3]], start: [f64; 3], axis: [f64; 3]) -> [f64; 3] {
    let (u, v) = orthonormal_basis(axis);
    let offsets = points.iter().map(|&point| {
        let offset = vec3::sub(point, start);
        [vec3::dot(offset, u), vec3::dot(offset, v)]
    });
    let [xx, xy, yy] = offsets.fold([0.0; 3], |[xx, xy, yy], [x, y]| {
        [xx + x * x, xy + x * y, yy + y * y]
    });
    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    let widest = vec3::add(vec3::scale(u, angle.cos()), vec3::scale(v, angle.sin()));
    vec3::cross(axis, widest)
}

/// The normal of the nearest plane through `fixed`. The points and their images through `fixed`
/// have their center there, thus the usual fit does not move the plane away from it.
fn normal_at_fixed_point(points: &[[f64; 3]], fixed: [f64; 3]) -> Result<[f64; 3], String> {
    let image = |&point: &[f64; 3]| vec3::sub(vec3::scale(fixed, 2.0), point);
    let both: Vec<_> = points
        .iter()
        .map(image)
        .chain(points.iter().copied())
        .collect();
    best_fit_plane(&both).map(|(_, normal)| normal)
}

/// A line along the plane normal has no length in the plane. The limit is relative to the size of
/// the curve, because both sizes come from the same points.
fn refuse_collapse(points: &[[f64; 3]], projected: &[[f64; 3]]) -> Result<(), String> {
    let [before, after] = [points, projected].map(reach);
    if after > before * GEOM_EPS {
        return Ok(());
    }
    Err(format!(
        "curve would collapse: size {before} cm becomes {after} cm in the plane, expected a curve that is not perpendicular to it"
    ))
}

/// The largest distance from the first point.
fn reach(points: &[[f64; 3]]) -> f64 {
    let from_start = points.iter().map(|&p| vec3::dist(p, points[0]));
    from_start.fold(0.0, f64::max)
}

fn resolve_plane(
    points: &[[f64; 3]],
    plane_origin: Option<[f64; 3]>,
    plane_normal: Option<[f64; 3]>,
) -> Result<([f64; 3], [f64; 3]), String> {
    let (pca_origin, pca_normal) = best_fit_plane(points)?;
    let origin = if let Some(o) = plane_origin {
        validate_point(o, "plane_origin")?;
        o
    } else {
        pca_origin
    };
    let n_hat = resolve_plane_normal(plane_normal, pca_normal)?;
    Ok((origin, n_hat))
}

fn resolve_plane_normal(
    plane_normal: Option<[f64; 3]>,
    fallback: [f64; 3],
) -> Result<[f64; 3], String> {
    let Some(n) = plane_normal else {
        return Ok(fallback);
    };
    validate_point(n, "plane_normal")?;
    vec3::normalize(n, GEOM_EPS).ok_or_else(|| "plane_normal must be non-zero".to_string())
}
