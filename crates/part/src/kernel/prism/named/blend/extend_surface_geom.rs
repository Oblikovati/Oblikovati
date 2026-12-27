// SPDX-License-Identifier: GPL-2.0-only
//! Planar face boundary extraction and half-plane edge extension geometry (#3918).
use super::thicken_offset_chain::collect_shapes;
use crate::feature::extend_surface::{ExtendSurfaceMethod, ResolvedExtendSurfaceExtent};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon};

pub(super) const ENDPOINT_TOL: f64 = 1.0e-4;

struct PlaneBasis {
    origin: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
}

impl PlaneBasis {
    fn from_planar_face(face: &Shape) -> Result<Self, String> {
        let native = topods::face(face).map_err(|c| c.to_string())?;
        let adaptor = BRepAdaptorSurface::with_face(&native, false).map_err(|c| c.to_string())?;
        if adaptor.get_type().map_err(|c| c.to_string())? != SurfaceType::Plane {
            return Err("extend surface: only planar surface faces are supported".into());
        }
        let plane = adaptor.plane().map_err(|c| c.to_string())?;
        let (origin, u, v) = build_plane_frame(&plane, face.orientation())?;
        Ok(Self { origin, u, v })
    }

    fn project(&self, pt: [f64; 3]) -> [f64; 2] {
        let rel = sub3(pt, self.origin);
        [dot3(rel, self.u), dot3(rel, self.v)]
    }

    fn unproject(&self, uv: [f64; 2]) -> [f64; 3] {
        [
            self.origin[0] + uv[0] * self.u[0] + uv[1] * self.v[0],
            self.origin[1] + uv[0] * self.u[1] + uv[1] * self.v[1],
            self.origin[2] + uv[0] * self.u[2] + uv[1] * self.v[2],
        ]
    }
}

type PlaneFrameVectors = ([f64; 3], [f64; 3], [f64; 3]);

fn build_plane_frame(
    plane: &martensite_tkmath::gp::Plane3,
    orientation: Orientation,
) -> Result<PlaneFrameVectors, String> {
    let origin = *plane.location().coordinates();
    let mut normal = *plane.position().direction().coordinates();
    let u = *plane.x_axis().direction().coordinates();
    if orientation == Orientation::Reversed {
        normal = [-normal[0], -normal[1], -normal[2]];
    }
    let v = cross(normal, u);
    let v_len = length3(v);
    if v_len <= crate::tolerances::SINGULARITY_TOL {
        return Err("extend surface plane: degenerate face frame".into());
    }
    Ok((origin, u, [v[0] / v_len, v[1] / v_len, v[2] / v_len]))
}

pub(super) fn extend_planar_face(
    face: &Shape,
    selected_edges: &[Shape],
    extent: &ResolvedExtendSurfaceExtent,
    method: ExtendSurfaceMethod,
) -> Result<Vec<Shape>, String> {
    let basis = PlaneBasis::from_planar_face(face)?;
    let (mut pts_2d, mut edge_sel) = extract_ccw_face_polygon(&basis, face, selected_edges)?;
    ensure_ccw_winding(&mut pts_2d, &mut edge_sel);
    let (normals, offsets) = compute_offset_lines(&basis, &pts_2d, &edge_sel, extent)?;
    let new_pts_2d = intersect_offset_polygon(&pts_2d, &normals, &offsets);
    let orig_3d: Vec<_> = pts_2d.iter().map(|uv| basis.unproject(*uv)).collect();
    let new_3d: Vec<_> = new_pts_2d.iter().map(|uv| basis.unproject(*uv)).collect();
    build_extended_faces(&orig_3d, &new_3d, &edge_sel, method)
}

fn extract_ccw_face_polygon(
    basis: &PlaneBasis,
    face: &Shape,
    selected_edges: &[Shape],
) -> Result<(Vec<[f64; 2]>, Vec<bool>), String> {
    let raw_edges = collect_shapes(face, ShapeEnum::Edge)?;
    let (pts, sel) = ordered_ccw_polygon(basis, &raw_edges, selected_edges)?;
    if pts.len() < 3 {
        return Err(format!(
            "extend surface polygon vertices {}: expected at least 3",
            pts.len()
        ));
    }
    Ok((pts, sel))
}

fn ensure_ccw_winding(pts_2d: &mut [[f64; 2]], edge_selected: &mut Vec<bool>) {
    if signed_area_2d(pts_2d) < 0.0 {
        let n = pts_2d.len();
        pts_2d.reverse();
        let old = std::mem::take(edge_selected);
        *edge_selected = (0..n).map(|k| old[(2 * n - 2 - k) % n]).collect();
    }
}

