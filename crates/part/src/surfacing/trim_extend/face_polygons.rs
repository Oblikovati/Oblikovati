// SPDX-License-Identifier: GPL-2.0-only
//! The boundaries of a trimmed face as polygons in the parameters of its surface (#4253, #4405).
use super::{
    trim::orient_uv_polygon,
    uv_poly::{natural_uv_polygon, pop_closing_dup, push_dedup},
};
use crate::{
    feature::non_parametric_base::{BrepFaceModel, BrepLoopModel, BsplineCurve2dModel},
    surfacing::{
        fit_axis::FitAxis, primary_surfaces::NurbsSurfacePatch, section_along_rail::weighted_place,
    },
};

/// The straight parts of a curved edge in a polygon.
const CURVE_PARTS: usize = 64;

fn extract_loop_uv_polygon(lp: &BrepLoopModel) -> Option<Vec<[f64; 2]>> {
    let mut pts = Vec::with_capacity(lp.uses.len());
    for edge in &lp.uses {
        for at in places_before_end(edge.pcurve.as_ref()?, edge.opposed)? {
            push_dedup(&mut pts, at);
        }
    }
    pop_closing_dup(&mut pts);
    (pts.len() >= 3).then_some(pts)
}

/// The places of one edge without its end, which is the start of the next edge. A curved edge gives
/// places on its curve: its poles are beside it (#4405).
fn places_before_end(curve: &BsplineCurve2dModel, is_opposed: bool) -> Option<Vec<[f64; 2]>> {
    let poles = curve.poles.iter().map(|pole| [pole.x, pole.y]);
    let mut places: Vec<_> = match curve.degree {
        ..=1 => poles.collect(),
        _ => sampled_curve(curve)?,
    };
    if is_opposed {
        places.reverse();
    }
    places.pop();
    Some(places)
}

fn sampled_curve(curve: &BsplineCurve2dModel) -> Option<Vec<[f64; 2]>> {
    let weights = curve
        .weights
        .clone()
        .unwrap_or_else(|| vec![1.0; curve.poles.len()]);
    let poles = curve.poles.iter().zip(weights);
    let axis = FitAxis::new(usize::try_from(curve.degree).ok()?, &curve.knots);
    let poles: Vec<_> = poles.map(|(at, w)| [at.x * w, at.y * w, 0.0, w]).collect();
    let (first, last) = (curve.knots.first()?, curve.knots.last()?);
    let place = |step: usize| {
        let t = first + (last - first) * step as f64 / CURVE_PARTS as f64;
        let [u, v, _, w] = weighted_place(&axis, &poles, t);
        [u / w, v / w]
    };
    Some((0..=CURVE_PARTS).map(place).collect())
}

/// The outer boundary of `face`, against the clock, and its holes.
pub(super) fn face_outer_and_holes(
    face: &BrepFaceModel,
    patch: &NurbsSurfacePatch,
) -> (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>) {
    let natural = natural_uv_polygon(patch).to_vec();
    let outer = face
        .loops
        .first()
        .and_then(extract_loop_uv_polygon)
        .map_or(natural, |p| orient_uv_polygon(&p, true));
    let holes = face
        .loops
        .iter()
        .skip(1)
        .filter_map(extract_loop_uv_polygon)
        .map(|p| orient_uv_polygon(&p, false))
        .collect();
    (outer, holes)
}

#[cfg(test)]
#[path = "face_polygons_tests.rs"]
mod tests;
