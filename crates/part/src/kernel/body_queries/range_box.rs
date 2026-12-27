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
    poly::{Triangulation, mesh_purpose},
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
    let h = obb.half_sizes();
    BodyRangeBoxResult {
        corner: Some(obb_corner(obb)),
        direction_one: Some(scale_xyz(obb.x_direction(), h.x)),
        direction_two: Some(scale_xyz(obb.y_direction(), h.y)),
        direction_three: Some(scale_xyz(obb.z_direction(), h.z)),
        ..Default::default()
    }
}

fn obb_corner(obb: &OrientedBoundingBox) -> Vec<f64> {
    let (c, x, y, z, h) = (
        obb.center(),
        obb.x_direction(),
        obb.y_direction(),
        obb.z_direction(),
        obb.half_sizes(),
    );
    vec![
        c.x() - h.x * x.x() - h.y * y.x() - h.z * z.x(),
        c.y() - h.x * x.y() - h.y * y.y() - h.z * z.y(),
        c.z() - h.x * x.z() - h.y * y.z() - h.z * z.z(),
    ]
}

fn scale_xyz(d: martensite_tkmath::gp::Xyz, half: f64) -> Vec<f64> {
    vec![2.0 * half * d.x(), 2.0 * half * d.y(), 2.0 * half * d.z()]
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
    for face_shape in &collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)? {
        accumulate_precise_face(face_shape, acc)?;
    }
    Ok(())
}

fn accumulate_precise_face(face_shape: &Shape, acc: &mut AabbAcc) -> Result<(), String> {
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    let (tri, location) =
        BRepTool::triangulation(&face, mesh_purpose::NONE).map_err(|cause| cause.to_string())?;
    let Some(mesh) = tri.get() else {
        return Ok(());
    };
    let trsf = location.transformation();
    for i in 1..=mesh.nb_nodes() {
        let mut pt = mesh.node(i).map_err(|cause| cause.to_string())?;
        pt.transform(trsf);
        acc.include([pt.x(), pt.y(), pt.z()]);
    }
    if mesh.has_uv_nodes()
        && let Ok(surf) = BRepAdaptorSurface::with_face(&face, true)
    {
        accumulate_face_uv_midpoints(mesh, &surf, acc)?;
    }
    Ok(())
}

fn accumulate_face_uv_midpoints(
    tri: &Triangulation,
    surf: &BRepAdaptorSurface,
    acc: &mut AabbAcc,
) -> Result<(), String> {
    for t in 1..=tri.nb_triangles() {
        let (i1, i2, i3) = tri.triangle(t).map_err(|cause| cause.to_string())?.get();
        let Some(samples) = triangle_uv_samples(tri, i1, i2, i3) else {
            continue;
        };
        for (u, v) in samples {
            if let Ok(p) = surf.value(u, v) {
                acc.include([p.x(), p.y(), p.z()]);
            }
        }
    }
    Ok(())
}

fn triangle_uv_samples(tri: &Triangulation, i1: i32, i2: i32, i3: i32) -> Option<[(f64, f64); 4]> {
    let (uv1, uv2, uv3) = (
        tri.uv_node(i1).ok()?,
        tri.uv_node(i2).ok()?,
        tri.uv_node(i3).ok()?,
    );
    Some([
        (
            (uv1.x() + uv2.x() + uv3.x()) / 3.0,
            (uv1.y() + uv2.y() + uv3.y()) / 3.0,
        ),
        (0.5 * (uv1.x() + uv2.x()), 0.5 * (uv1.y() + uv2.y())),
        (0.5 * (uv2.x() + uv3.x()), 0.5 * (uv2.y() + uv3.y())),
        (0.5 * (uv3.x() + uv1.x()), 0.5 * (uv3.y() + uv1.y())),
    ])
}

fn accumulate_precise_edges(shape: &Shape, acc: &mut AabbAcc) -> Result<(), String> {
    for edge_shape in &collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let edge = topods::edge(edge_shape).map_err(|c| c.to_string())?;
        if BRepTool::degenerated(&edge).unwrap_or(false) {
            continue;
        }
        let Ok(curve) = BRepAdaptorCurve::with_edge(&edge) else {
            continue;
        };
        let (Ok(t0), Ok(t1)) = (curve.first_parameter(), curve.last_parameter()) else {
            continue;
        };
        if t0.is_finite() && t1.is_finite() && (t1 - t0).abs() > crate::tolerances::SINGULARITY_TOL
        {
            sample_curve_tight(&curve, t0, t1, acc);
        }
    }
    Ok(())
}

const CURVE_SAMPLES: usize = 64;

struct CurveGrid {
    ts: [f64; CURVE_SAMPLES + 1],
    pts: [[f64; 3]; CURVE_SAMPLES + 1],
    valid: [bool; CURVE_SAMPLES + 1],
}

fn sample_curve_tight(curve: &BRepAdaptorCurve, t0: f64, t1: f64, acc: &mut AabbAcc) {
    let grid = sample_curve_grid(curve, t0, t1, acc);
    for axis in 0usize..3 {
        refine_axis_extrema(curve, &grid, axis, acc);
    }
}

