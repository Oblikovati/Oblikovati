// SPDX-License-Identifier: GPL-2.0-only
//! A Loft section that is a closed loop of a 3D sketch (#4430).
use crate::{
    feature::sketch_prism::SketchDirectedCurve, sketch::SketchEntityId,
    spatial_sketch::SpatialSketch, tolerances::PLANARITY_SEW_TOL,
};
use oblikovati_sketch::SketchPlane;

/// The curves of a loop in the order of its boundary; `true` for a curve from end to start.
type Sides = [(SketchEntityId, bool)];

/// The current loop with its plane and its size.
pub struct SpatialLoftLoop<'a> {
    pub sketch: &'a SpatialSketch,
    pub plane: SketchPlane,
    pub center: [f64; 3],
    pub diagonal: f64,
}

/// The curves of a loop as a boundary of the recipe.
pub(crate) fn loop_boundary(sides: &Sides) -> Vec<SketchDirectedCurve> {
    let member = |&(curve, reversed)| SketchDirectedCurve { curve, reversed };
    sides.iter().map(member).collect()
}

/// Find the plane of the loop. A change of the sketch can open the loop, and then it is refused.
pub(super) fn resolve_loop<'a>(
    sketch: &'a SpatialSketch,
    boundary: &[SketchDirectedCurve],
) -> Result<SpatialLoftLoop<'a>, String> {
    let known = sketch.closed_loops();
    let found = known
        .iter()
        .find(|found| same_curves(&found.boundary, boundary));
    let found = found.ok_or_else(|| {
        format!(
            "Loft section {boundary:?}: expected a closed loop of the 3D sketch {:?}, which has {}",
            sketch.id(),
            known.len()
        )
    })?;
    match boundary {
        [only] if sketch.circle(only.curve).is_some() => circle_loop(sketch, only.curve),
        _ => line_loop(sketch, &found.boundary, found.normal),
    }
}

fn same_curves(sides: &Sides, boundary: &[SketchDirectedCurve]) -> bool {
    let has = |member: &SketchDirectedCurve| sides.iter().any(|side| side.0 == member.curve);
    sides.len() == boundary.len() && boundary.iter().all(has)
}

fn circle_loop(sketch: &SpatialSketch, id: SketchEntityId) -> Result<SpatialLoftLoop<'_>, String> {
    let circle = sketch
        .circle(id)
        .ok_or_else(|| format!("no circle {id:?}"))?;
    Ok(SpatialLoftLoop {
        sketch,
        plane: plane_of(circle.center, circle.x_axis, circle.normal)?,
        center: circle.center,
        diagonal: circle.radius * std::f64::consts::SQRT_2 * 2.0,
    })
}

fn line_loop<'a>(
    sketch: &'a SpatialSketch,
    sides: &Sides,
    normal: [f64; 3],
) -> Result<SpatialLoftLoop<'a>, String> {
    let corners = corners(sketch, sides)?;
    require_flat(sketch, &corners, normal)?;
    let first_side = subtract(corners[1], corners[0]);
    let [low, high] = [f64::min, f64::max].map(|pick| limit(&corners, pick));
    Ok(SpatialLoftLoop {
        sketch,
        plane: plane_of(corners[0], first_side, normal)?,
        center: std::array::from_fn(|axis| f64::midpoint(low[axis], high[axis])),
        diagonal: subtract(high, low).into_iter().fold(0.0, f64::hypot),
    })
}

fn require_flat(
    sketch: &SpatialSketch,
    corners: &[[f64; 3]],
    normal: [f64; 3],
) -> Result<(), String> {
    let off = corners.iter().map(|at| height(*at, corners[0], normal));
    let off = off.fold(0.0, f64::max);
    if off <= PLANARITY_SEW_TOL {
        return Ok(());
    }
    Err(format!(
        "Loft section in the 3D sketch {:?}: expected a flat loop, but a corner is {off} cm from its plane",
        sketch.id()
    ))
}

/// The low or the high corner of the box around the loop.
fn limit(corners: &[[f64; 3]], pick: fn(f64, f64) -> f64) -> [f64; 3] {
    let grow = |sum: [f64; 3], at: &[f64; 3]| std::array::from_fn(|i| pick(sum[i], at[i]));
    corners.iter().fold(corners[0], grow)
}

/// The start of each side.
fn corners(sketch: &SpatialSketch, sides: &Sides) -> Result<Vec<[f64; 3]>, String> {
    let corner = |&(id, reversed): &(SketchEntityId, bool)| {
        let line = sketch.line(id)?;
        let (start, end) = sketch.line_endpoints(line)?;
        Some(if reversed { end } else { start })
    };
    let corners: Option<Vec<_>> = sides.iter().map(corner).collect();
    corners.ok_or_else(|| format!("Loft section {sides:?}: expected straight lines"))
}

fn plane_of(origin: [f64; 3], x: [f64; 3], normal: [f64; 3]) -> Result<SketchPlane, String> {
    let y = std::array::from_fn(|i| {
        normal[(i + 1) % 3] * x[(i + 2) % 3] - normal[(i + 2) % 3] * x[(i + 1) % 3]
    });
    let plane = SketchPlane::from_directions(origin, x, y, Default::default());
    plane.map_err(|cause| format!("plane of a 3D loop: {cause}"))
}

fn height(at: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> f64 {
    let along = subtract(at, origin).into_iter().zip(normal);
    along.map(|(part, way)| part * way).sum::<f64>().abs()
}

fn subtract(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| left[axis] - right[axis])
}

#[cfg(test)]
#[path = "sketch_loft_loop_tests.rs"]
mod tests;
