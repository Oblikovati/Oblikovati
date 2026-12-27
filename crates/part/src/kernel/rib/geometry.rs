// SPDX-License-Identifier: GPL-2.0-only
//! Pure Martensite B-rep solid construction helpers for open-profile Rib features.
use crate::feature::sketch_rib::{ResolvedSketchRib, RibThickenSide};
use crate::kernel::rib_to_next::{RibSweep, past_the_body};
use crate::sketch::{SketchEntityId, SketchPlane};
use crate::vec3::{dot as dot3, scale as scale3};
use martensite_tkbrep::topods::{Face, Shape};
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Point3, Vector3},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{
        BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon, BRepBuilderAPIMakeShape,
    },
};

pub(super) const BOUNDS_EPS: f64 = 1e-4;
pub(super) const AIR_GAP_EPS: f64 = 1e-4;
const DIR_EPS: f64 = 1e-9;

pub(super) fn build_parallel_rib(
    plane: SketchPlane,
    points_2d: &[[f64; 2]],
    points_3d: &[[f64; 3]],
    bounds: [f64; 6],
    input: &ResolvedSketchRib<'_>,
) -> Result<(Shape, RibSweep), String> {
    let (t0, t1) = checked_parallel_thickness(plane, bounds, input)?;
    let dir_2d = parallel_in_plane_dir(plane, points_2d, points_3d, bounds, input.flip_direction)?;
    let (start, direction) = (polyline_midpoint(points_3d), plane_vector(plane, dir_2d));
    let depth = parallel_rib_depth(bounds, start, direction, input)?;
    let spine = extended_spine(plane, points_2d, bounds, input.extend_profile);
    let solid = extrude_parallel_rib(plane, &spine, dir_2d, depth, (t0, t1))?;
    Ok((solid, rib_sweep(start, direction, depth)))
}

fn rib_sweep(start: [f64; 3], direction: [f64; 3], depth: f64) -> RibSweep {
    RibSweep {
        start,
        direction,
        depth,
    }
}

fn extrude_parallel_rib(
    plane: SketchPlane,
    spine: &[[f64; 2]],
    dir_2d: [f64; 2],
    depth: f64,
    (t0, t1): (f64, f64),
) -> Result<Shape, String> {
    let polygon = parallel_rib_polygon(plane, spine, dir_2d, depth, t0);
    extrude_polygon(&polygon, scale3(plane.normal(), t1 - t0))
}

fn checked_parallel_thickness(
    plane: SketchPlane,
    bounds: [f64; 6],
    input: &ResolvedSketchRib<'_>,
) -> Result<(f64, f64), String> {
    let (min_n, max_n) = project_bounds_along(bounds, plane.recipe().origin, plane.normal());
    let (t0, t1) = thickness_offsets(input.thickness, input.thicken_side);
    if t0 < min_n - BOUNDS_EPS || t1 > max_n + BOUNDS_EPS {
        return Err("rib thickness extends beyond the target solid boundary".into());
    }
    Ok((t0, t1))
}

fn parallel_in_plane_dir(
    plane: SketchPlane,
    points_2d: &[[f64; 2]],
    points_3d: &[[f64; 3]],
    bounds: [f64; 6],
    flip: bool,
) -> Result<[f64; 2], String> {
    let dir = chord_normal_2d(points_2d)?;
    let mid = polyline_midpoint(points_3d);
    let to_center = [0, 1, 2].map(|i| 0.5 * (bounds[i] + bounds[i + 3]) - mid[i]);
    let invert = (dot3(plane_vector(plane, dir), to_center) < 0.0) ^ flip;
    Ok(if invert { [-dir[0], -dir[1]] } else { dir })
}

fn chord_normal_2d(points_2d: &[[f64; 2]]) -> Result<[f64; 2], String> {
    let first = *points_2d.first().ok_or("rib profile: expected endpoints")?;
    let last = *points_2d.last().ok_or("rib profile: expected endpoints")?;
    let chord = [last[0] - first[0], last[1] - first[1]];
    let len = chord[0].hypot(chord[1]);
    if len <= DIR_EPS {
        return Err("rib profile: expected non-degenerate open curve".into());
    }
    Ok([-chord[1] / len, chord[0] / len])
}