fn compute_offset_lines(
    basis: &PlaneBasis,
    pts_2d: &[[f64; 2]],
    edge_selected: &[bool],
    extent: &ResolvedExtendSurfaceExtent,
) -> Result<(Vec<[f64; 2]>, Vec<f64>), String> {
    let n = pts_2d.len();
    let (mut normals, mut offsets) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for (k, &selected) in edge_selected.iter().enumerate() {
        let (p0, p1) = (pts_2d[k], pts_2d[(k + 1) % n]);
        let n_out = outward_edge_normal_2d(p0, p1)?;
        let delta = match selected {
            true => resolve_edge_distance(basis, (p0, p1), n_out, extent)?,
            false => 0.0,
        };
        normals.push(n_out);
        offsets.push(n_out[0] * p0[0] + n_out[1] * p0[1] + delta);
    }
    Ok((normals, offsets))
}

fn outward_edge_normal_2d(p0: [f64; 2], p1: [f64; 2]) -> Result<[f64; 2], String> {
    let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let len = dx.hypot(dy);
    if len <= crate::tolerances::SINGULARITY_TOL {
        return Err("extend surface edge: degenerate zero-length boundary edge".into());
    }
    Ok([dy / len, -dx / len])
}

fn intersect_offset_polygon(
    pts_2d: &[[f64; 2]],
    normals: &[[f64; 2]],
    offsets: &[f64],
) -> Vec<[f64; 2]> {
    let n = pts_2d.len();
    (0..n)
        .map(|k| {
            let prev = (k + n - 1) % n;
            intersect_lines_2d(
                normals[prev],
                offsets[prev],
                normals[k],
                offsets[k],
                pts_2d[k],
            )
        })
        .collect()
}

fn build_extended_faces(
    orig_3d: &[[f64; 3]],
    new_3d: &[[f64; 3]],
    edge_selected: &[bool],
    method: ExtendSurfaceMethod,
) -> Result<Vec<Shape>, String> {
    if method == ExtendSurfaceMethod::Stretch {
        return Ok(vec![make_planar_polygon_face(new_3d)?]);
    }
    let n = orig_3d.len();
    let mut out = vec![make_planar_polygon_face(orig_3d)?];
    for (k, &selected) in edge_selected.iter().enumerate().filter(|(_, s)| **s) {
        let _ = selected;
        let next = (k + 1) % n;
        let quad = [orig_3d[k], orig_3d[next], new_3d[next], new_3d[k]];
        out.push(make_planar_polygon_face(&quad)?);
    }
    Ok(out)
}

fn resolve_edge_distance(
    basis: &PlaneBasis,
    (p0, p1): ([f64; 2], [f64; 2]),
    n_out_2d: [f64; 2],
    extent: &ResolvedExtendSurfaceExtent,
) -> Result<f64, String> {
    match extent {
        ResolvedExtendSurfaceExtent::Distance(d) if d.is_finite() && *d > 0.0 => Ok(*d),
        ResolvedExtendSurfaceExtent::Distance(d) => Err(format!(
            "extend surface distance {d}: expected a positive finite length"
        )),
        ResolvedExtendSurfaceExtent::ToPlane(target) => {
            distance_to_plane(basis, (p0, p1), n_out_2d, target)
        }
    }
}

const ERR_EXTEND_PARALLEL: &str =
    "extend surface To target: selected edge is parallel to the termination plane";
const ERR_EXTEND_BEHIND: &str =
    "extend surface To target: termination plane does not lie ahead of the selected edge";

fn distance_to_plane(
    basis: &PlaneBasis,
    (p0, p1): ([f64; 2], [f64; 2]),
    n_out_2d: [f64; 2],
    target: &crate::sketch::SketchPlane,
) -> Result<f64, String> {
    let mid_3d = basis.unproject([0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])]);
    let denom = dot3(unproject_dir_2d(basis, n_out_2d), target.normal());
    if denom.abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(ERR_EXTEND_PARALLEL.into());
    }
    let t = dot3(sub3(target.recipe().origin, mid_3d), target.normal()) / denom;
    if !t.is_finite() || t <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(ERR_EXTEND_BEHIND.into());
    }
    Ok(t)
}

fn unproject_dir_2d(basis: &PlaneBasis, d: [f64; 2]) -> [f64; 3] {
    [
        d[0] * basis.u[0] + d[1] * basis.v[0],
        d[0] * basis.u[1] + d[1] * basis.v[1],
        d[0] * basis.u[2] + d[1] * basis.v[2],
    ]
}

