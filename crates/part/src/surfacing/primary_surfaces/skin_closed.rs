// SPDX-License-Identifier: GPL-2.0-only
//! The rows of a closed skin: a periodic cubic through all sections and back to the first one (#4405).

use super::{NurbsSurfacePatch, PrimarySurfaceError, basis};
use crate::surfacing::curves::NurbsCurve3D;

const DEGREE: usize = 3;

/// The surface through `compat`, whose last section is the first one again. The tangent and the
/// curvature at the seam are the same on both sides.
pub(super) fn closed_skin(
    compat: &[NurbsCurve3D],
    v_params: &[f64],
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let v_knots = clamped_knots(v_params);
    let matrix = periodic_matrix(v_params, &v_knots);
    let sections: Vec<_> = compat.iter().map(NurbsCurve3D::to_homogeneous).collect();
    let rows = (0..sections[0].len()).map(|row| {
        let mut wanted: Vec<_> = sections.iter().map(|poles| poles[row]).collect();
        wanted.extend([[0.0; 4]; 2]);
        basis::solve_linear_system(matrix.clone(), wanted)
    });
    let rows = rows.collect::<Result<Vec<_>, _>>()?;
    patch_of(&compat[0], v_knots, &rows)
}

/// Each section has a knot, thus the spline has two poles more than sections.
fn clamped_knots(v_params: &[f64]) -> Vec<f64> {
    let (first, last) = (v_params[0], v_params[v_params.len() - 1]);
    let mut knots = vec![first; DEGREE];
    knots.extend(v_params);
    knots.extend([last; DEGREE]);
    knots
}

/// One row for each section, then the rows for an equal first and second derivative at the seam.
fn periodic_matrix(v_params: &[f64], knots: &[f64]) -> Vec<Vec<f64>> {
    let poles = v_params.len() + 2;
    let section = |&at: &f64| {
        let mut row = vec![0.0; poles];
        let span = basis::find_span(poles, DEGREE, at, knots);
        let values = basis::basis_functions(span, at, DEGREE, knots);
        row[span - DEGREE..=span].copy_from_slice(&values);
        row
    };
    let mut matrix: Vec<_> = v_params.iter().map(section).collect();
    matrix.extend(seam_rows(v_params));
    matrix
}

fn seam_rows(v_params: &[f64]) -> [Vec<f64>; 2] {
    let (count, poles) = (v_params.len(), v_params.len() + 2);
    let [first, last] = [v_params[0], v_params[count - 1]];
    let from_start = [v_params[1] - first, v_params[2] - first];
    let from_end = [last - v_params[count - 2], last - v_params[count - 3]];
    let mut seam = [vec![0.0; poles], vec![0.0; poles]];
    // The direction along the curve is opposite at the other end, thus the tangents add up.
    add_end(&mut seam, [0, 1, 2], from_start, 1.0);
    add_end(
        &mut seam,
        [1, 2, 3].map(|back| poles - back),
        from_end,
        -1.0,
    );
    seam
}

/// Add the first derivative at a clamped end, away from that end, and `sign` times the second one.
/// `near` and `far` are the distances from the end to the next two knots.
fn add_end(
    [tangent, bend]: &mut [Vec<f64>; 2],
    [end, next, third]: [usize; 3],
    [near, far]: [f64; 2],
    sign: f64,
) {
    let (steep, slow) = (sign / (near * near), sign / (near * far));
    tangent[end] -= 1.0 / near;
    tangent[next] += 1.0 / near;
    bend[end] += steep;
    bend[next] -= steep + slow;
    bend[third] += slow;
}

fn patch_of(
    section: &NurbsCurve3D,
    v_knots: Vec<f64>,
    rows: &[Vec<[f64; 4]>],
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if let Some(pole) = rows.iter().flatten().find(|pole| pole[3] <= 0.0) {
        let reason = format!("closed skin weight {}: expected more than zero", pole[3]);
        return Err(PrimarySurfaceError::DegenerateGeometry(reason));
    }
    let place = |pole: &[f64; 4]| [0, 1, 2].map(|axis| pole[axis] / pole[3]);
    let poles = rows.iter().map(|row| row.iter().map(place).collect());
    let weights = rows.iter().map(|row| row.iter().map(|it| it[3]).collect());
    let weights = section.weights.is_some().then(|| weights.collect());
    let (degree, knots) = (section.degree, section.knots.clone());
    NurbsSurfacePatch::new(degree, DEGREE, knots, v_knots, poles.collect(), weights)
}

#[cfg(test)]
#[path = "skin_closed_tests.rs"]
mod tests;
