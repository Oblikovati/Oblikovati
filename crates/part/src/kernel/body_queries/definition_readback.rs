// SPDX-License-Identifier: GPL-2.0-only
//! A native body as a B-Rep definition that the builder can turn into the same body (#4388).
use super::{
    geometry_readback::{extract_edge_geometry, extract_face_surface},
    nurbs_extract::extract_edge_pcurve,
};
use crate::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
        BrepLumpModel, BrepShellModel, BrepVertexModel, BrepWireModel, BsplineCurve2dModel,
    },
    kernel::transient_brep::{POLE_EDGE, canonical_frame},
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    topexp::{self, Explorer},
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Axis3};

/// Read any solid, sheet, or wire shape into a definition. A solid gives one lump.
/// Example: `shape_to_brep_model(&shape, true, false)?`.
pub fn shape_to_brep_model(
    shape: &Shape,
    is_solid_body: bool,
    as_nurbs: bool,
) -> Result<BrepBodyModel, String> {
    let vertices = unique(shape, ShapeEnum::Vertex, ShapeEnum::Shape).map_err(text)?;
    let edges = shared_edges(shape)?;
    let faces = unique(shape, ShapeEnum::Face, ShapeEnum::Shape).map_err(text)?;
    let solids = unique(shape, ShapeEnum::Solid, ShapeEnum::Shape).map_err(text)?;
    let read_faces = (1..=faces.extent())
        .map(|index| read_face(member(&faces, index)?, &edges, as_nurbs))
        .collect::<Result<_, String>>()?;
    Ok(BrepBodyModel {
        solid: is_solid_body && solids.extent() > 0,
        vertices: read_vertices(&vertices)?,
        edges: read_edges(&edges, &vertices, as_nurbs)?,
        faces: read_faces,
        lumps: read_lumps(shape, &solids, &faces, &edges)?,
    })
}

/// The edges that have a 3D curve; an edge at a surface pole belongs to its face only.
/// Example: `shared_edges(&face_shape)?.extent()`.
pub(super) fn shared_edges(shape: &Shape) -> Result<IndexedMapOfShape, String> {
    let mut edges = IndexedMapOfShape::default();
    for edge in Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape).map_err(text)? {
        if !is_pole(&edge)? {
            edges.add(edge.clone());
        }
    }
    Ok(edges)
}

/// Read the surface and the loops of one face, with indices into `edges`.
/// Example: `read_face(&face_shape, &shared_edges(&face_shape)?, false)?`.
pub(super) fn read_face(
    face_shape: &Shape,
    edges: &IndexedMapOfShape,
    as_nurbs: bool,
) -> Result<BrepFaceModel, String> {
    let face = topods::face(face_shape).map_err(text)?;
    let turn = match as_nurbs {
        true => FrameTurn::default(),
        false => FrameTurn::of_face(&BRepAdaptorSurface::with_face(&face, true).map_err(text)?)?,
    };
    let loops = read_face_loops(face_shape, &face, edges, turn)?;
    Ok(BrepFaceModel {
        surface: extract_face_surface(&face, as_nurbs)?,
        param_reversed: (face_shape.orientation() == Orientation::Reversed) != turn.mirrored,
        loops,
        trim_stages: Vec::new(),
        curves_on_surface: Vec::new(),
        associative_id: 0,
    })
}

fn read_face_loops(
    face_shape: &Shape,
    face: &topods::Face,
    edges: &IndexedMapOfShape,
    turn: FrameTurn,
) -> Result<Vec<BrepLoopModel>, String> {
    let wires = unique(face_shape, ShapeEnum::Wire, ShapeEnum::Shape).map_err(text)?;
    let mut loops = Vec::with_capacity(wires.extent());
    for index in 1..=wires.extent() {
        let lp = read_loop(member(&wires, index)?, face, edges, turn)?;
        if !lp.uses.is_empty() {
            loops.push(lp);
        }
    }
    Ok(loops)
}

fn read_loop(
    wire: &Shape,
    face: &topods::Face,
    edges: &IndexedMapOfShape,
    turn: FrameTurn,
) -> Result<BrepLoopModel, String> {
    let mut uses = Vec::new();
    for shape in Explorer::new(wire, ShapeEnum::Edge, ShapeEnum::Shape).map_err(text)? {
        let edge = topods::edge(&shape).map_err(text)?;
        uses.push(BrepEdgeUseModel {
            edge: match is_pole(&shape)? {
                true => POLE_EDGE,
                false => index_of(edges, &shape, "edge")?,
            },
            opposed: shape.orientation() == Orientation::Reversed,
            pcurve: extract_edge_pcurve(&edge, face).map(|pcurve| turn.applied(pcurve)),
        });
    }
    Ok(BrepLoopModel { uses })
}

/// The turn from the X direction of a native surface to the X direction that the builder uses.
#[derive(Clone, Copy, Default)]
struct FrameTurn {
    angle: f64,
    mirrored: bool,
}

impl FrameTurn {
    fn of_face(surface: &BRepAdaptorSurface) -> Result<Self, String> {
        let frame = match surface.get_type().map_err(text)? {
            SurfaceType::Cylinder => surface.cylinder().map_err(text)?.position(),
            SurfaceType::Cone => surface.cone().map_err(text)?.position(),
            SurfaceType::Sphere => surface.sphere().map_err(text)?.position(),
            SurfaceType::Torus => surface.torus().map_err(text)?.position(),
            _ => return Ok(Self::default()),
        };
        Self::to_canonical(&frame)
    }

    fn to_canonical(frame: &Axis3) -> Result<Self, String> {
        let canonical = canonical_frame(frame.location(), frame.direction())?;
        let x = frame.x_direction();
        Ok(Self {
            angle: x
                .dot(canonical.y_direction())
                .atan2(x.dot(canonical.x_direction())),
            mirrored: !frame.direct().map_err(text)?,
        })
    }

