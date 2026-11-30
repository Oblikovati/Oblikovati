// SPDX-License-Identifier: GPL-2.0-only
//! Pure 2D geometry helpers for Sketch Offset chain detection, distance, and mitered plans.
use crate::sketch_offset_geom::{
    distance_to_ellipse, intersect_lines, point_to_segment_distance, segments_intersect,
    unit_tangent_normal,
};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use std::collections::VecDeque;

const CONNECT_TOL_CM: f64 = 1e-5;
const MIN_OFFSET_CM: f64 = 1e-6;
const MIN_EXTENT_CM: f64 = 1e-4;

/// Computed offset geometry ready for preview or commit.
#[derive(Clone, Debug)]
pub enum SketchOffsetPlan {
    Circle {
        source: SketchEntityId,
        center: [f64; 2],
        radius: f64,
        inward: bool,
        distance: f64,
    },
    Ellipse {
        source: SketchEntityId,
        center: [f64; 2],
        major_axis: [f64; 2],
        radii: [f64; 2],
        inward: bool,
        distance: f64,
    },
    Lines {
        segments: Vec<OffsetLineSegment>,
        closed: bool,
        distance: f64,
        sign: f64,
    },
}

/// One offset line segment paired with its source line.
#[derive(Clone, Copy, Debug)]
pub struct OffsetLineSegment {
    pub source: SketchEntityId,
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub orig_start: [f64; 2],
    pub orig_end: [f64; 2],
}

/// Return the curve selection for clicking `seed` given `loop_select`.
pub fn offset_chain_for_seed(
    geometry: &Sketch2D,
    seed: SketchEntityId,
    loop_select: bool,
) -> Vec<SketchEntityId> {
    if geometry.circle(seed).is_ok() || geometry.ellipse(seed).is_ok() {
        return vec![seed];
    }
    if geometry.line(seed).is_err() {
        return Vec::new();
    }
    if !loop_select {
        return vec![seed];
    }
    let mut visited = vec![seed];
    let mut queue = VecDeque::from([seed]);
    while let Some(current) = queue.pop_front() {
        for line in geometry.lines() {
            if visited.contains(&line.id) {
                continue;
            }
            if lines_connected(geometry, current, line.id) {
                visited.push(line.id);
                queue.push_back(line.id);
            }
        }
    }
    visited
}

/// True when `candidate` can be added to an in-progress Loop-Select-off chain.
pub fn can_append_to_offset_chain(
    geometry: &Sketch2D,
    existing: &[SketchEntityId],
    candidate: SketchEntityId,
) -> bool {
    if existing.contains(&candidate) {
        return false;
    }
    if existing.is_empty() {
        return geometry.line(candidate).is_ok()
            || geometry.circle(candidate).is_ok()
            || geometry.ellipse(candidate).is_ok();
    }
    if geometry.line(candidate).is_err() {
        return false;
    }
    existing
        .iter()
        .any(|&other| geometry.line(other).is_ok() && lines_connected(geometry, other, candidate))
}

/// Compute the positive perpendicular distance (cm) from `pointer` to `curves`.
pub fn pointer_offset_distance(
    geometry: &Sketch2D,
    curves: &[SketchEntityId],
    pointer: [f64; 2],
) -> Option<f64> {
    let &first = curves.first()?;
    if let Ok(circle) = geometry.circle(first) {
        let center = geometry.point(circle.center).ok()?.position;
        let dist = (pointer[0] - center[0]).hypot(pointer[1] - center[1]);
        return Some((dist - circle.radius).abs());
    }
    if let Ok(ellipse) = geometry.ellipse(first) {
        let center = geometry.point(ellipse.center()).ok()?.position;
        return Some(distance_to_ellipse(
            pointer,
            center,
            ellipse.major_axis(),
            ellipse.radii(),
        ));
    }
    let mut best = f64::INFINITY;
    for &id in curves {
        let Ok(line) = geometry.line(id) else {
            continue;
        };
        let (Ok(a), Ok(b)) = (
            geometry.point(line.endpoints[0]),
            geometry.point(line.endpoints[1]),
        ) else {
            continue;
        };
        let d = point_to_segment_distance(pointer, a.position, b.position);
        if d < best {
            best = d;
        }
    }
    best.is_finite().then_some(best)
}

