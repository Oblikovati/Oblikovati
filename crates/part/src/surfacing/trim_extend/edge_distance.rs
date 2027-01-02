// SPDX-License-Identifier: GPL-2.0-only
//! How far a surface continues from a place on it in one direction (#4405).
use super::{
    face_polygons::face_outer_and_holes,
    uv_notch::{edge_split_params, point_on_polygon_boundary},
    uv_poly::{natural_uv_polygon, point_in_polygon},
};
use crate::{
    feature::non_parametric_base::BrepBodyModel, surfacing::primary_surfaces::NurbsSurfacePatch,
    tolerances, vec3,
};

/// A shorter first part (cm) is noise: the start is on an edge, and the boundary of a curved trim is
/// a polygon here.
const NOISE_CM: f64 = tolerances::DEFAULT_MAX_TOL_CM;

/// The distance in cm from `from` to the nearest edge in the direction `towards`, both in the
/// parameters of `patch`. `body` has the trims of the surface. The distance is 0 at an edge, when
/// the surface is on the other side of it.
///
/// # Example
/// `let ahead = distance_to_edge(&patch, None, [0.5, 0.5], [1.0, 0.0]);`
pub(crate) fn distance_to_edge(
    patch: &NurbsSurfacePatch,
    body: Option<&BrepBodyModel>,
    from: [f64; 2],
    towards: [f64; 2],
) -> f64 {
    let way = (from, side_ahead(patch, from, towards));
    let faces = body.map(|body| &body.faces[..]).unwrap_or_default();
    if faces.is_empty() {
        return length_ahead(patch, way, &[natural_uv_polygon(patch).to_vec()]);
    }
    let length = |face| {
        let (outer, holes) = face_outer_and_holes(face, patch);
        length_ahead(patch, way, &[vec![outer], holes].concat())
    };
    faces.iter().map(length).fold(0.0, f64::max)
}

/// The place where a straight way in the parameters leaves the domain of the surface.
pub(crate) fn side_ahead(patch: &NurbsSurfacePatch, from: [f64; 2], towards: [f64; 2]) -> [f64; 2] {
    let domain = [patch.u_domain(), patch.v_domain()];
    let reach = |axis: usize| {
        let (low, high) = domain[axis];
        let end = if towards[axis] < 0.0 { low } else { high };
        match towards[axis] == 0.0 {
            true => f64::INFINITY,
            false => ((end - from[axis]) / towards[axis]).max(0.0),
        }
    };
    let steps = reach(0).min(reach(1));
    let steps = if steps.is_finite() { steps } else { 0.0 };
    [0, 1].map(|axis| from[axis] + steps * towards[axis])
}

/// The length of the first part of the way that is in the face; `loops` has its outer boundary and
/// its holes.
fn length_ahead(
    patch: &NurbsSurfacePatch,
    (from, to): ([f64; 2], [f64; 2]),
    loops: &[Vec<[f64; 2]>],
) -> f64 {
    let at = |t: f64| [0, 1].map(|axis| from[axis] + t * (to[axis] - from[axis]));
    let crossings = loops.iter().flat_map(|it| edge_split_params(from, to, it));
    let mut cuts: Vec<f64> = crossings.chain([0.0, 1.0]).collect();
    cuts.sort_by(f64::total_cmp);
    let length = |[a, b]: &[f64; 2]| {
        let [start, end] = [*a, *b].map(|t| patch.eval(at(t)[0], at(t)[1]));
        vec3::dist(start, end)
    };
    let parts = cuts.array_windows::<2>();
    let parts = parts.skip_while(|part| length(part) < NOISE_CM);
    let inside = parts.take_while(|[a, b]| is_in_face(at(0.5 * (a + b)), loops));
    inside.map(length).sum()
}

fn is_in_face(place: [f64; 2], loops: &[Vec<[f64; 2]>]) -> bool {
    let is_on_edge = loops.iter().any(|it| point_on_polygon_boundary(place, it));
    let around = loops.iter().filter(|it| point_in_polygon(place, it));
    !is_on_edge && around.count() == 1
}

#[cfg(test)]
#[path = "edge_distance_tests.rs"]
mod tests;
