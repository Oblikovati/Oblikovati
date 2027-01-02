// SPDX-License-Identifier: GPL-2.0-only
//! How far the curves of a body are from the surfaces of another body (#4405).
use super::{
    body_queries::{collect_unique_shapes, face_curves::closest_on_face},
    curve_projection::space_curve,
};
use crate::{surfacing::NurbsCurve3D, vec3};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;

/// The places of one span of a curve where the gap is measured.
const SPAN_CHECKS: usize = 8;

/// The largest distance in cm from the edges of `curves` to the nearest surface of `target`.
///
/// A surface continues past the trims of its face, thus a later trim does not change the gap.
///
/// # Example
/// `let gap = largest_gap(&curve_body, &surface_body)?;`
pub(crate) fn largest_gap(curves: &Shape, target: &Shape) -> Result<f64, String> {
    let faces = collect_unique_shapes(target, ShapeEnum::Face, ShapeEnum::Shape)?;
    let edges = collect_unique_shapes(curves, ShapeEnum::Edge, ShapeEnum::Shape)?;
    if faces.is_empty() || edges.is_empty() {
        let (faces, edges) = (faces.len(), edges.len());
        return Err(format!(
            "gap of {edges} curves and {faces} faces: expected one or more of each"
        ));
    }
    let mut gaps = edges.iter().map(|edge| curve_gap(edge, &faces));
    gaps.try_fold(0.0, |largest, gap| Ok(f64::max(largest, gap?)))
}

fn curve_gap(edge: &Shape, faces: &[Shape]) -> Result<f64, String> {
    let places = places_on(&space_curve(edge)?);
    let mut gaps = places.iter().map(|at| place_gap(*at, faces));
    gaps.try_fold(0.0, |largest, gap| Ok(f64::max(largest, gap?)))
}

/// A face has no nearest point for a place on its axis, and then a different face gives the gap.
fn place_gap(at: [f64; 3], faces: &[Shape]) -> Result<f64, String> {
    let feet = faces
        .iter()
        .filter_map(|face| closest_on_face(face, &[at]).ok());
    let gaps = feet.flatten().map(|foot| vec3::dist(at, foot));
    let least = gaps.min_by(f64::total_cmp);
    least.ok_or_else(|| format!("point {at:?}: expected a nearest point on one face or more"))
}

fn places_on(curve: &NurbsCurve3D) -> Vec<[f64; 3]> {
    let (start, end) = curve.domain();
    let spans = curve
        .control_points
        .len()
        .saturating_sub(curve.degree)
        .max(1);
    let count = spans * SPAN_CHECKS;
    let at = |index: usize| start + (end - start) * index as f64 / count as f64;
    (0..=count).map(|index| curve.eval(at(index))).collect()
}

#[cfg(test)]
#[path = "curve_face_gap_tests.rs"]
mod tests;