type EdgeSegment = ([f64; 3], [f64; 3], bool);

fn ordered_ccw_polygon(
    basis: &PlaneBasis,
    raw_edges: &[Shape],
    selected_edges: &[Shape],
) -> Result<(Vec<[f64; 2]>, Vec<bool>), String> {
    let segs = collect_edge_segments(raw_edges, selected_edges)?;
    let first = *segs
        .first()
        .ok_or("extend surface face: expected at least one boundary edge")?;
    trace_closed_polygon(basis, &segs, first)
}

fn trace_closed_polygon(
    basis: &PlaneBasis,
    segs: &[EdgeSegment],
    (first_a, mut end, first_sel): EdgeSegment,
) -> Result<(Vec<[f64; 2]>, Vec<bool>), String> {
    let mut used = vec![false; segs.len()];
    used[0] = true;
    let (mut pts, mut sels) = (vec![basis.project(first_a)], vec![first_sel]);
    for _ in 1..segs.len() {
        let (idx, start, next_end, sel) = find_next_segment(segs, &used, end)?;
        used[idx] = true;
        pts.push(basis.project(start));
        sels.push(sel);
        end = next_end;
    }
    points_near(end, first_a)
        .then_some((pts, sels))
        .ok_or_else(|| "extend surface face: boundary loop is not closed".into())
}

fn collect_edge_segments(
    raw_edges: &[Shape],
    selected_edges: &[Shape],
) -> Result<Vec<EdgeSegment>, String> {
    raw_edges
        .iter()
        .map(|edge| {
            let [a, b] = edge_endpoints(edge)?;
            let selected = selected_edges.iter().any(|sel| sel.is_same(edge));
            Ok((a, b, selected))
        })
        .collect()
}

fn find_next_segment(
    segs: &[EdgeSegment],
    used: &[bool],
    current_end: [f64; 3],
) -> Result<(usize, [f64; 3], [f64; 3], bool), String> {
    segs.iter()
        .enumerate()
        .find_map(|(i, (a, b, sel))| {
            if used[i] {
                None
            } else if points_near(current_end, *a) {
                Some((i, *a, *b, *sel))
            } else if points_near(current_end, *b) {
                Some((i, *b, *a, *sel))
            } else {
                None
            }
        })
        .ok_or_else(|| "extend surface face: boundary edges do not form a closed loop".into())
}

fn make_planar_polygon_face(points: &[[f64; 3]]) -> Result<Shape, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for pt in points {
        poly.add_point(Point3::new(pt[0], pt[1], pt[2]))
            .map_err(|cause| cause.to_string())?;
    }
    poly.close().map_err(|cause| cause.to_string())?;
    let wire = poly.wire().map_err(|cause| cause.to_string())?;
    let face: Shape = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| cause.to_string())?
        .face()
        .map_err(|cause| cause.to_string())?
        .into();
    Ok(face)
}

pub(super) fn edge_endpoints(edge: &Shape) -> Result<[[f64; 3]; 2], String> {
    let native = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&native).map_err(|cause| cause.to_string())?;
    let first = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let last = curve.last_parameter().map_err(|cause| cause.to_string())?;
    let p0 = curve.value(first).map_err(|cause| cause.to_string())?;
    let p1 = curve.value(last).map_err(|cause| cause.to_string())?;
    Ok([[p0.x(), p0.y(), p0.z()], [p1.x(), p1.y(), p1.z()]])
}

fn intersect_lines_2d(
    n1: [f64; 2],
    c1: f64,
    n2: [f64; 2],
    c2: f64,
    fallback: [f64; 2],
) -> [f64; 2] {
    let det = n1[0] * n2[1] - n1[1] * n2[0];
    if det.abs() <= crate::tolerances::CONFUSION_TOL {
        let shift = (c1 - (n1[0] * fallback[0] + n1[1] * fallback[1]))
            .max(c2 - (n2[0] * fallback[0] + n2[1] * fallback[1]));
        return [fallback[0] + shift * n2[0], fallback[1] + shift * n2[1]];
    }
    [
        (c1 * n2[1] - n1[1] * c2) / det,
        (n1[0] * c2 - c1 * n2[0]) / det,
    ]
}

fn signed_area_2d(pts: &[[f64; 2]]) -> f64 {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}

pub(super) fn points_near(a: [f64; 3], b: [f64; 3]) -> bool {
    length3(sub3(a, b)) <= ENDPOINT_TOL
}

use crate::vec3::sub as sub3;

use crate::vec3::dot as dot3;

use crate::vec3::cross;

fn length3(v: [f64; 3]) -> f64 {
    dot3(v, v).sqrt()
}
