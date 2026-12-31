// SPDX-License-Identifier: GPL-2.0-only
//! Close the small gaps between the ordered sides of a boundary loop (#4251).

use super::BoundaryLoopEdge;
use crate::{
    features::wire_helpers::wire_err,
    surfacing::{NurbsCurve3D, primary_surfaces::coons::COONS_CORNER_TOLERANCE},
    vec3,
};
use oblikovati_foundation::DomainError;

/// Close small endpoint gaps along an ordered boundary loop without disturbing exact curves.
pub(in crate::features) fn close_loop_edges(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    let n = edges.len();
    if n < 3 {
        return Ok(edges);
    }
    let starts = loop_corner_midpoints(&edges);
    edges
        .into_iter()
        .enumerate()
        .map(|(k, e)| close_single_edge(e, starts[k], starts[(k + 1) % n], label))
        .collect()
}

fn close_single_edge(
    mut edge: BoundaryLoopEdge,
    start: [f64; 3],
    end: [f64; 3],
    label: &str,
) -> Result<BoundaryLoopEdge, DomainError> {
    let (curve, shifted) = blend_curve_endpoints(&edge.curve, start, end, label)?;
    edge.curve = curve;
    if shifted {
        if let Some(adj) = edge.adjacent.as_mut() {
            adj.geom_ref = None;
        }
        edge.geom_ref = None;
    }
    Ok(edge)
}

fn loop_corner_midpoints(edges: &[BoundaryLoopEdge]) -> Vec<[f64; 3]> {
    let n = edges.len();
    (0..n)
        .map(|k| {
            let prev_end = edges[(k + n - 1) % n].curve.eval(1.0);
            vec3::lerp(prev_end, edges[k].curve.eval(0.0), 0.5)
        })
        .collect()
}

fn blend_curve_endpoints(
    curve: &NurbsCurve3D,
    target_start: [f64; 3],
    target_end: [f64; 3],
    label: &str,
) -> Result<(NurbsCurve3D, bool), DomainError> {
    let ds = vec3::sub(target_start, curve.eval(0.0));
    let de = vec3::sub(target_end, curve.eval(1.0));
    if vec3::norm(ds) <= COONS_CORNER_TOLERANCE && vec3::norm(de) <= COONS_CORNER_TOLERANCE {
        return Ok((curve.clone(), false));
    }
    let pts = linear_shift_cvs(&curve.control_points, ds, de);
    let (w, k) = (curve.weights.clone(), curve.knots.clone());
    let blended =
        NurbsCurve3D::from_explicit(curve.degree, pts, w, k).map_err(|e| wire_err(label, e))?;
    Ok((blended, true))
}

fn linear_shift_cvs(cvs: &[[f64; 3]], ds: [f64; 3], de: [f64; 3]) -> Vec<[f64; 3]> {
    let last = cvs.len().saturating_sub(1).max(1) as f64;
    cvs.iter()
        .enumerate()
        .map(|(i, &p)| {
            let t = (i as f64) / last;
            vec3::add(p, vec3::add(vec3::scale(ds, 1.0 - t), vec3::scale(de, t)))
        })
        .collect()
}
