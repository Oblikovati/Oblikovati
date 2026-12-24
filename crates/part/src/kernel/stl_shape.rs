// SPDX-License-Identifier: GPL-2.0-only
//! One planar face per STL triangle, in the model unit, with the triangle as its display mesh.
//! Closed shells are solids; a mesh with an open shell stays a surface of loose facets.
//!
//! A dense mesh makes a face for each triangle, so each step that copies or meshes the whole
//! shape again costs seconds (#4410).
use super::{
    import::scale_exchange_shape,
    mesh_shells::{Corners, closed_shells},
    named_bytes::with_named_bytes,
    transient_brep::nest_solids,
};
use crate::tolerances::CONFUSION_TOL;
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp::{self, Explorer},
    topods::{self, Compound, Shape, Shell, Solid},
};
use martensite_tkdestl::rw_stl::RwStl;
use martensite_tkernel::{
    message::ProgressRange,
    osd::CadPath,
    standard::{Failure, Handle},
    tcollection::AsciiString,
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::{
    gp::Point3,
    poly::{Triangle, Triangulation},
};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeShape, BRepBuilderAPIMakeShapeOnMesh,
};

/// The free text (80 bytes) and the triangle count.
const BINARY_HEADER: usize = 84;
const BINARY_TRIANGLE: u64 = 50;

/// Read the triangles of a file as faces and scale them from the file unit to the model unit.
/// The errors show `name`.
pub(super) fn read_scaled_stl(name: &str, bytes: &[u8], scale: f64) -> Result<Shape, String> {
    let mesh = read_stl_mesh(name, bytes)?;
    let shape =
        scaled_mesh_shape(&mesh, scale).map_err(|cause| format!("STL read {name:?}: {cause}"))?;
    attach_facet_meshes(&shape)?;
    Ok(shape)
}

/// Read the triangles of a binary or an ASCII file in the file unit.
/// Example: `read_stl_mesh("part.stl", &std::fs::read("part.stl")?)?`.
pub(super) fn read_stl_mesh(name: &str, bytes: &[u8]) -> Result<Handle<Triangulation>, String> {
    let progress = ProgressRange::default();
    with_named_bytes(bytes, |file| match has_binary_length(bytes) {
        true => RwStl::read_binary(&CadPath::new(file), &progress),
        false => RwStl::read_file(&AsciiString::from(file), &progress),
    })
    .map_err(|cause| format!("STL read {name:?}: {cause}"))
}

/// The triangle count at byte 80 gives the exact length of a binary file. The kernel looks only
/// for a byte above 127 at the start, and a simple part has none (#4420).
fn has_binary_length(bytes: &[u8]) -> bool {
    let Some(([.., a, b, c, d], facets)) = bytes.split_first_chunk::<BINARY_HEADER>() else {
        return false;
    };
    let triangles = u64::from(u32::from_le_bytes([*a, *b, *c, *d]));
    facets.len() as u64 == BINARY_TRIANGLE * triangles
}

/// Scaling the nodes gives the same facets as scaling the finished shape, without a second copy
/// of each face. The kernel makes no edge shorter than its confusion length, so a mesh whose
/// sides become that short is built in the file unit and scaled as a shape.
fn scaled_mesh_shape(mesh: &Handle<Triangulation>, scale: f64) -> Result<Shape, String> {
    let source = mesh.get().ok_or("expected a mesh with triangles")?;
    if shortest_side(source)? * scale <= CONFUSION_TOL {
        return scale_exchange_shape(&body_shape(mesh)?, scale);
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
    body_shape(&scaled)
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

/// Solids when each shell is closed, else the loose facets. A shell in another one is its void.
fn body_shape(mesh: &Handle<Triangulation>) -> Result<Shape, String> {
    let source = mesh.get().ok_or("expected a mesh with triangles")?;
    let Some(shells) = closed_shells(source)? else {
        return facet_shape(mesh);
    };
    let mut solids = Vec::with_capacity(shells.len());
    for shell in &shells {
        // The kernel leaves out a facet without area, thus the shell is open there.
        let Some(solid) = shell_solid(source, shell)? else {
            return facet_shape(mesh);
        };
        solids.push(solid);
    }
    let mut bodies = nest_solids(solids)?;
    if bodies.len() == 1 {
        return Ok(bodies.remove(0));
    }
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    for body in &bodies {
        builder
            .add(&mut compound, body)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(compound.into())
}

fn shell_solid(mesh: &Triangulation, corners: &[Corners]) -> Result<Option<Solid>, String> {
    let text = |cause: Failure| cause.to_string();
    let facets = facet_shape(&Handle::new(part_mesh(mesh, corners)?))?;
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let faces = Explorer::new(&facets, ShapeEnum::Face, ShapeEnum::Shape).map_err(text)?;
    let mut count = 0;
    for face in faces {
        builder.add(&mut shell, &face).map_err(text)?;
        count += 1;
    }
    if count != corners.len() {
        return Ok(None);
    }
    shell.set_closed(true).map_err(text)?;
    let mut solid = Solid::default();
    builder.make_solid(&mut solid);
    builder.add(&mut solid, &shell).map_err(text)?;
    Ok(Some(solid))
}

/// The triangles `corners` with their own nodes only.
fn part_mesh(mesh: &Triangulation, corners: &[Corners]) -> Result<Triangulation, String> {
    let text = |cause: Failure| cause.to_string();
    let mut used: Vec<i32> = corners.iter().flatten().copied().collect();
    used.sort_unstable();
    used.dedup();
    let part = Triangulation::with_sizes(size(used.len())?, size(corners.len())?, false, false)
        .map_err(text)?;
    for (index, node) in (1..).zip(&used) {
        part.set_node(index, mesh.node(*node).map_err(text)?)
            .map_err(text)?;
    }
    let place = |node: i32| used.partition_point(|known| *known < node) as i32 + 1;
    for (index, corners) in (1..).zip(corners) {
        let [a, b, c] = corners.map(place);
        part.set_triangle(index, Triangle::new(a, b, c))
            .map_err(text)?;
    }
    Ok(part)
}

fn size(count: usize) -> Result<i32, String> {
    i32::try_from(count)
        .map_err(|_| format!("mesh of {count} items: expected at most {}", i32::MAX))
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
        // The mesh belongs to the face itself; the shell of a void uses the face reversed.
        let own = faces.current().oriented(Orientation::Forward);
        let mesh = Handle::new(facet_mesh(&own)?);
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
