// SPDX-License-Identifier: GPL-2.0-only
//! Closed spline loop region recognition and exact Green's-theorem measurement.
use super::{SketchRegionFailure, SketchRegionMeasure, SketchRegionPick};
use crate::kernel::planar_curve::{construct, sketch::resolve_sketch_curve};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchSpline2D};

const SPLINE_REGION_SAMPLES: usize = 1024;

/// Smallest closed spline loop holding `point` (or within `boundary_tolerance` of its curve).
pub(super) fn closed_spline_region_pick_at(
    sketch: &Sketch2D,
    point: [f64; 2],
    boundary_tolerance: f64,
    excluded: &[SketchEntityId],
) -> Result<Option<SketchRegionPick>, SketchRegionFailure> {
    let mut found: Option<SketchRegionPick> = None;
    for spline in sketch.splines() {
        if let Some(pick) =
            try_pick_closed_spline(sketch, spline, point, boundary_tolerance, excluded)?
        {
            keep_smaller_pick(&mut found, pick);
        }
    }
    Ok(found)
}

fn keep_smaller_pick(best: &mut Option<SketchRegionPick>, pick: SketchRegionPick) {
    if best
        .as_ref()
        .is_none_or(|b| pick.measure.area < b.measure.area)
    {
        *best = Some(pick);
    }
}

fn try_pick_closed_spline(
    sketch: &Sketch2D,
    spline: &SketchSpline2D,
    point: [f64; 2],
    boundary_tolerance: f64,
    excluded: &[SketchEntityId],
) -> Result<Option<SketchRegionPick>, SketchRegionFailure> {
    if !is_eligible_closed_spline(sketch, spline, excluded) {
        return Ok(None);
    }
    let ring = sample_closed_spline(sketch, spline.id())?;
    let on_bdy = boundary_tolerance > 0.0 && distance_to_ring(point, &ring) <= boundary_tolerance;
    if ring.len() < 3 || (!point_in_ring(point, &ring) && !on_bdy) {
        return Ok(None);
    }
    Ok(measure_ring_pick(&ring))
}

fn is_eligible_closed_spline(
    sketch: &Sketch2D,
    spline: &SketchSpline2D,
    excluded: &[SketchEntityId],
) -> bool {
    !excluded.contains(&spline.id())
        && !sketch
            .is_explicit_construction(spline.id())
            .unwrap_or(false)
        && is_closed_spline_loop(sketch, spline)
}

fn is_closed_spline_loop(sketch: &Sketch2D, spline: &SketchSpline2D) -> bool {
    let points = spline.points();
    if points.len() < 3 {
        return false;
    }
    if spline.closed() {
        return true;
    }
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return false;
    };
    first == last || endpoints_coincident(sketch, first, last)
}

fn endpoints_coincident(sketch: &Sketch2D, first: SketchEntityId, last: SketchEntityId) -> bool {
    if !points_coincident_constrained(sketch, first, last) {
        return false;
    }
    let (Ok(a), Ok(b)) = (sketch.point(first), sketch.point(last)) else {
        return false;
    };
    (a.position[0] - b.position[0]).hypot(a.position[1] - b.position[1]) <= 1e-4
}

fn points_coincident_constrained(sketch: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    let (mut visited, mut stack) = (vec![a], vec![a]);
    while let Some(current) = stack.pop() {
        for next in coincident_neighbors(sketch, current) {
            if next == b {
                return true;
            }
            if !visited.contains(&next) {
                visited.push(next);
                stack.push(next);
            }
        }
    }
    false
}

fn coincident_neighbors(sketch: &Sketch2D, current: SketchEntityId) -> Vec<SketchEntityId> {
    sketch
        .constraints()
        .iter()
        .filter_map(|c| match c.relation {
            PlanarConstraint::Coincident { points: [p, q] } if p == current => Some(q),
            PlanarConstraint::Coincident { points: [p, q] } if q == current => Some(p),
            _ => None,
        })
        .collect()
}

