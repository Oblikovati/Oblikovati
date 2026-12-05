// SPDX-License-Identifier: GPL-2.0-only
//! Tight bounding-box computation for trimmed surface bodies (CAR-03, #4253).

use super::collect_unique_shapes;
use crate::checked_shape;
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::{
    bnd::{BoundingBox3, OrientedBoundingBox},
    poly::mesh_purpose,
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib, brep_builder_api::BRepBuilderAPIMakeShape,
};
use oblikovati_api::wire::BodyRangeBoxResult;

/// Compute tight axis-aligned bounds `[xmin, ymin, zmin, xmax, ymax, zmax]` for a surface shape
/// from its trimmed face tessellation (falling back to `BRepBndLib::add_optimal` when the shape
/// has no tessellated faces, e.g. 0-face wire bodies).
pub(super) fn surface_trimmed_aabb(shape: &Shape) -> Result<[f64; 6], String> {
    if let Some(bounds) = tessellated_facet_aabb(shape)? {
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
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut zmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    let mut zmax = f64::NEG_INFINITY;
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
            let (x, y, z) = (pt.x(), pt.y(), pt.z());
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            xmin = xmin.min(x);
            ymin = ymin.min(y);
            zmin = zmin.min(z);
            xmax = xmax.max(x);
            ymax = ymax.max(y);
            zmax = zmax.max(z);
        }
    }
    if !xmin.is_finite() || !xmax.is_finite() {
        return Ok(None);
    }
    Ok(Some([xmin, ymin, zmin, xmax, ymax, zmax]))
}