fn parallel_rib_depth(
    bounds: [f64; 6],
    mid: [f64; 3],
    sweep_3d: [f64; 3],
    input: &ResolvedSketchRib<'_>,
) -> Result<f64, String> {
    let (_, max_s) = project_bounds_along(bounds, mid, sweep_3d);
    match input.depth {
        Some(value) if !input.to_next => Ok(value),
        _ if max_s <= AIR_GAP_EPS => {
            Err("no target solid lies in the selected rib direction".into())
        }
        _ => Ok(past_the_body(max_s, input)),
    }
}

fn parallel_rib_polygon(
    plane: SketchPlane,
    spine: &[[f64; 2]],
    dir: [f64; 2],
    depth: f64,
    t0: f64,
) -> Vec<[f64; 3]> {
    let normal = plane.normal();
    let shift = |pt: [f64; 2], d: f64| [pt[0] + dir[0] * d, pt[1] + dir[1] * d];
    spine
        .iter()
        .map(|&pt| offset_world(plane_to_world(plane, pt), normal, t0))
        .chain(
            spine
                .iter()
                .rev()
                .map(|&pt| offset_world(plane_to_world(plane, shift(pt, depth)), normal, t0)),
        )
        .collect()
}

pub(super) fn build_normal_rib(
    plane: SketchPlane,
    points_2d: &[[f64; 2]],
    bounds: [f64; 6],
    input: &ResolvedSketchRib<'_>,
) -> Result<(Shape, RibSweep), String> {
    let (ext_dir, depth) = normal_extrude_dir_and_depth(plane, bounds, input)?;
    let spine = extended_spine(plane, points_2d, bounds, input.extend_profile);
    let polygon = thicken_spine_polygon(plane, &spine, input.thickness, input.thicken_side)?;
    let ends = [points_2d[0], points_2d[points_2d.len() - 1]];
    let sweep = RibSweep {
        start: polyline_midpoint(&ends.map(|end| plane_to_world(plane, end))),
        direction: ext_dir,
        depth,
    };
    Ok((extrude_polygon(&polygon, scale3(ext_dir, depth))?, sweep))
}

fn normal_extrude_dir_and_depth(
    plane: SketchPlane,
    bounds: [f64; 6],
    input: &ResolvedSketchRib<'_>,
) -> Result<([f64; 3], f64), String> {
    let ext_dir = normal_extrude_dir(plane, bounds, input.flip_direction);
    let (_, max_e) = project_bounds_along(bounds, plane.recipe().origin, ext_dir);
    if max_e <= AIR_GAP_EPS {
        return Err("no target solid lies in the selected rib direction".into());
    }
    let depth = match input.depth {
        Some(value) if !input.to_next => value,
        _ => past_the_body(max_e, input),
    };
    Ok((ext_dir, depth))
}

fn normal_extrude_dir(plane: SketchPlane, bounds: [f64; 6], flip: bool) -> [f64; 3] {
    let (normal, origin) = (plane.normal(), plane.recipe().origin);
    let (pos_min, pos_max) = project_bounds_along(bounds, origin, normal);
    scale3(
        normal,
        if (pos_max > -pos_min) ^ flip {
            1.0
        } else {
            -1.0
        },
    )
}

fn thicken_spine_polygon(
    plane: SketchPlane,
    spine: &[[f64; 2]],
    thickness: f64,
    side: RibThickenSide,
) -> Result<Vec<[f64; 3]>, String> {
    if spine.len() < 2 {
        return Err("rib profile: expected at least two points".into());
    }
    let (t0, t1) = thickness_offsets(thickness, side);
    let mut left = Vec::with_capacity(spine.len());
    let mut right = Vec::with_capacity(spine.len());
    for (idx, &p) in spine.iter().enumerate() {
        let perp = spine_vertex_perp(spine, idx)?;
        left.push(plane_to_world(plane, offset2(p, perp, t0)));
        right.push(plane_to_world(plane, offset2(p, perp, t1)));
    }
    left.extend(right.into_iter().rev());
    Ok(left)
}

fn offset2(p: [f64; 2], dir: [f64; 2], dist: f64) -> [f64; 2] {
    [p[0] + dir[0] * dist, p[1] + dir[1] * dist]
}

fn spine_vertex_perp(spine: &[[f64; 2]], idx: usize) -> Result<[f64; 2], String> {
    let prev = spine[idx.saturating_sub(1)];
    let next = spine[(idx + 1).min(spine.len() - 1)];
    let (dx, dy) = (next[0] - prev[0], next[1] - prev[1]);
    let len = dx.hypot(dy);
    if len <= DIR_EPS {
        return Err("rib profile: degenerate zero-length segment".into());
    }
    Ok([-dy / len, dx / len])
}

