// SPDX-License-Identifier: GPL-2.0-only
//! Tight bounding-box computation for trimmed surface and wire bodies (CAR-03, G8, #4253).

use super::collect_unique_shapes;
use crate::kernel::checked_shape;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkmath::{
    bnd::{BoundingBox3, OrientedBoundingBox},
    poly::mesh_purpose,
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{brep_bnd_lib::BRepBndLib, brep_builder_api::BRepBuilderAPIMakeShape};
use oblikovati_api::wire::BodyRangeBoxResult;

/// Compute tight axis-aligned bounds `[xmin, ymin, zmin, xmax, ymax, zmax]` for a surface or wire
/// shape. When `precise` is true, computes tight evaluated curve/surface bounds rather than
/// reusing a coarse display mesh or loose NURBS control-polygon box.
pub(super) fn surface_trimmed_aabb(shape: &Shape, precise: bool) -> Result<[f64; 6], String> {
    if precise && let Some(bounds) = precise_evaluated_aabb(shape)? {
        return Ok(bounds);
    }
    if let Some(bounds) = tessellated_facet_aabb(shape)? {
        return Ok(bounds);
    }
    if let Some(bounds) = precise_edges_and_vertices_aabb(shape)? {
        return Ok(bounds);
    }
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|cause| format!("body rangeBox (surface fallback): {cause}"))?;
    bounds
        .get()
        .map_err(|cause| format!("body rangeBox bounds: {cause}"))
}

/// Compute an oriented bounding box for a surface shape using its trimmed tessellation.
pub(super) fn surface_trimmed_obb(shape: &Shape) -> Result<BodyRangeBoxResult, String> {
    let mut copier =
        checked_shape::copy_shape(shape, "body.rangeBox.obb").map_err(|c| c.to_string())?;
    let copied = copier.shape().map_err(|c| c.to_string())?.clone();
    let mesher = BRepMeshIncrementalMesh::with_shape(&copied, 0.01, true, 0.5, false)
        .map_err(|cause| format!("body rangeBox (oriented mesh): {cause}"))?;
    let use_tri = mesher.is_done();
    let mut obb = OrientedBoundingBox::default();
    BRepBndLib::add_obb(&copied, &mut obb, use_tri, false, true)
        .map_err(|cause| format!("body rangeBox (oriented): {cause}"))?;
    Ok(obb_to_result(&obb))
}

pub(super) fn obb_to_result(obb: &OrientedBoundingBox) -> BodyRangeBoxResult {
    let c = obb.center();
    let x = obb.x_direction();
    let y = obb.y_direction();
    let z = obb.z_direction();
    let h = obb.half_sizes();
    let corner = vec![
        c.x() - h.x * x.x() - h.y * y.x() - h.z * z.x(),
        c.y() - h.x * x.y() - h.y * y.y() - h.z * z.y(),
        c.z() - h.x * x.z() - h.y * y.z() - h.z * z.z(),
    ];
    let dir1 = vec![2.0 * h.x * x.x(), 2.0 * h.x * x.y(), 2.0 * h.x * x.z()];
    let dir2 = vec![2.0 * h.y * y.x(), 2.0 * h.y * y.y(), 2.0 * h.y * y.z()];
    let dir3 = vec![2.0 * h.z * z.x(), 2.0 * h.z * z.y(), 2.0 * h.z * z.z()];
    BodyRangeBoxResult {
        corner: Some(corner),
        direction_one: Some(dir1),
        direction_two: Some(dir2),
        direction_three: Some(dir3),
        ..Default::default()
    }
}

struct AabbAcc {
    min: [f64; 3],
    max: [f64; 3],
    has_point: bool,
}

impl AabbAcc {
    fn new() -> Self {
        Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
            has_point: false,
        }
    }

    fn include(&mut self, pt: [f64; 3]) {
        if !pt.iter().all(|v| v.is_finite()) {
            return;
        }
        self.has_point = true;
        for (axis, &coord) in pt.iter().enumerate() {
            self.min[axis] = self.min[axis].min(coord);
            self.max[axis] = self.max[axis].max(coord);
        }
    }

    fn finish(self) -> Option<[f64; 6]> {
        self.has_point.then_some([
            self.min[0],
            self.min[1],
            self.min[2],
            self.max[0],
            self.max[1],
            self.max[2],
        ])
    }
}

