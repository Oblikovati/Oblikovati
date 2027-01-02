// SPDX-License-Identifier: GPL-2.0-only
//! Align one end of a free curve to the mirror image of the same curve (#4405).
//!
//! The end of a curve has the same condition as one CV column across the side of a surface.
use super::{
    edge_continuity::{SurfaceEdgeContinuityReport, merge_junction_max, zero_continuity_report},
    surface_align_helpers::{boundary_derivative_matrix, continuity_rank},
    symmetry_align::SymmetryAlign,
};
use crate::{
    surfacing::{
        blend_curve::{CurveEnd, measure_curve_junction_continuity},
        curves::NurbsCurve3D,
        symmetry::{SurfaceBoundaryEdge, SymmetryPlane},
    },
    vec3,
};

/// The end of `curve` that is nearest to the plane.
///
/// # Example
/// `let end = nearest_end(&curve, &plane); // CurveEnd::Start`
pub fn nearest_end(curve: &NurbsCurve3D, plane: &SymmetryPlane) -> CurveEnd {
    let (first, last) = curve.domain();
    let gap = |at: f64| plane.height(curve.eval(at)).abs();
    match gap(last) < gap(first) {
        true => CurveEnd::End,
        false => CurveEnd::Start,
    }
}

/// Align `end` of `curve` to its image in the plane. The side in `align` has no effect.
///
/// # Example
/// `let aligned = align_curve_to_mirror(&curve, CurveEnd::Start, &align)?;`
pub fn align_curve_to_mirror(
    curve: &NurbsCurve3D,
    end: CurveEnd,
    align: &SymmetryAlign,
) -> Result<NurbsCurve3D, String> {
    let Some(rank) = continuity_rank(align.continuity) else {
        return Ok(curve.clone());
    };
    let places = places_from(curve, end, rank)?;
    let count = curve.control_points.len();
    let basis = boundary_derivative_matrix(curve.degree, &curve.knots, count, side(end), rank)?;
    let column: Vec<_> = places.iter().map(|at| curve.control_points[*at]).collect();
    let mut aligned = curve.clone();
    for (at, cv) in places.into_iter().zip(align.solve_column(&column, &basis)?) {
        aligned.control_points[at] = cv;
    }
    Ok(aligned)
}

/// The derivative matrix needs only the start or the end of the parameter.
const fn side(end: CurveEnd) -> SurfaceBoundaryEdge {
    match end {
        CurveEnd::Start => SurfaceBoundaryEdge::UMin,
        CurveEnd::End => SurfaceBoundaryEdge::UMax,
    }
}

/// The CVs that the continuity needs, the one at `end` first.
fn places_from(curve: &NurbsCurve3D, end: CurveEnd, rank: usize) -> Result<Vec<usize>, String> {
    let (count, degree) = (curve.control_points.len(), curve.degree);
    if curve.periodic {
        return Err("a closed curve has no end: expected an open curve".into());
    }
    if degree < rank || count <= rank {
        return Err(format!(
            "insufficient free CVs: {} for the continuity, the curve has {count} with degree {degree}",
            rank + 1
        ));
    }
    let places = (0..=rank).map(|depth| match end {
        CurveEnd::Start => depth,
        CurveEnd::End => count - 1 - depth,
    });
    places.map(|at| with_unit_weight(curve, at)).collect()
}

fn with_unit_weight(curve: &NurbsCurve3D, at: usize) -> Result<usize, String> {
    match curve.weights.as_ref().map_or(1.0, |all| all[at]) {
        1.0 => Ok(at),
        weight => Err(format!(
            "CV {at} has the weight {weight}: expected 1 in each CV near the plane"
        )),
    }
}

/// Measure the joint between `end` of `curve` and its image.
///
/// # Example
/// `let joint = measure_mirrored_end(&aligned, CurveEnd::Start, &plane);`
pub fn measure_mirrored_end(
    curve: &NurbsCurve3D,
    end: CurveEnd,
    plane: &SymmetryPlane,
) -> SurfaceEdgeContinuityReport {
    let mut image = curve.clone();
    for cv in &mut image.control_points {
        *cv = vec3::sub(*cv, vec3::scale(plane.normal, 2.0 * plane.height(*cv)));
    }
    let mut report = zero_continuity_report(1);
    let joint = measure_curve_junction_continuity(&image, end, curve, end);
    merge_junction_max(&mut report, &joint);
    report
}

#[cfg(test)]
#[path = "symmetry_align_curve_tests.rs"]
mod tests;