    fn applied(self, mut pcurve: BsplineCurve2dModel) -> BsplineCurve2dModel {
        let side = if self.mirrored { -1.0 } else { 1.0 };
        for pole in &mut pcurve.poles {
            pole.x = pole.x * side + self.angle;
        }
        pcurve
    }
}

fn read_vertices(vertices: &IndexedMapOfShape) -> Result<Vec<BrepVertexModel>, String> {
    let read = |index| {
        let vertex = topods::vertex(member(vertices, index)?).map_err(text)?;
        let position = BRepTool::pnt(&vertex).map_err(text)?;
        Ok(BrepVertexModel {
            position: position.coordinates().to_vec(),
            associative_id: 0,
        })
    };
    (1..=vertices.extent()).map(read).collect()
}

fn read_edges(
    edges: &IndexedMapOfShape,
    vertices: &IndexedMapOfShape,
    as_nurbs: bool,
) -> Result<Vec<BrepEdgeModel>, String> {
    let read = |index| {
        let shape = member(edges, index)?;
        let edge = topods::edge(shape).map_err(text)?;
        let (first, last) = topexp::vertices(&edge, false);
        Ok(BrepEdgeModel {
            curve: extract_edge_geometry(shape, as_nurbs)?.curve,
            start_vertex: index_of(vertices, &first, "start vertex")?,
            end_vertex: index_of(vertices, &last, "end vertex")?,
            associative_id: 0,
        })
    };
    (1..=edges.extent()).map(read).collect()
}

/// One lump for each solid, then one lump for the sheets and the free wires.
fn read_lumps(
    shape: &Shape,
    solids: &IndexedMapOfShape,
    faces: &IndexedMapOfShape,
    edges: &IndexedMapOfShape,
) -> Result<Vec<BrepLumpModel>, String> {
    let mut lumps = Vec::with_capacity(solids.extent() + 1);
    for index in 1..=solids.extent() {
        let shells = read_shells(member(solids, index)?, ShapeEnum::Shape, faces)?;
        lumps.push(BrepLumpModel {
            shells,
            wires: Vec::new(),
        });
    }
    if let Some(free) = read_free_lump(shape, faces, edges)? {
        lumps.push(free);
    }
    Ok(lumps)
}

fn read_free_lump(
    shape: &Shape,
    faces: &IndexedMapOfShape,
    edges: &IndexedMapOfShape,
) -> Result<Option<BrepLumpModel>, String> {
    let mut shells = read_shells(shape, ShapeEnum::Solid, faces)?;
    let wires = read_free_wires(shape, edges)?;
    let loose = indices_in(shape, ShapeEnum::Face, ShapeEnum::Shell, faces)?;
    if !loose.is_empty() {
        shells.push(BrepShellModel { faces: loose });
    }
    Ok((!shells.is_empty() || !wires.is_empty()).then_some(BrepLumpModel { shells, wires }))
}

/// The shells of `owner` that are not in a shape of the type `avoid`.
fn read_shells(
    owner: &Shape,
    avoid: ShapeEnum,
    faces: &IndexedMapOfShape,
) -> Result<Vec<BrepShellModel>, String> {
    let found = unique(owner, ShapeEnum::Shell, avoid).map_err(text)?;
    let shells = (1..=found.extent()).map(|index| {
        let shell = member(&found, index)?;
        let faces = indices_in(shell, ShapeEnum::Face, ShapeEnum::Shape, faces)?;
        Ok(BrepShellModel { faces })
    });
    shells.collect()
}

fn read_free_wires(shape: &Shape, edges: &IndexedMapOfShape) -> Result<Vec<BrepWireModel>, String> {
    let wires = unique(shape, ShapeEnum::Wire, ShapeEnum::Face).map_err(text)?;
    let mut read = Vec::with_capacity(wires.extent());
    for index in 1..=wires.extent() {
        let wire = member(&wires, index)?;
        let edges = indices_in(wire, ShapeEnum::Edge, ShapeEnum::Shape, edges)?;
        read.push(BrepWireModel { edges });
    }
    let loose = indices_in(shape, ShapeEnum::Edge, ShapeEnum::Wire, edges)?;
    if !loose.is_empty() {
        read.push(BrepWireModel { edges: loose });
    }
    Ok(read)
}

fn indices_in(
    owner: &Shape,
    kind: ShapeEnum,
    avoid: ShapeEnum,
    all: &IndexedMapOfShape,
) -> Result<Vec<i32>, String> {
    let found = unique(owner, kind, avoid).map_err(text)?;
    (1..=found.extent())
        .map(|index| index_of(all, member(&found, index)?, "entity"))
        .collect()
}

fn unique(shape: &Shape, kind: ShapeEnum, avoid: ShapeEnum) -> Result<IndexedMapOfShape, Failure> {
    let mut found = IndexedMapOfShape::default();
    for entity in Explorer::new(shape, kind, avoid)? {
        found.add(entity.clone());
    }
    Ok(found)
}

fn member(map: &IndexedMapOfShape, index: usize) -> Result<&Shape, String> {
    map.find_key(index).map_err(text)
}

fn index_of(map: &IndexedMapOfShape, entity: &Shape, label: &str) -> Result<i32, String> {
    let position = map.find_index(entity).checked_sub(1);
    let position = position.ok_or_else(|| format!("{label}: expected an entity of the body"))?;
    i32::try_from(position).map_err(|cause| format!("{label} {position}: {cause}"))
}

fn is_pole(edge: &Shape) -> Result<bool, String> {
    let edge = topods::edge(edge).map_err(text)?;
    BRepTool::degenerated(&edge).map_err(text)
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