fn extended_spine(
    plane: SketchPlane,
    points_2d: &[[f64; 2]],
    bounds: [f64; 6],
    extend: bool,
) -> Vec<[f64; 2]> {
    let mut spine = points_2d.to_vec();
    if extend {
        extend_polyline_to_bounds(plane, &mut spine, bounds);
    }
    spine
}

/// The solid between a flat polygon and its copy at the end of `vector`.
pub(in crate::kernel) fn extrude_polygon(
    points: &[[f64; 3]],
    vector: [f64; 3],
) -> Result<Shape, String> {
    let face = build_polygon_face(points)?;
    let mut prism = BRepPrimAPIMakePrism::new(
        face.as_ref(),
        Vector3::new(vector[0], vector[1], vector[2]),
        true,
        true,
    )
    .map_err(|cause| format!("rib prism: {cause}"))?;
    let shape = prism
        .shape()
        .map_err(|cause| format!("rib prism shape: {cause}"))?
        .clone();
    crate::kernel::checked_shape::require_geometry(&shape, "rib tool")
        .map_err(|cause| cause.to_string())?;
    Ok(shape)
}

fn build_polygon_face(points: &[[f64; 3]]) -> Result<Face, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for pt in points {
        poly.add_point(Point3::new(pt[0], pt[1], pt[2]))
            .map_err(|cause| format!("rib polygon vertex: {cause}"))?;
    }
    poly.close()
        .map_err(|cause| format!("rib polygon close: {cause}"))?;
    let wire = poly.wire().map_err(|cause| format!("rib wire: {cause}"))?;
    BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| format!("rib face: {cause}"))?
        .face()
        .map_err(|cause| format!("rib face build: {cause}"))
}

pub(super) fn extract_open_polyline(
    geometry: &crate::sketch::Sketch2D,
    curves: &[SketchEntityId],
) -> Result<Vec<[f64; 2]>, String> {
    let segments = extract_curve_segments(geometry, curves)?;
    chain_open_segments(segments)
}

type LineSegment2D = ([f64; 2], [f64; 2]);

fn extract_curve_segments(
    geometry: &crate::sketch::Sketch2D,
    curves: &[SketchEntityId],
) -> Result<Vec<LineSegment2D>, String> {
    curves
        .iter()
        .map(|&id| extract_line_segment(geometry, id))
        .collect()
}

fn extract_line_segment(
    geometry: &crate::sketch::Sketch2D,
    id: SketchEntityId,
) -> Result<([f64; 2], [f64; 2]), String> {
    let line = geometry
        .line(id)
        .map_err(|c| format!("rib curve {}: expected a sketch line: {c}", id.0))?;
    let start = geometry
        .point(line.endpoints[0])
        .map_err(|c| format!("rib curve {}: missing start point: {c}", id.0))?
        .position;
    let end = geometry
        .point(line.endpoints[1])
        .map_err(|c| format!("rib curve {}: missing end point: {c}", id.0))?
        .position;
    Ok((start, end))
}

fn chain_open_segments(segments: Vec<([f64; 2], [f64; 2])>) -> Result<Vec<[f64; 2]>, String> {
    let Some(&(first_a, first_b)) = segments.first() else {
        return Err("expected at least one open profile curve".into());
    };
    let mut chain = vec![first_a, first_b];
    for (a, b) in segments.into_iter().skip(1) {
        let tail = *chain.last().ok_or("empty chain")?;
        if dist2(tail, a) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            chain.push(b);
        } else if dist2(tail, b) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            chain.push(a);
        } else {
            return Err("rib profile curves must form a single connected open chain".into());
        }
    }
    Ok(chain)
}

fn extend_polyline_to_bounds(plane: SketchPlane, spine: &mut [[f64; 2]], bounds: [f64; 6]) {
    if spine.len() < 2 {
        return;
    }
    let neighbor_first = spine[1];
    extend_endpoint_to_bounds(plane, &mut spine[0], neighbor_first, bounds);
    let last = spine.len() - 1;
    let neighbor_last = spine[last - 1];
    extend_endpoint_to_bounds(plane, &mut spine[last], neighbor_last, bounds);
}