fn sample_closed_spline(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Result<Vec<[f64; 2]>, SketchRegionFailure> {
    let definition = resolve_sketch_curve(sketch, entity)?;
    let built = construct::build_curve(&definition)
        .map_err(|cause| SketchRegionFailure(format!("spline region curve {entity:?}: {cause}")))?;
    let (first, last) = (built.first_parameter(), built.last_parameter());
    if !first.is_finite() || !last.is_finite() || last <= first {
        return Ok(Vec::new());
    }
    let mut ring = Vec::with_capacity(SPLINE_REGION_SAMPLES);
    for step in 0..SPLINE_REGION_SAMPLES {
        let u = first + (last - first) * (step as f64) / (SPLINE_REGION_SAMPLES as f64);
        let p = built.value(u)?;
        ring.push([p.x(), p.y()]);
    }
    Ok(ring)
}

fn point_in_ring(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let [px, py] = point;
    let mut inside = false;
    let n = ring.len();
    for i in 0..n {
        let [x1, y1] = ring[i];
        let [x2, y2] = ring[(i + 1) % n];
        if (y1 > py) != (y2 > py) {
            let x_cross = x1 + (py - y1) * (x2 - x1) / (y2 - y1);
            if px < x_cross {
                inside = !inside;
            }
        }
    }
    inside
}

fn distance_to_ring(point: [f64; 2], ring: &[[f64; 2]]) -> f64 {
    let n = ring.len();
    let mut best = f64::INFINITY;
    for i in 0..n {
        best = best.min(point_segment_distance(point, ring[i], ring[(i + 1) % n]));
    }
    best
}

fn point_segment_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len_sq = dx * dx + dy * dy;
    if len_sq <= crate::tolerances::SQUARED_LENGTH_TOL {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}

fn measure_ring_pick(ring: &[[f64; 2]]) -> Option<SketchRegionPick> {
    let (twice_area, perimeter, cx_sum, cy_sum, ixx0, iyy0, ixy0) = ring_moments(ring);
    let area = 0.5 * twice_area.abs();
    if area <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let sign = if twice_area >= 0.0 { 1.0 } else { -1.0 };
    let [cx, cy] = [cx_sum, cy_sum].map(|sum| sum / (3.0 * twice_area));
    let inertia = [
        (sign * ixx0 / 12.0) - area * cy * cy,
        (sign * iyy0 / 12.0) - area * cx * cx,
        (sign * ixy0 / 24.0) - area * cx * cy,
    ];
    Some(ring_pick(ring, [area, perimeter, cx, cy], inertia))
}

fn ring_pick(
    ring: &[[f64; 2]],
    [area, perimeter, x, y]: [f64; 4],
    inertia: [f64; 3],
) -> SketchRegionPick {
    let measure = SketchRegionMeasure {
        area,
        perimeter,
        centroid: [x, y],
    };
    SketchRegionPick {
        measure,
        inertia,
        outline: lines_of(ring),
    }
}

/// The lines between the corners of a closed ring.
fn lines_of(ring: &[[f64; 2]]) -> Vec<[[f64; 2]; 2]> {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
}

fn ring_moments(ring: &[[f64; 2]]) -> (f64, f64, f64, f64, f64, f64, f64) {
    let (mut sa2, mut perim, mut cxs, mut cys, mut ixx, mut iyy, mut ixy) =
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for i in 0..ring.len() {
        let ([x0, y0], [x1, y1]) = (ring[i], ring[(i + 1) % ring.len()]);
        let cross = x0 * y1 - x1 * y0;
        sa2 += cross;
        cxs += (x0 + x1) * cross;
        cys += (y0 + y1) * cross;
        ixx += (y0 * y0 + y0 * y1 + y1 * y1) * cross;
        iyy += (x0 * x0 + x0 * x1 + x1 * x1) * cross;
        ixy += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * cross;
        perim += (x1 - x0).hypot(y1 - y0);
    }
    (sa2, perim, cxs, cys, ixx, iyy, ixy)
}