/// Compute a validated offset plan, returning `None` when distance or geometry is invalid/collapsed.
pub fn plan_sketch_offset(
    geometry: &Sketch2D,
    curves: &[SketchEntityId],
    distance_cm: f64,
    side_point: [f64; 2],
) -> Option<SketchOffsetPlan> {
    if !distance_cm.is_finite() || distance_cm <= MIN_OFFSET_CM {
        return None;
    }
    let &first = curves.first()?;
    if let Ok(circle) = geometry.circle(first) {
        return plan_circle_offset(geometry, circle.id, distance_cm, side_point);
    }
    if let Ok(ellipse) = geometry.ellipse(first) {
        return plan_ellipse_offset(geometry, ellipse.id(), distance_cm, side_point);
    }
    plan_line_chain_offset(geometry, curves, distance_cm, side_point)
}

fn plan_circle_offset(
    geometry: &Sketch2D,
    id: SketchEntityId,
    distance: f64,
    side_point: [f64; 2],
) -> Option<SketchOffsetPlan> {
    let circle = geometry.circle(id).ok()?;
    let center = geometry.point(circle.center).ok()?.position;
    let dist = (side_point[0] - center[0]).hypot(side_point[1] - center[1]);
    let inward = dist < circle.radius;
    let radius = if inward {
        circle.radius - distance
    } else {
        circle.radius + distance
    };
    if !radius.is_finite() || radius <= MIN_EXTENT_CM {
        return None;
    }
    Some(SketchOffsetPlan::Circle {
        source: id,
        center,
        radius,
        inward,
        distance,
    })
}

fn plan_ellipse_offset(
    geometry: &Sketch2D,
    id: SketchEntityId,
    distance: f64,
    side_point: [f64; 2],
) -> Option<SketchOffsetPlan> {
    let ellipse = geometry.ellipse(id).ok()?;
    let center = geometry.point(ellipse.center()).ok()?.position;
    let axis = ellipse.major_axis();
    let [a, b] = ellipse.radii();
    let dx = side_point[0] - center[0];
    let dy = side_point[1] - center[1];
    let local_x = dx * axis[0] + dy * axis[1];
    let local_y = -dx * axis[1] + dy * axis[0];
    let norm = (local_x / a).hypot(local_y / b);
    let inward = norm < 1.0;
    let radii = if inward {
        [a - distance, b - distance]
    } else {
        [a + distance, b + distance]
    };
    if radii.iter().any(|r| !r.is_finite() || *r <= MIN_EXTENT_CM) {
        return None;
    }
    Some(SketchOffsetPlan::Ellipse {
        source: id,
        center,
        major_axis: axis,
        radii,
        inward,
        distance,
    })
}

#[derive(Clone, Copy)]
struct OrientedSeg {
    id: SketchEntityId,
    start_id: SketchEntityId,
    end_id: SketchEntityId,
    start: [f64; 2],
    end: [f64; 2],
}

fn plan_line_chain_offset(
    geometry: &Sketch2D,
    curves: &[SketchEntityId],
    distance: f64,
    side_point: [f64; 2],
) -> Option<SketchOffsetPlan> {
    let ordered = order_line_chain(geometry, curves)?;
    if ordered.is_empty() {
        return None;
    }
    let closed = ordered.len() >= 3
        && points_connected(geometry, ordered.last()?.end_id, ordered.first()?.start_id);
    let sign = chain_offset_sign(&ordered, side_point)?;
    let n = ordered.len();
    let mut dirs = Vec::with_capacity(n);
    let mut normals = Vec::with_capacity(n);
    for seg in &ordered {
        let (t, nrm) = unit_tangent_normal(seg.start, seg.end)?;
        dirs.push(t);
        normals.push(nrm);
    }
    let shifted_pt = |i: usize, base: [f64; 2]| -> [f64; 2] {
        [
            base[0] + sign * distance * normals[i][0],
            base[1] + sign * distance * normals[i][1],
        ]
    };
    let mut new_starts = vec![[0.0; 2]; n];
    let mut new_ends = vec![[0.0; 2]; n];
    if n == 1 {
        new_starts[0] = shifted_pt(0, ordered[0].start);
        new_ends[0] = shifted_pt(0, ordered[0].end);
    } else {
        for i in 0..n {
            let next = (i + 1) % n;
            if !closed && i + 1 == n {
                new_ends[i] = shifted_pt(i, ordered[i].end);
                continue;
            }
            let p_i = shifted_pt(i, ordered[i].end);
            let p_next = shifted_pt(next, ordered[next].start);
            let joint = intersect_lines(p_i, dirs[i], p_next, dirs[next]).unwrap_or(p_i);
            new_ends[i] = joint;
            new_starts[next] = joint;
        }
        if !closed {
            new_starts[0] = shifted_pt(0, ordered[0].start);
        }
    }
    let mut segments = Vec::with_capacity(n);
    for i in 0..n {
        let vx = new_ends[i][0] - new_starts[i][0];
        let vy = new_ends[i][1] - new_starts[i][1];
        if !vx.is_finite() || !vy.is_finite() {
            return None;
        }
        let proj = vx * dirs[i][0] + vy * dirs[i][1];
        if proj <= MIN_EXTENT_CM {
            return None;
        }
        segments.push(OffsetLineSegment {
            source: ordered[i].id,
            start: new_starts[i],
            end: new_ends[i],
            orig_start: ordered[i].start,
            orig_end: ordered[i].end,
        });
    }
    if has_non_adjacent_intersection(&segments, closed) {
        return None;
    }
    Some(SketchOffsetPlan::Lines {
        segments,
        closed,
        distance,
        sign,
    })
}

