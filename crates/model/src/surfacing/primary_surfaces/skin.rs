// SPDX-License-Identifier: GPL-2.0-only
//! Skin (multi-section lofted) NURBS surface generation (Piegl & Tiller Section 10.3, #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{averaged_clamped_knots, collocation_matrix, solve_linear_system},
    make_curves_compatible, vec_dist,
};
use crate::surfacing::curves::NurbsCurve3D;

/// Construct a lofted NURBS skin surface interpolating `N >= 2` section curves.
///
/// - For `N == 2`, produces an exact linear ruled surface (`v_degree = 1`).
/// - For `N == 3`, produces a clamped quadratic skinned surface (`v_degree = 2`).
/// - For `N >= 4`, produces a clamped cubic skinned surface (`v_degree = 3`).
///
/// Section curves with differing degrees or knot vectors are made compatible automatically via
/// exact degree elevation and knot refinement, and every input section is interpolated exactly.
///
/// Example:
/// ```ignore
/// let patch = skin_surface(&[section0, section1, section2])?;
/// ```
pub fn skin_surface(sections: &[NurbsCurve3D]) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let k = sections.len();
    if k < 2 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "skin_surface requires at least 2 section curves, got {k}"
        )));
    }
    let compat = make_curves_compatible(sections)?;
    let u_degree = compat[0].degree;
    let u_knots = compat[0].knots.clone();
    let poles_u = compat[0].control_points.len();
    let any_rational = compat.iter().any(|c| c.weights.is_some());

    let v_params = average_chord_v_params(&compat);
    let v_degree = (k - 1).min(3);
    let v_knots = averaged_clamped_knots(&v_params, v_degree);

    if k == 2 {
        return build_ruled_two_section(&compat, u_degree, u_knots, v_knots, any_rational);
    }

    let mat = collocation_matrix(&v_params, v_degree, &v_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; k]; poles_u];
    let mut weights_grid = if any_rational {
        Some(vec![vec![1.0; k]; poles_u])
    } else {
        None
    };

    for iu in 0..poles_u {
        if any_rational {
            let rhs: Vec<[f64; 4]> = compat
                .iter()
                .map(|c| {
                    let p = c.control_points[iu];
                    let w = c.weights.as_ref().map_or(1.0, |ws| ws[iu]);
                    [p[0] * w, p[1] * w, p[2] * w, w]
                })
                .collect();
            let solved = solve_linear_system(mat.clone(), rhs)?;
            for (iv, h) in solved.iter().enumerate() {
                if h[3] <= 1e-12 {
                    return Err(PrimarySurfaceError::DegenerateGeometry(
                        "rational skinning produced non-positive weight".into(),
                    ));
                }
                cv_grid[iu][iv] = [h[0] / h[3], h[1] / h[3], h[2] / h[3]];
                if let Some(ref mut wg) = weights_grid {
                    wg[iu][iv] = h[3];
                }
            }
        } else {
            let rhs: Vec<[f64; 3]> = compat.iter().map(|c| c.control_points[iu]).collect();
            let solved = solve_linear_system(mat.clone(), rhs)?;
            cv_grid[iu] = solved;
        }
    }

    NurbsSurfacePatch::new(u_degree, v_degree, u_knots, v_knots, cv_grid, weights_grid)
}

fn build_ruled_two_section(
    compat: &[NurbsCurve3D],
    u_degree: usize,
    u_knots: Vec<f64>,
    v_knots: Vec<f64>,
    any_rational: bool,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let poles_u = compat[0].control_points.len();
    let mut cv_grid = Vec::with_capacity(poles_u);
    let mut weights_grid = if any_rational {
        Some(Vec::with_capacity(poles_u))
    } else {
        None
    };
    for iu in 0..poles_u {
        cv_grid.push(vec![
            compat[0].control_points[iu],
            compat[1].control_points[iu],
        ]);
        if let Some(ref mut wg) = weights_grid {
            let w0 = compat[0].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            let w1 = compat[1].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            wg.push(vec![w0, w1]);
        }
    }
    NurbsSurfacePatch::new(u_degree, 1, u_knots, v_knots, cv_grid, weights_grid)
}

fn average_chord_v_params(compat: &[NurbsCurve3D]) -> Vec<f64> {
    let k = compat.len();
    let poles_u = compat[0].control_points.len();
    let mut chords = vec![0.0; k - 1];
    let mut total = 0.0;
    for s in 1..k {
        let avg_d: f64 = (0..poles_u)
            .map(|i| vec_dist(compat[s].control_points[i], compat[s - 1].control_points[i]))
            .sum::<f64>()
            / (poles_u as f64);
        chords[s - 1] = avg_d;
        total += avg_d;
    }
    let mut params = vec![0.0; k];
    if total <= 1e-12 {
        for (idx, p) in params.iter_mut().enumerate() {
            *p = (idx as f64) / ((k - 1) as f64);
        }
        return params;
    }
    let mut acc = 0.0;
    for s in 1..(k - 1) {
        acc += chords[s - 1];
        params[s] = acc / total;
    }
    params[k - 1] = 1.0;
    params
}