fn precise_evaluated_aabb(shape: &Shape) -> Result<Option<[f64; 6]>, String> {
    let mut acc = AabbAcc::new();
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    if !faces.is_empty() {
        let mut copier =
            checked_shape::copy_shape(shape, "body.rangeBox.precise").map_err(|c| c.to_string())?;
        let copied = copier.shape().map_err(|c| c.to_string())?.clone();
        let mesher = BRepMeshIncrementalMesh::with_shape(&copied, 0.001, true, 0.2, false)
            .map_err(|cause| format!("body rangeBox (precise mesh): {cause}"))?;
        if mesher.is_done() {
            accumulate_precise_faces(&copied, &mut acc)?;
        }
    }
    accumulate_precise_edges(shape, &mut acc)?;
    accumulate_vertices(shape, &mut acc)?;
    Ok(acc.finish())
}

fn precise_edges_and_vertices_aabb(shape: &Shape) -> Result<Option<[f64; 6]>, String> {
    let mut acc = AabbAcc::new();
    accumulate_precise_edges(shape, &mut acc)?;
    accumulate_vertices(shape, &mut acc)?;
    Ok(acc.finish())
}

fn accumulate_precise_faces(shape: &Shape, acc: &mut AabbAcc) -> Result<(), String> {
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    for face_shape in &faces {
        let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let (tri, location) = BRepTool::triangulation(&face, mesh_purpose::NONE)
            .map_err(|cause| cause.to_string())?;
        if tri.is_null() {
            continue;
        }
        let trsf = location.transformation();
        let node_count = tri.nb_nodes();
        for i in 1..=node_count {
            let mut pt = tri.node(i).map_err(|cause| cause.to_string())?;
            pt.transform(trsf);
            acc.include([pt.x(), pt.y(), pt.z()]);
        }
        if !tri.has_uv_nodes() {
            continue;
        }
        let Ok(surf) = BRepAdaptorSurface::with_face(&face, true) else {
            continue;
        };
        let tri_count = tri.nb_triangles();
        for t in 1..=tri_count {
            let (i1, i2, i3) = tri.triangle(t).map_err(|cause| cause.to_string())?.get();
            let (Ok(uv1), Ok(uv2), Ok(uv3)) = (tri.uv_node(i1), tri.uv_node(i2), tri.uv_node(i3))
            else {
                continue;
            };
            let samples = [
                (
                    (uv1.x() + uv2.x() + uv3.x()) / 3.0,
                    (uv1.y() + uv2.y() + uv3.y()) / 3.0,
                ),
                (0.5 * (uv1.x() + uv2.x()), 0.5 * (uv1.y() + uv2.y())),
                (0.5 * (uv2.x() + uv3.x()), 0.5 * (uv2.y() + uv3.y())),
                (0.5 * (uv3.x() + uv1.x()), 0.5 * (uv3.y() + uv1.y())),
            ];
            for (u, v) in samples {
                if let Ok(p) = surf.value(u, v) {
                    acc.include([p.x(), p.y(), p.z()]);
                }
            }
        }
    }
    Ok(())
}

fn accumulate_precise_edges(shape: &Shape, acc: &mut AabbAcc) -> Result<(), String> {
    let edges = collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    for edge_shape in &edges {
        let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
        if BRepTool::degenerated(&edge).unwrap_or(false) {
            continue;
        }
        let Ok(curve) = BRepAdaptorCurve::with_edge(&edge) else {
            continue;
        };
        let (Ok(t0), Ok(t1)) = (curve.first_parameter(), curve.last_parameter()) else {
            continue;
        };
        if !t0.is_finite()
            || !t1.is_finite()
            || (t1 - t0).abs() <= crate::tolerances::SINGULARITY_TOL
        {
            continue;
        }
        sample_curve_tight(&curve, t0, t1, acc);
    }
    Ok(())
}