fn sample_curve_grid(curve: &BRepAdaptorCurve, t0: f64, t1: f64, acc: &mut AabbAcc) -> CurveGrid {
    let mut grid = CurveGrid {
        ts: [0.0; CURVE_SAMPLES + 1],
        pts: [[0.0; 3]; CURVE_SAMPLES + 1],
        valid: [false; CURVE_SAMPLES + 1],
    };
    for i in 0..=CURVE_SAMPLES {
        let u = t0 + (t1 - t0) * (i as f64 / CURVE_SAMPLES as f64);
        grid.ts[i] = u;
        if let Some(pt) = eval_finite_curve_pt(curve, u) {
            (grid.pts[i], grid.valid[i]) = (pt, true);
            acc.include(pt);
        }
    }
    grid
}

fn refine_axis_extrema(curve: &BRepAdaptorCurve, grid: &CurveGrid, axis: usize, acc: &mut AabbAcc) {
    let (min_idx, max_idx) = axis_extremum_indices(grid, axis);
    if let Some(idx) = min_idx {
        let range = [
            grid.ts[idx.saturating_sub(1)],
            grid.ts[(idx + 1).min(CURVE_SAMPLES)],
        ];
        refine_curve_extremum(curve, range, (axis, false), acc);
    }
    if let Some(idx) = max_idx {
        let range = [
            grid.ts[idx.saturating_sub(1)],
            grid.ts[(idx + 1).min(CURVE_SAMPLES)],
        ];
        refine_curve_extremum(curve, range, (axis, true), acc);
    }
}

fn axis_extremum_indices(grid: &CurveGrid, axis: usize) -> (Option<usize>, Option<usize>) {
    let (mut min_idx, mut max_idx): (Option<usize>, Option<usize>) = (None, None);
    for (i, (&is_valid, pt)) in grid.valid.iter().zip(grid.pts.iter()).enumerate() {
        if !is_valid {
            continue;
        }
        if min_idx.is_none_or(|best| pt[axis] < grid.pts[best][axis]) {
            min_idx = Some(i);
        }
        if max_idx.is_none_or(|best| pt[axis] > grid.pts[best][axis]) {
            max_idx = Some(i);
        }
    }
    (min_idx, max_idx)
}

struct GoldenBracket {
    lo: f64,
    hi: f64,
    c: f64,
    d: f64,
    pc: [f64; 3],
    pd: [f64; 3],
}

impl GoldenBracket {
    fn new(curve: &BRepAdaptorCurve, lo: f64, hi: f64, phi: f64) -> Option<Self> {
        let (c, d) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
        let (pc, pd) = (
            eval_finite_curve_pt(curve, c)?,
            eval_finite_curve_pt(curve, d)?,
        );
        Some(Self {
            lo,
            hi,
            c,
            d,
            pc,
            pd,
        })
    }

    fn step(&mut self, curve: &BRepAdaptorCurve, axis: usize, maximize: bool, phi: f64) -> bool {
        if is_better(self.pc[axis], self.pd[axis], maximize) {
            (self.hi, self.d, self.pd) = (self.d, self.c, self.pc);
            self.c = self.hi - phi * (self.hi - self.lo);
            eval_finite_curve_pt(curve, self.c).is_some_and(|next| {
                self.pc = next;
                true
            })
        } else {
            (self.lo, self.c, self.pc) = (self.c, self.d, self.pd);
            self.d = self.lo + phi * (self.hi - self.lo);
            eval_finite_curve_pt(curve, self.d).is_some_and(|next| {
                self.pd = next;
                true
            })
        }
    }

    fn include_into(&self, curve: &BRepAdaptorCurve, acc: &mut AabbAcc) {
        acc.include(self.pc);
        acc.include(self.pd);
        if let Some(mid) = eval_finite_curve_pt(curve, 0.5 * (self.lo + self.hi)) {
            acc.include(mid);
        }
    }
}

fn is_better(a: f64, b: f64, maximize: bool) -> bool {
    if maximize { a > b } else { a < b }
}

fn eval_finite_curve_pt(curve: &BRepAdaptorCurve, u: f64) -> Option<[f64; 3]> {
    let p = curve.value(u).ok()?;
    let pt = [p.x(), p.y(), p.z()];
    pt.iter().all(|v| v.is_finite()).then_some(pt)
}

fn refine_curve_extremum(
    curve: &BRepAdaptorCurve,
    [lo, hi]: [f64; 2],
    (axis, maximize): (usize, bool),
    acc: &mut AabbAcc,
) {
    let phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    if (hi - lo).abs() <= crate::tolerances::ULTRA_FINE_TOL {
        return;
    }
    let Some(mut b) = GoldenBracket::new(curve, lo, hi, phi) else {
        return;
    };
    for _ in 0..24 {
        if !b.step(curve, axis, maximize, phi) {
            break;
        }
    }
    b.include_into(curve, acc);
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
        if !include_face_triangulation(&mut acc, face_shape)? {
            return Ok(None);
        }
    }
    Ok(acc.finish())
}

fn include_face_triangulation(acc: &mut AabbAcc, face_shape: &Shape) -> Result<bool, String> {
    let face = topods::face(face_shape).map_err(|c| c.to_string())?;
    let (tri, loc) =
        BRepTool::triangulation(&face, mesh_purpose::NONE).map_err(|c| c.to_string())?;
    if tri.is_null() {
        return Ok(false);
    }
    let trsf = loc.transformation();
    for i in 1..=tri.nb_nodes() {
        let mut pt = tri.node(i).map_err(|c| c.to_string())?;
        pt.transform(trsf);
        acc.include([pt.x(), pt.y(), pt.z()]);
    }
    Ok(true)
}