fn order_line_chain(geometry: &Sketch2D, curves: &[SketchEntityId]) -> Option<Vec<OrientedSeg>> {
    let mut pool = Vec::with_capacity(curves.len());
    for &id in curves {
        let line = geometry.line(id).ok()?;
        let a = geometry.point(line.endpoints[0]).ok()?.position;
        let b = geometry.point(line.endpoints[1]).ok()?.position;
        pool.push(OrientedSeg {
            id,
            start_id: line.endpoints[0],
            end_id: line.endpoints[1],
            start: a,
            end: b,
        });
    }
    if pool.len() <= 1 {
        return Some(pool);
    }
    let first = pool.remove(0);
    let mut chain = VecDeque::from([first]);
    while !pool.is_empty() {
        let tail_id = chain.back()?.end_id;
        let head_id = chain.front()?.start_id;
        if let Some(pos) = pool.iter().position(|s| {
            points_connected(geometry, tail_id, s.start_id)
                || points_connected(geometry, tail_id, s.end_id)
        }) {
            let mut seg = pool.remove(pos);
            if !points_connected(geometry, tail_id, seg.start_id) {
                std::mem::swap(&mut seg.start_id, &mut seg.end_id);
                std::mem::swap(&mut seg.start, &mut seg.end);
            }
            chain.push_back(seg);
        } else {
            let pos = pool.iter().position(|s| {
                points_connected(geometry, head_id, s.end_id)
                    || points_connected(geometry, head_id, s.start_id)
            })?;
            let mut seg = pool.remove(pos);
            if !points_connected(geometry, head_id, seg.end_id) {
                std::mem::swap(&mut seg.start_id, &mut seg.end_id);
                std::mem::swap(&mut seg.start, &mut seg.end);
            }
            chain.push_front(seg);
        }
    }
    Some(chain.into_iter().collect())
}

fn chain_offset_sign(chain: &[OrientedSeg], side_point: [f64; 2]) -> Option<f64> {
    let mut best_dist = f64::INFINITY;
    let mut best_sign = 1.0;
    for seg in chain {
        let dist = point_to_segment_distance(side_point, seg.start, seg.end);
        if dist < best_dist {
            best_dist = dist;
            let (_, nrm) = unit_tangent_normal(seg.start, seg.end)?;
            let dot =
                (side_point[0] - seg.start[0]) * nrm[0] + (side_point[1] - seg.start[1]) * nrm[1];
            best_sign = if dot >= 0.0 { 1.0 } else { -1.0 };
        }
    }
    Some(best_sign)
}

fn has_non_adjacent_intersection(segments: &[OffsetLineSegment], closed: bool) -> bool {
    let n = segments.len();
    for i in 0..n {
        for j in (i + 2)..n {
            if closed && i == 0 && j + 1 == n {
                continue;
            }
            if segments_intersect(
                segments[i].start,
                segments[i].end,
                segments[j].start,
                segments[j].end,
            ) {
                return true;
            }
        }
    }
    false
}

fn lines_connected(geometry: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    let (Ok(la), Ok(lb)) = (geometry.line(a), geometry.line(b)) else {
        return false;
    };
    la.endpoints.iter().any(|&pa| {
        lb.endpoints
            .iter()
            .any(|&pb| points_connected(geometry, pa, pb))
    })
}

fn points_connected(geometry: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    if a == b {
        return true;
    }
    let coincident = geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Coincident { points }
                if (points[0] == a && points[1] == b) || (points[0] == b && points[1] == a)
        )
    });
    if coincident {
        return true;
    }
    let (Ok(pa), Ok(pb)) = (geometry.point(a), geometry.point(b)) else {
        return false;
    };
    (pa.position[0] - pb.position[0]).hypot(pa.position[1] - pb.position[1]) <= CONNECT_TOL_CM
}
