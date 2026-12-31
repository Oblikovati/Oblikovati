// SPDX-License-Identifier: GPL-2.0-only
//! The corners of a body that a mesh tool made (#4405).

use crate::kernel::body_queries::{collect_unique_shapes, facets::has_exact_mesh};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::geom_abs::SurfaceType;

/// Whether each face of a body is a flat triangle, as the tools for a mesh make it. One triangle alone
/// is a flat surface.
pub(crate) fn is_mesh(body: &Shape) -> Result<bool, String> {
    if has_exact_mesh(body, false)? {
        return Ok(true);
    }
    let faces = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape).map_err(text)?;
    let mut count = 0;
    for face in faces {
        if !is_flat_triangle(&face)? {
            return Ok(false);
        }
        count += 1;
    }
    Ok(count > 1)
}

fn is_flat_triangle(face: &Shape) -> Result<bool, String> {
    let sides = Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape).map_err(text)?;
    if sides.take(4).count() != 3 {
        return Ok(false);
    }
    let surface = BRepAdaptorSurface::with_face(&topods::face(face).map_err(text)?, false);
    Ok(matches!(
        surface.map_err(text)?.get_type(),
        Ok(SurfaceType::Plane)
    ))
}

/// The place of each corner of a mesh, one time.
pub(crate) fn mesh_vertices(body: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let corners = collect_unique_shapes(body, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let place = |corner: &Shape| {
        let at = topods::vertex(corner)
            .and_then(|corner| BRepTool::pnt(&corner))
            .map_err(text)?;
        Ok([at.x(), at.y(), at.z()])
    };
    corners.iter().map(place).collect()
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
