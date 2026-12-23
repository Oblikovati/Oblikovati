// SPDX-License-Identifier: GPL-2.0-only
//! One planar face per STL triangle, in the model unit, with the triangle as its display mesh.
//!
//! A dense mesh makes a face for each triangle, so each step that copies or meshes the whole
//! shape again costs seconds (#4410).
use super::import::scale_exchange_shape;
use crate::tolerances::CONFUSION_TOL;
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp::{self, Explorer},
    topods::{self, Shape},
};
use martensite_tkdestl::rw_stl::RwStl;
use martensite_tkernel::{
    message::ProgressRange, osd::CadPath, standard::Handle, tcollection::AsciiString,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::{
    gp::Point3,
    poly::{Triangle, Triangulation},
};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeShape, BRepBuilderAPIMakeShapeOnMesh,
};
use std::{fs::File, io::Read, path::Path};

/// The free text (80 bytes) and the triangle count.
const BINARY_HEADER: usize = 84;
const BINARY_TRIANGLE: u64 = 50;

/// Read the triangles of `path` as faces and scale them from the file unit to the model unit.
pub(super) fn read_scaled_stl(path: &Path, scale: f64) -> Result<Shape, String> {
    let mesh = read_stl_mesh(path)?;
    let shape =
        scaled_mesh_shape(&mesh, scale).map_err(|cause| format!("STL read {path:?}: {cause}"))?;
    attach_facet_meshes(&shape)?;
    Ok(shape)
}

/// Read the triangles of a binary or an ASCII file in the file unit.
/// Example: `read_stl_mesh(Path::new("part.stl"))?`.
pub(super) fn read_stl_mesh(path: &Path) -> Result<Handle<Triangulation>, String> {
    let name = path
        .to_str()
        .ok_or_else(|| format!("STL path {path:?}: expected valid UTF-8"))?;
    let progress = ProgressRange::default();
    match has_binary_length(path).map_err(|cause| format!("STL read {name:?}: {cause}"))? {
        true => RwStl::read_binary(&CadPath::new(name), &progress),
        false => RwStl::read_file(&AsciiString::from(name), &progress),
    }
    .map_err(|cause| format!("STL read {name:?}: {cause}"))
}

/// The triangle count at byte 80 gives the exact length of a binary file. The kernel looks only
/// for a byte above 127 at the start, and a simple part has none (#4420).
fn has_binary_length(path: &Path) -> std::io::Result<bool> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let mut start = [0_u8; BINARY_HEADER];
    if length < BINARY_HEADER as u64 {
        return Ok(false);
    }
    file.read_exact(&mut start)?;
    let [.., a, b, c, d] = start;
    let triangles = u64::from(u32::from_le_bytes([a, b, c, d]));
    Ok(length == BINARY_HEADER as u64 + BINARY_TRIANGLE * triangles)
}

/// Scaling the nodes gives the same facets as scaling the finished shape, without a second copy
/// of each face. The kernel makes no edge shorter than its confusion length, so a mesh whose
/// sides become that short is built in the file unit and scaled as a shape.
fn scaled_mesh_shape(mesh: &Handle<Triangulation>, scale: f64) -> Result<Shape, String> {
    let source = mesh.get().ok_or("expected a mesh with triangles")?;
    if shortest_side(source)? * scale <= CONFUSION_TOL {
        return scale_exchange_shape(&facet_shape(mesh)?, scale);
    }
    let scaled = source.copy();
    let nodes = scaled.get().ok_or("expected a copied mesh")?;
    for index in 1..=nodes.nb_nodes() {
        let node = nodes.node(index).map_err(|cause| cause.to_string())?;
        let moved = Point3::new(node.x() * scale, node.y() * scale, node.z() * scale);
        nodes
            .set_node(index, moved)
            .map_err(|cause| cause.to_string())?;
    }
    facet_shape(&scaled)
}

/// The shortest side with a length; the kernel leaves out triangles with a side of zero.
fn shortest_side(mesh: &Triangulation) -> Result<f64, String> {
    let mut shortest = f64::INFINITY;
    for index in 1..=mesh.nb_triangles() {
        let (a, b, c) = mesh
            .triangle(index)
            .map_err(|cause| cause.to_string())?
            .get();
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let from = mesh.node(from).map_err(|cause| cause.to_string())?;
            let side = from.distance(&mesh.node(to).map_err(|cause| cause.to_string())?);
            if side > 0.0 {
                shortest = shortest.min(side);
            }
        }
    }
    Ok(shortest)
}

fn facet_shape(mesh: &Handle<Triangulation>) -> Result<Shape, String> {
    let mut maker = BRepBuilderAPIMakeShapeOnMesh::new(mesh);
    maker
        .build(&ProgressRange::default())
        .map_err(|cause| cause.to_string())?;
    if !maker.is_done() {
        return Err("produced an empty shape".into());
    }
    Ok(maker.shape().map_err(|cause| cause.to_string())?.clone())
}

/// A flat facet is its own exact mesh. With it, the display does not copy and mesh the body.
fn attach_facet_meshes(shape: &Shape) -> Result<(), String> {
    let builder = BRepBuilder::default();
    let mut faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    while faces.more() {
        let face = topods::face(faces.current()).map_err(|cause| cause.to_string())?;
        let mesh = Handle::new(facet_mesh(faces.current())?);
        builder
            .update_face_triangulation(&face, &mesh, true)
            .map_err(|cause| cause.to_string())?;
        faces.next().map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn facet_mesh(face: &Shape) -> Result<Triangulation, String> {
    let corners = facet_corners(face)?;
    let mesh = Triangulation::with_sizes(3, 1, false, false).map_err(|cause| cause.to_string())?;
    for (index, corner) in (1..).zip(corners) {
        mesh.set_node(index, corner)
            .map_err(|cause| cause.to_string())?;
    }
    mesh.set_triangle(1, Triangle::new(1, 2, 3))
        .map_err(|cause| cause.to_string())?;
    mesh.set_deflection(0.0);
    Ok(mesh)
}

/// The start of each side, in the order of the outline.
fn facet_corners(face: &Shape) -> Result<[Point3; 3], String> {
    let mut corners = Vec::with_capacity(3);
    let mut sides = Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    while sides.more() {
        let side = topods::edge(sides.current()).map_err(|cause| cause.to_string())?;
        let start = topexp::first_vertex(&side, true);
        corners.push(BRepTool::pnt(&start).map_err(|cause| cause.to_string())?);
        sides.next().map_err(|cause| cause.to_string())?;
    }
    <[Point3; 3]>::try_from(corners)
        .map_err(|found| format!("STL facet with {} sides: expected 3", found.len()))
}

#[cfg(test)]
#[path = "stl_shape_tests.rs"]
mod tests;
