// SPDX-License-Identifier: GPL-2.0-only
use super::options::{SketchPatternBoundaryInclusion, SketchRectangularPatternBoundary};
use crate::sketch::{Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

const BOUNDARY_EPS: f64 = 1e-6;

/// Evaluate which grid indices are excluded by `boundary` for the given seed and offsets.
pub fn compute_boundary_excluded(
    sketch: &Sketch2D,
    seed: &[SketchEntityId],
    boundary: &SketchRectangularPatternBoundary,
    offsets: &[([u32; 2], [f64; 2])],
) -> BTreeSet<[u32; 2]> {
    let mut excluded = BTreeSet::new();
    if boundary.regions.is_empty() {
        return excluded;
    }
    for &(index, offset) in offsets {
        if !occurrence_included(sketch, seed, boundary, offset) {
            excluded.insert(index);
        }
    }
    excluded
}

/// Returns true if a seed occurrence translated by `offset` satisfies `boundary`.
pub fn occurrence_included(
    sketch: &Sketch2D,
    seed: &[SketchEntityId],
    boundary: &SketchRectangularPatternBoundary,
    offset: [f64; 2],
) -> bool {
    if boundary.regions.is_empty() {
        return true;
    }
    match boundary.inclusion {
        SketchPatternBoundaryInclusion::OccurrenceBasePoints => {
            let Some(base) = boundary.base_point else {
                return false;
            };
            let pt = [base[0] + offset[0], base[1] + offset[1]];
            point_in_any_region(sketch, &boundary.regions, pt)
        }
        SketchPatternBoundaryInclusion::Centroids => {
            let Some(centroid) = seed_centroid(sketch, seed) else {
                return false;
            };
            let pt = [centroid[0] + offset[0], centroid[1] + offset[1]];
            point_in_any_region(sketch, &boundary.regions, pt)
        }
        SketchPatternBoundaryInclusion::Geometry => {
            let samples = seed_geometry_samples(sketch, seed);
            if samples.is_empty() {
                return false;
            }
            samples.into_iter().all(|p| {
                point_in_any_region(
                    sketch,
                    &boundary.regions,
                    [p[0] + offset[0], p[1] + offset[1]],
                )
            })
        }
    }
}

/// Detect the closed boundary region containing `entity` (a circle or a closed loop of lines).
pub fn detect_boundary_region(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Option<Vec<SketchEntityId>> {
    if sketch.circle(entity).is_ok() {
        return Some(vec![entity]);
    }
    if sketch.line(entity).is_ok() {
        return detect_closed_line_loop(sketch, entity);
    }
    None
}

fn detect_closed_line_loop(
    sketch: &Sketch2D,
    start: SketchEntityId,
) -> Option<Vec<SketchEntityId>> {
    let mut adjacency: BTreeMap<SketchEntityId, Vec<SketchEntityId>> = BTreeMap::new();
    for line in sketch.lines() {
        adjacency
            .entry(line.endpoints[0])
            .or_default()
            .push(line.id);
        adjacency
            .entry(line.endpoints[1])
            .or_default()
            .push(line.id);
    }
    let start_line = sketch.line(start).ok()?;
    let mut visited = BTreeSet::new();
    visited.insert(start);
    let mut loop_ids = vec![start];
    let mut current_pt = start_line.endpoints[1];
    let target_pt = start_line.endpoints[0];
    for _ in 0..64 {
        if current_pt == target_pt && loop_ids.len() >= 3 {
            return Some(loop_ids);
        }
        let next = adjacency
            .get(&current_pt)?
            .iter()
            .copied()
            .find(|id| !visited.contains(id))?;
        let line = sketch.line(next).ok()?;
        visited.insert(next);
        loop_ids.push(next);
        current_pt = if line.endpoints[0] == current_pt {
            line.endpoints[1]
        } else {
            line.endpoints[0]
        };
    }
    None
}

pub fn point_in_any_region(
    sketch: &Sketch2D,
    regions: &[Vec<SketchEntityId>],
    point: [f64; 2],
) -> bool {
    regions
        .iter()
        .any(|region| point_in_region(sketch, region, point))
}

fn point_in_region(sketch: &Sketch2D, region: &[SketchEntityId], point: [f64; 2]) -> bool {
    if region.len() == 1
        && let Ok(circle) = sketch.circle(region[0])
        && let Ok(center) = sketch.point(circle.center)
    {
        let dist = (point[0] - center.position[0]).hypot(point[1] - center.position[1]);
        return dist <= circle.radius + BOUNDARY_EPS;
    }
    let polygon = region_polygon(sketch, region);
    if polygon.len() < 3 {
        return false;
    }
    point_in_polygon(point, &polygon)
}

fn region_polygon(sketch: &Sketch2D, region: &[SketchEntityId]) -> Vec<[f64; 2]> {
    let mut ordered = Vec::new();
    let Some(&first_id) = region.first() else {
        return ordered;
    };
    let Ok(first_line) = sketch.line(first_id) else {
        return ordered;
    };
    let Ok(p0) = sketch.point(first_line.endpoints[0]) else {
        return ordered;
    };
    ordered.push(p0.position);
    let mut current_pt = first_line.endpoints[1];
    let mut used = BTreeSet::new();
    used.insert(first_id);
    for _ in 1..region.len() {
        let Ok(pt) = sketch.point(current_pt) else {
            break;
        };
        ordered.push(pt.position);
        let next = region.iter().copied().find(|id| {
            !used.contains(id)
                && sketch
                    .line(*id)
                    .is_ok_and(|l| l.endpoints[0] == current_pt || l.endpoints[1] == current_pt)
        });
        let Some(next_id) = next else {
            break;
        };
        used.insert(next_id);
        let Ok(line) = sketch.line(next_id) else {
            break;
        };
        current_pt = if line.endpoints[0] == current_pt {
            line.endpoints[1]
        } else {
            line.endpoints[0]
        };
    }
    ordered
}

fn point_in_polygon(point: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    for i in 0..n {
        let a = polygon[i];
        let b = polygon[(i + 1) % n];
        if point_to_segment_dist(point, a, b) <= BOUNDARY_EPS {
            return true;
        }
        let intersects = ((a[1] > point[1]) != (b[1] > point[1]))
            && (point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]);
        if intersects {
            inside = !inside;
        }
    }
    inside
}

fn point_to_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= crate::tolerances::SQUARED_LENGTH_TOL {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    let proj = [a[0] + t * dx, a[1] + t * dy];
    (p[0] - proj[0]).hypot(p[1] - proj[1])
}

fn seed_centroid(sketch: &Sketch2D, seed: &[SketchEntityId]) -> Option<[f64; 2]> {
    let mut sum = [0.0, 0.0];
    let mut count = 0usize;
    for &id in seed {
        if let Ok(circle) = sketch.circle(id)
            && let Ok(center) = sketch.point(circle.center)
        {
            sum[0] += center.position[0];
            sum[1] += center.position[1];
            count += 1;
        } else if let Ok(line) = sketch.line(id)
            && let (Ok(a), Ok(b)) = (
                sketch.point(line.endpoints[0]),
                sketch.point(line.endpoints[1]),
            )
        {
            sum[0] += 0.5 * (a.position[0] + b.position[0]);
            sum[1] += 0.5 * (a.position[1] + b.position[1]);
            count += 1;
        } else if let Ok(point) = sketch.point(id) {
            sum[0] += point.position[0];
            sum[1] += point.position[1];
            count += 1;
        }
    }
    (count > 0).then(|| [sum[0] / count as f64, sum[1] / count as f64])
}

fn seed_geometry_samples(sketch: &Sketch2D, seed: &[SketchEntityId]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for &id in seed {
        if let Ok(circle) = sketch.circle(id)
            && let Ok(center) = sketch.point(circle.center)
        {
            out.push(center.position);
            for i in 0..32 {
                let angle = std::f64::consts::TAU * (i as f64) / 32.0;
                out.push([
                    center.position[0] + circle.radius * angle.cos(),
                    center.position[1] + circle.radius * angle.sin(),
                ]);
            }
        } else if let Ok(line) = sketch.line(id)
            && let (Ok(a), Ok(b)) = (
                sketch.point(line.endpoints[0]),
                sketch.point(line.endpoints[1]),
            )
        {
            for i in 0..=16 {
                let t = (i as f64) / 16.0;
                out.push([
                    a.position[0] + t * (b.position[0] - a.position[0]),
                    a.position[1] + t * (b.position[1] - a.position[1]),
                ]);
            }
        } else if let Ok(point) = sketch.point(id) {
            out.push(point.position);
        }
    }
    out
}
