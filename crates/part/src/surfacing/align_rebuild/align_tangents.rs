// SPDX-License-Identifier: GPL-2.0-only
//! The lengths of the tangents across an aligned edge, which can be different at its two ends
//! (#4405).
use super::{
    align_both::AlignSide, align_options::AlignSurfaceOptions, align_structure::through_places,
    curve_math::compress_knots, surface_align::Joint, surface_align_helpers::edge_layout,
    surface_align_refine::transform_surface_curves,
};
use crate::{
    surfacing::{
        curves_validate::MAX_DEGREE, fit_axis::FitAxis, primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge, tool_contract::ContinuityOrder,
    },
    vec3,
};

/// The line from the edge to the second CV row at one end of the aligned part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentLine {
    /// The place on the edge (cm).
    pub base: [f64; 3],
    /// The step to the second CV row for the scale 1 (cm).
    pub step: [f64; 3],
    pub scale: f64,
}

/// The tangents at the start and at the end of the aligned part. An alignment of the position only
/// has none.
///
/// # Example
/// `let lines = tangent_lines([(&fixed, UMax), (&moved, UMin)], order, options)?;`
pub fn tangent_lines(
    sides: [AlignSide<'_>; 2],
    order: ContinuityOrder,
    options: AlignSurfaceOptions,
) -> Result<Vec<TangentLine>, String> {
    let joint = Joint::prepared(sides, order, options)?;
    let Some(joint) = joint.filter(|joint| joint.rank > 0) else {
        return Ok(Vec::new());
    };
    let speed = joint.derivative_matrix()?[1][1];
    let targets = joint.targets(&joint.part.ends(), &[1.0; 2])?;
    let line = |(target, scale): (Vec<[f64; 3]>, f64)| TangentLine {
        base: target[0],
        step: vec3::scale(target[1], 1.0 / speed),
        scale,
    };
    let ends = targets.into_iter().zip(options.tangent_scales());
    Ok(ends.map(line).collect())
}

/// Raise the degree along the edge when the scale changes there. The tangent is then the product of
/// a tangent of the fixed surface and a linear function, and each derivative has one factor more.
pub(super) fn with_scale_degree(
    work: NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    (rank, options): (usize, AlignSurfaceOptions),
) -> Result<NurbsSurfacePatch, String> {
    let [start, end] = options.tangent_scales();
    let (.., degree, knots, _) = edge_layout(&work, edge);
    let raise = rank.min(MAX_DEGREE.saturating_sub(degree));
    if start == end || raise == 0 {
        return Ok(work);
    }
    let axis = raised_axis(knots, degree, raise);
    let is_u = matches!(edge, SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax);
    let (u, v) = match is_u {
        true => (axis.degree, work.v_degree),
        false => (work.u_degree, axis.degree),
    };
    transform_surface_curves(&work, is_u, u, v, |curve| through_places(curve, &axis))
}

/// Each knot gets the same number of copies as the degree, thus the surface is as smooth as before
/// there.
fn raised_axis(knots: &[f64], degree: usize, raise: usize) -> FitAxis {
    let (unique, counts) = compress_knots(knots);
    let copies = unique.into_iter().zip(counts);
    let knots: Vec<_> = copies
        .flat_map(|(knot, count)| std::iter::repeat_n(knot, count + raise))
        .collect();
    FitAxis::new(degree + raise, &knots)
}

#[cfg(test)]
#[path = "align_tangents_tests.rs"]
mod tests;
