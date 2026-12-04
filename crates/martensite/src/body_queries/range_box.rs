// SPDX-License-Identifier: GPL-2.0-only
//! Tight bounding-box computation for trimmed surface bodies (CAR-03, #4253).

use super::extract_facets;
use crate::checked_shape;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::bnd::{BoundingBox3, OrientedBoundingBox};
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
    let mut copier =
        checked_shape::copy_shape(shape, "body.rangeBox").map_err(|c| c.to_string())?;
    let copied = copier.shape().map_err(|c| c.to_string())?.clone();
    let mesher = BRepMeshIncrementalMesh::with_shape(&copied, 0.01, true, 0.5, false)
        .map_err(|cause| format!("body rangeBox (surface mesh): {cause}"))?;
    if !mesher.is_done() {
        return Ok(None);
    }
    let facets = extract_facets(&copied, false)?;
    let Some(coords) = facets.vertex_coordinates else {
        return Ok(None);
    };
    if coords.len() < 3 {
        return Ok(None);
    }
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut zmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    let mut zmax = f64::NEG_INFINITY;
    for &[x, y, z] in coords.as_chunks::<3>().0 {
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
    if !xmin.is_finite() || !xmax.is_finite() {
        return Ok(None);
    }
    Ok(Some([xmin, ymin, zmin, xmax, ymax, zmax]))
}
