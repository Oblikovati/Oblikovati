// SPDX-License-Identifier: GPL-2.0-only
//! A face as a file with splines has it, for the check before a data transfer (#4405).

use super::{
    border_edges::edges_of, edge_length::length_to, locator_geometry::edge_place,
    mesh_deviation::mesh_vertices::mesh_vertices, nurbs_extract::face_to_bspline_model,
};
use crate::feature::non_parametric_base::BsplineSurfaceModel;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;

type Vec3 = [f64; 3];

/// The spline that a data transfer writes for the surface of `face`.
pub(crate) fn transfer_form(face: &Shape) -> Result<BsplineSurfaceModel, String> {
    let face = topods::face(face).map_err(text)?;
    let adaptor = BRepAdaptorSurface::with_face(&face, true).map_err(text)?;
    face_to_bspline_model(&face, &adaptor)
}

/// The length in cm and the middle of each edge. An edge that is only a point has no length.
pub(crate) fn edge_lengths(face: &Shape) -> Result<Vec<(f64, Vec3)>, String> {
    let edges = edges_of(face)?;
    let sized = edges
        .iter()
        .map(|edge| Ok((length_to(edge, 1.0)?, edge_place(edge, 0.5)?)));
    let points = point_edges(face)?.into_iter().map(|at| Ok((0.0, at)));
    sized.chain(points).collect()
}

/// The edges of a face that have a length.
pub(crate) fn border_shapes(face: &Shape) -> Result<Vec<Shape>, String> {
    edges_of(face)
}

/// The places of the edges that are only a point, such as the tip of a cone.
fn point_edges(face: &Shape) -> Result<Vec<Vec3>, String> {
    let edges = Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape).map_err(text)?;
    let mut found = Vec::new();
    for shape in edges {
        let edge = topods::edge(&shape).map_err(text)?;
        if BRepTool::degenerated(&edge).map_err(text)? {
            found.extend(mesh_vertices(&shape)?.first());
        }
    }
    Ok(found)
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
