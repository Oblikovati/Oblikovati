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
        if excluded.contains(&spline.id())
            || sketch
                .is_explicit_construction(spline.id())
                .unwrap_or(false)
            || !is_closed_spline_loop(sketch, spline)
        {
            continue;
        }
        let ring = sample_closed_spline(sketch, spline.id())?;
        if ring.len() < 3 {
            continue;
        }
        let inside = point_in_ring(point, &ring);
        let on_boundary =
            boundary_tolerance > 0.0 && distance_to_ring(point, &ring) <= boundary_tolerance;
        if !inside && !on_boundary {
            continue;
        }
        let Some(pick) = measure_ring_pick(&ring) else {
            continue;
        };
        if found
            .as_ref()
            .is_none_or(|best| pick.measure.area < best.measure.area)
        {
            found = Some(pick);
        }
    }
    Ok(found)
}

fn is_closed_spline_loop(sketch: &Sketch2D, spline: &SketchSpline2D) -> bool {
    if spline.closed() {
        return spline.points().len() >= 3;
    }
    let points = spline.points();
    if points.len() < 3 {
        return false;
    }
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return false;
    };
    if first == last {
        return true;
    }
    if !points_coincident_constrained(sketch, first, last) {
        return false;
    }
    let (Ok(a), Ok(b)) = (sketch.point(first), sketch.point(last)) else {
        return false;
    };
    (a.position[0] - b.position[0]).hypot(a.position[1] - b.position[1]) <= 1e-4
}

fn points_coincident_constrained(sketch: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    let mut visited = vec![a];
    let mut stack = vec![a];
    while let Some(current) = stack.pop() {
        for constraint in sketch.constraints() {
            let PlanarConstraint::Coincident { points: [p, q] } = constraint.relation else {
                continue;
            };
            let next = if p == current {
                q
            } else if q == current {
                p
            } else {
                continue;
            };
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
    let n = ring.len();
    let mut twice_area = 0.0_f64;
    let mut cx_sum = 0.0_f64;
    let mut cy_sum = 0.0_f64;
    let mut ixx0 = 0.0_f64;
    let mut iyy0 = 0.0_f64;
    let mut ixy0 = 0.0_f64;
    let mut perimeter = 0.0_f64;
    for i in 0..n {
        let [x0, y0] = ring[i];
        let [x1, y1] = ring[(i + 1) % n];
        let cross = x0 * y1 - x1 * y0;
        twice_area += cross;
        cx_sum += (x0 + x1) * cross;
        cy_sum += (y0 + y1) * cross;
        ixx0 += (y0 * y0 + y0 * y1 + y1 * y1) * cross;
        iyy0 += (x0 * x0 + x0 * x1 + x1 * x1) * cross;
        ixy0 += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * cross;
        perimeter += (x1 - x0).hypot(y1 - y0);
    }
    let area = 0.5 * twice_area.abs();
    if area <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let sign = if twice_area >= 0.0 { 1.0 } else { -1.0 };
    let denom = 3.0 * twice_area;
    let cx = cx_sum / denom;
    let cy = cy_sum / denom;
    let ixx = (sign * ixx0 / 12.0) - area * cy * cy;
    let iyy = (sign * iyy0 / 12.0) - area * cx * cx;
    let ixy = (sign * ixy0 / 24.0) - area * cx * cy;
    let step = (n / 64).max(1);
    let mut coarse = Vec::new();
    for idx in (0..n).step_by(step) {
        coarse.push(ring[idx]);
    }
    let m = coarse.len();
    let triangles = (0..m)
        .map(|i| [[cx, cy], coarse[i], coarse[(i + 1) % m]])
        .collect();
    Some(SketchRegionPick {
        measure: SketchRegionMeasure {
            area,
            perimeter,
            centroid: [cx, cy],
        },
        inertia: [ixx, iyy, ixy],
        triangles,
    })
}
