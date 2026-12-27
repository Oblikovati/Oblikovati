// SPDX-License-Identifier: GPL-2.0-only
//! P2/P3 curve authoring & editing tools: reverse, fillet, and planarize
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

pub use super::fillet::curve_fillet;
use super::math::{GEOM_EPS, best_fit_plane, validate_point};
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

/// Reverse the parameterization of `curve` (`u' = t_min + t_max - u`, i.e. `1 - u` on `[0, 1]`),
/// preserving exact geometry to `< 1e-12`.
/// Example: `let rev = reverse_curve(&curve);`.
pub fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let (t_min, t_max) = curve.domain();
    let sum = t_min + t_max;
    let mut control_points = curve.control_points.clone();
    control_points.reverse();
    let weights = curve.weights.as_ref().map(|ws| {
        let mut rev = ws.clone();
        rev.reverse();
        rev
    });
    let mut knots: Vec<f64> = curve.knots.iter().rev().map(|&k| sum - k).collect();
    if let Some(first) = knots.first_mut() {
        *first = t_min;
    }
    if let Some(last) = knots.last_mut() {
        *last = t_max;
    }
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

/// Project `curve` control points onto an explicit plane or the best-fit PCA plane.
/// Example: `let flat = planarize_curve(&curve, None, Some([0.0, 0.0, 1.0]))?;`.
pub fn planarize_curve(
    curve: &NurbsCurve3D,
    plane_origin: Option<[f64; 3]>,
    plane_normal: Option<[f64; 3]>,
) -> Result<NurbsCurve3D, String> {
    let (pca_origin, pca_normal) = best_fit_plane(&curve.control_points)?;
    let origin = match plane_origin {
        Some(o) => {
            validate_point(o, "plane_origin")?;
            o
        }
        None => pca_origin,
    };
    let n_hat = match plane_normal {
        Some(n) => {
            validate_point(n, "plane_normal")?;
            vec3::normalize(n, GEOM_EPS)
                .ok_or_else(|| "plane_normal must be non-zero".to_string())?
        }
        None => pca_normal,
    };

    let projected: Vec<[f64; 3]> = curve
        .control_points
        .iter()
        .map(|&p| {
            let d = vec3::dot(vec3::sub(p, origin), n_hat);
            vec3::sub(p, vec3::scale(n_hat, d))
        })
        .collect();
    let mut out = NurbsCurve3D::from_explicit(
        curve.degree,
        projected,
        curve.weights.clone(),
        curve.knots.clone(),
    )?;
    out.periodic = curve.periodic;
    Ok(out)
}