fn extend_endpoint_to_bounds(
    plane: SketchPlane,
    endpoint: &mut [f64; 2],
    neighbor: [f64; 2],
    bounds: [f64; 6],
) {
    let dir = [endpoint[0] - neighbor[0], endpoint[1] - neighbor[1]];
    let len = dir[0].hypot(dir[1]);
    if len <= DIR_EPS {
        return;
    }
    if let Some(step) = ray_distance_to_bounds(plane, *endpoint, dir, bounds) {
        endpoint[0] += dir[0] / len * step;
        endpoint[1] += dir[1] / len * step;
    }
}

fn ray_distance_to_bounds(
    plane: SketchPlane,
    start_2d: [f64; 2],
    dir_2d: [f64; 2],
    bounds: [f64; 6],
) -> Option<f64> {
    let len = dir_2d[0].hypot(dir_2d[1]);
    if len <= DIR_EPS {
        return None;
    }
    let origin = plane_to_world(plane, start_2d);
    let dir = plane_vector(plane, [dir_2d[0] / len, dir_2d[1] / len]);
    let t_max = (0..3)
        .filter_map(|axis| axis_ray_hit(origin[axis], dir[axis], bounds[axis], bounds[axis + 3]))
        .fold(f64::INFINITY, f64::min);
    (t_max.is_finite() && t_max > 0.0).then_some(t_max)
}

fn axis_ray_hit(origin: f64, dir: f64, min_b: f64, max_b: f64) -> Option<f64> {
    if dir.abs() <= DIR_EPS {
        return None;
    }
    let bound = if dir > 0.0 { max_b } else { min_b };
    let t = (bound - origin) / dir;
    (t >= 0.0).then_some(t)
}

fn thickness_offsets(thickness: f64, side: RibThickenSide) -> (f64, f64) {
    match side {
        RibThickenSide::Symmetric => (-0.5 * thickness, 0.5 * thickness),
        RibThickenSide::Side1 => (0.0, thickness),
        RibThickenSide::Side2 => (-thickness, 0.0),
    }
}

pub(super) fn shape_bounds(shape: &Shape) -> Result<[f64; 6], String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|cause| format!("rib target bounds: {cause}"))?;
    bounds
        .get()
        .map_err(|cause| format!("rib target bounds: {cause}"))
}

pub(super) fn point_in_bounds(pt: [f64; 3], bounds: [f64; 6], eps: f64) -> bool {
    pt[0] >= bounds[0] - eps
        && pt[0] <= bounds[3] + eps
        && pt[1] >= bounds[1] - eps
        && pt[1] <= bounds[4] + eps
        && pt[2] >= bounds[2] - eps
        && pt[2] <= bounds[5] + eps
}

fn project_bounds_along(bounds: [f64; 6], origin: [f64; 3], dir: [f64; 3]) -> (f64, f64) {
    let mut min_t = 0.0;
    let mut max_t = 0.0;
    for i in 0..3 {
        let a = (bounds[i] - origin[i]) * dir[i];
        let b = (bounds[i + 3] - origin[i]) * dir[i];
        min_t += a.min(b);
        max_t += a.max(b);
    }
    (min_t, max_t)
}

pub(super) fn plane_to_world(plane: SketchPlane, pt: [f64; 2]) -> [f64; 3] {
    let r = plane.recipe();
    [
        r.origin[0] + pt[0] * r.x_axis[0] + pt[1] * r.y_axis[0],
        r.origin[1] + pt[0] * r.x_axis[1] + pt[1] * r.y_axis[1],
        r.origin[2] + pt[0] * r.x_axis[2] + pt[1] * r.y_axis[2],
    ]
}

fn plane_vector(plane: SketchPlane, vec: [f64; 2]) -> [f64; 3] {
    let r = plane.recipe();
    [
        vec[0] * r.x_axis[0] + vec[1] * r.y_axis[0],
        vec[0] * r.x_axis[1] + vec[1] * r.y_axis[1],
        vec[0] * r.x_axis[2] + vec[1] * r.y_axis[2],
    ]
}

pub(super) fn polyline_midpoint(points: &[[f64; 3]]) -> [f64; 3] {
    let first = points[0];
    let last = points[points.len() - 1];
    [
        0.5 * (first[0] + last[0]),
        0.5 * (first[1] + last[1]),
        0.5 * (first[2] + last[2]),
    ]
}

fn offset_world(pt: [f64; 3], dir: [f64; 3], dist: f64) -> [f64; 3] {
    [
        pt[0] + dir[0] * dist,
        pt[1] + dir[1] * dist,
        pt[2] + dir[2] * dist,
    ]
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
