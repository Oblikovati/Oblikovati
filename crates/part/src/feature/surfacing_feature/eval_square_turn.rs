// SPDX-License-Identifier: GPL-2.0-only
//! A side of a square surface that leaves its neighbour at an angle (#4405).
//!
//! The side is tangent to a strip in place of the neighbour. The strip starts at the common edge, and
//! its tangent plane is the one of the neighbour, turned about the edge.
use super::{SquareBoundaryConstraint, align::edge_end_param, continuity_rank};
use crate::{
    feature::surfacing_feature::to_edge_side,
    surfacing::{
        ClassAContinuityTolerances, NurbsCurve3D,
        align_rebuild::{insert_curve_knot, surface_align::extract_cross_isoparm},
        curves_math::{greville_abscissae, solve_linear_system_3d},
        fillets_blends::extract_edge_curve,
        primary_surfaces::{NurbsSurfacePatch, basis::collocation_matrix},
        symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};

/// Each refinement divides all spans of the edge.
const REFINEMENTS: usize = 5;
type Side<'a> = (&'a NurbsSurfacePatch, SurfaceBoundaryEdge);

/// The constraint with its neighbour turned by `angle` to the normal of the neighbour.
pub(super) fn turned(
    side: &SquareBoundaryConstraint,
    angle: f64,
) -> Result<SquareBoundaryConstraint, String> {
    if angle == 0.0 {
        return Ok(side.clone());
    }
    if continuity_rank(side.continuity) != 1 {
        let order = side.continuity;
        return Err(format!(
            "tangent angle with {order:?}: expected a tangent boundary"
        ));
    }
    Ok(SquareBoundaryConstraint {
        master_surface: strip((&side.master_surface, side.master_edge), angle)?,
        master_edge: SurfaceBoundaryEdge::VMin,
        ..side.clone()
    })
}

fn strip(side: Side<'_>, angle: f64) -> Result<NurbsSurfacePatch, String> {
    let edge = extract_edge_curve(side.0, to_edge_side(side.1)).map_err(|it| it.to_string())?;
    let mut edge = edge.normalized_domain();
    let most = ClassAContinuityTolerances::default();
    for _ in 0..REFINEMENTS {
        let made = strip_on(side, &edge, angle)?;
        if most.passes_g1(largest_error(side, (&edge, &made), angle)?) {
            return Ok(made);
        }
        edge = with_divided_spans(&edge)?;
    }
    Err(format!(
        "tangent angle of {} degrees: the strip at the neighbour stays more than {} degrees from it",
        angle.to_degrees(),
        most.tangent_deg
    ))
}

/// The strip with the correct direction at each Greville place of `edge`.
fn strip_on(side: Side<'_>, edge: &NurbsCurve3D, angle: f64) -> Result<NurbsSurfacePatch, String> {
    let steps = steps_on(side, edge, angle)?;
    let points = edge.control_points.iter().zip(steps);
    let grid = points.map(|(&at, step)| vec![at, vec3::add(at, step)]);
    let weights = edge.weights.as_ref();
    let weights = weights.map(|all| all.iter().map(|&weight| vec![weight; 2]).collect());
    let (knots, across) = (edge.knots.clone(), vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurfacePatch::new(edge.degree, 1, knots, across, grid.collect(), weights)
        .map_err(|cause| cause.to_string())
}

/// The step from each control point of `edge`.
fn steps_on(side: Side<'_>, edge: &NurbsCurve3D, angle: f64) -> Result<Vec<[f64; 3]>, String> {
    let (count, degree) = (edge.control_points.len(), edge.degree);
    let places = greville_abscissae(count, degree, &edge.knots);
    let mut matrix = collocation_matrix(&places, degree, &edge.knots);
    if let Some(weights) = &edge.weights {
        matrix.iter_mut().for_each(|row| weigh(row, weights));
    }
    let steps = places.iter().map(|&at| step_at(side, at, angle));
    solve_linear_system_3d(matrix, steps.collect::<Result<_, _>>()?)
}

/// The rational basis values of one place.
fn weigh(row: &mut [f64], weights: &[f64]) {
    row.iter_mut()
        .zip(weights)
        .for_each(|(value, weight)| *value *= weight);
    let sum: f64 = row.iter().sum();
    row.iter_mut().for_each(|value| *value /= sum);
}

/// The step from the edge into the strip, which is opposite to the new surface.
fn step_at((surface, side): Side<'_>, at: f64, angle: f64) -> Result<[f64; 3], String> {
    let cross = extract_cross_isoparm(surface, side, at)?;
    let inward = cross.d1(edge_end_param(&cross, side));
    let is_start = matches!(side, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin);
    let inward = vec3::scale(inward, if is_start { 1.0 } else { -1.0 });
    let normal = normal_at(surface, side, at)
        .ok_or_else(|| format!("tangent angle at {at}: the neighbour has no normal there"))?;
    let edge = extract_edge_curve(surface, to_edge_side(side)).map_err(|it| it.to_string())?;
    let along = edge.normalized_domain().d1(at);
    let share = vec3::dot(inward, along) / vec3::dot(along, along);
    let along = vec3::scale(along, share);
    let square = vec3::sub(inward, along);
    let (sine, cosine) = angle.sin_cos();
    let turned = vec3::add(
        vec3::scale(square, cosine),
        vec3::scale(normal, -sine * vec3::norm(square)),
    );
    Ok(vec3::add(along, turned))
}

fn normal_at(surface: &NurbsSurfacePatch, side: SurfaceBoundaryEdge, at: f64) -> Option<[f64; 3]> {
    let ((u0, u1), (v0, v1)) = (surface.u_domain(), surface.v_domain());
    let (u, v) = (u0 + at * (u1 - u0), v0 + at * (v1 - v0));
    match side {
        SurfaceBoundaryEdge::UMin => surface.normal(u0, v),
        SurfaceBoundaryEdge::UMax => surface.normal(u1, v),
        SurfaceBoundaryEdge::VMin => surface.normal(u, v0),
        SurfaceBoundaryEdge::VMax => surface.normal(u, v1),
    }
}

/// The largest angle in degrees between the strip and the wanted direction, halfway between the
/// places that the strip has exactly.
fn largest_error(
    side: Side<'_>,
    (edge, made): (&NurbsCurve3D, &NurbsSurfacePatch),
    angle: f64,
) -> Result<f64, String> {
    let places = greville_abscissae(edge.control_points.len(), edge.degree, &edge.knots);
    let errors = places.windows(2).map(|pair| {
        let at = 0.5 * (pair[0] + pair[1]);
        let wanted = step_at(side, at, angle)?;
        let step = vec3::sub(made.eval(at, 1.0), made.eval(at, 0.0));
        Ok(vec3::dist(step, wanted) / vec3::norm(wanted))
    });
    let errors = errors.collect::<Result<Vec<f64>, String>>()?;
    Ok(errors.into_iter().fold(0.0, f64::max).to_degrees())
}

fn with_divided_spans(edge: &NurbsCurve3D) -> Result<NurbsCurve3D, String> {
    let spans = edge.knots.windows(2).filter(|pair| pair[1] > pair[0]);
    let middles = spans.map(|pair| 0.5 * (pair[0] + pair[1]));
    middles
        .collect::<Vec<_>>()
        .into_iter()
        .try_fold(edge.clone(), |made, at| insert_curve_knot(&made, at, 1))
}