fn sample_curve_tight(curve: &BRepAdaptorCurve, t0: f64, t1: f64, acc: &mut AabbAcc) {
    const SAMPLES: usize = 64;
    let mut ts = [0.0; SAMPLES + 1];
    let mut pts = [[0.0; 3]; SAMPLES + 1];
    let mut valid = [false; SAMPLES + 1];
    for i in 0..=SAMPLES {
        let u = t0 + (t1 - t0) * (i as f64 / SAMPLES as f64);
        ts[i] = u;
        if let Ok(p) = curve.value(u) {
            let pt = [p.x(), p.y(), p.z()];
            if pt.iter().all(|v| v.is_finite()) {
                pts[i] = pt;
                valid[i] = true;
                acc.include(pt);
            }
        }
    }
    for axis in 0usize..3 {
        let mut min_idx: Option<usize> = None;
        let mut max_idx: Option<usize> = None;
        for (i, (&is_valid, pt)) in valid.iter().zip(pts.iter()).enumerate() {
            if !is_valid {
                continue;
            }
            if min_idx.is_none_or(|best| pt[axis] < pts[best][axis]) {
                min_idx = Some(i);
            }
            if max_idx.is_none_or(|best| pt[axis] > pts[best][axis]) {
                max_idx = Some(i);
            }
        }
        if let Some(idx) = min_idx {
            let lo = ts[idx.saturating_sub(1)];
            let hi = ts[(idx + 1).min(SAMPLES)];
            refine_curve_extremum(curve, lo, hi, axis, false, acc);
        }
        if let Some(idx) = max_idx {
            let lo = ts[idx.saturating_sub(1)];
            let hi = ts[(idx + 1).min(SAMPLES)];
            refine_curve_extremum(curve, lo, hi, axis, true, acc);
        }
    }
}

fn refine_curve_extremum(
    curve: &BRepAdaptorCurve,
    mut lo: f64,
    mut hi: f64,
    axis: usize,
    maximize: bool,
    acc: &mut AabbAcc,
) {
    if (hi - lo).abs() <= crate::tolerances::ULTRA_FINE_TOL {
        return;
    }
    let phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    let mut c = hi - phi * (hi - lo);
    let mut d = lo + phi * (hi - lo);
    let eval = |u: f64| -> Option<[f64; 3]> {
        let p = curve.value(u).ok()?;
        let pt = [p.x(), p.y(), p.z()];
        pt.iter().all(|v| v.is_finite()).then_some(pt)
    };
    let (Some(mut pc), Some(mut pd)) = (eval(c), eval(d)) else {
        return;
    };
    for _ in 0..24 {
        let pick_left = if maximize {
            pc[axis] > pd[axis]
        } else {
            pc[axis] < pd[axis]
        };
        if pick_left {
            hi = d;
            d = c;
            pd = pc;
            c = hi - phi * (hi - lo);
            let Some(next) = eval(c) else {
                break;
            };
            pc = next;
        } else {
            lo = c;
            c = d;
            pc = pd;
            d = lo + phi * (hi - lo);
            let Some(next) = eval(d) else {
                break;
            };
            pd = next;
        }
    }
    acc.include(pc);
    acc.include(pd);
    if let Some(mid) = eval(0.5 * (lo + hi)) {
        acc.include(mid);
    }
}

fn accumulate_vertices(shape: &Shape, acc: &mut AabbAcc) -> Result<(), String> {
    let vertices = collect_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    for v_shape in &vertices {
        let v = topods::vertex(v_shape).map_err(|cause| cause.to_string())?;
        if let Ok(p) = BRepTool::pnt(&v) {
            acc.include([p.x(), p.y(), p.z()]);
        }
    }
    Ok(())
}

fn tessellated_facet_aabb(shape: &Shape) -> Result<Option<[f64; 6]>, String> {
    if let Some(bounds) = existing_triangulation_aabb(shape)? {
        return Ok(Some(bounds));
    }
    let mut copier =
        checked_shape::copy_shape(shape, "body.rangeBox").map_err(|c| c.to_string())?;
    let copied = copier.shape().map_err(|c| c.to_string())?.clone();
    let mesher = BRepMeshIncrementalMesh::with_shape(&copied, 0.01, true, 0.5, false)
        .map_err(|cause| format!("body rangeBox (surface mesh): {cause}"))?;
    if !mesher.is_done() {
        return Ok(None);
    }
    existing_triangulation_aabb(&copied)
}

fn existing_triangulation_aabb(shape: &Shape) -> Result<Option<[f64; 6]>, String> {
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    if faces.is_empty() {
        return Ok(None);
    }
    let mut acc = AabbAcc::new();
    for face_shape in &faces {
        let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let (tri, location) = BRepTool::triangulation(&face, mesh_purpose::NONE)
            .map_err(|cause| cause.to_string())?;
        if tri.is_null() {
            return Ok(None);
        }
        let trsf = location.transformation();
        let node_count = tri.nb_nodes();
        for i in 1..=node_count {
            let mut pt = tri.node(i).map_err(|cause| cause.to_string())?;
            pt.transform(trsf);
            acc.include([pt.x(), pt.y(), pt.z()]);
        }
    }
    Ok(acc.finish())
}
