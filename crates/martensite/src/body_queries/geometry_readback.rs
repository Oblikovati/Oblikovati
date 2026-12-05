// SPDX-License-Identifier: GPL-2.0-only
//! Exact B-Rep & NURBS geometry read-back (`body.edgeGeometry`, `body.faceGeometry`,
//! `brep.toDefinition`) in ADR-0044 canonical schema (G1, #4248).

use super::{
    collect_unique_shapes,
    nurbs_extract::{edge_to_bspline_model, extract_edge_pcurve, face_to_bspline_model},
    strokes::decode_hex_key,
};
use crate::NamedSolid;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::{self, Explorer},
    topods::{self, Edge, Face, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};
use oblikovati_model::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel,
        BrepLoopModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel,
        BrepWireModel,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
};
/// Exact edge curve read-back payload matching `Oblikovati.API` `wire.BodyEdgeGeometryResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyEdgeGeometryOutput {
    pub curve: BrepCurveModel,
    pub param_range: [f64; 2],
    pub reversed: bool,
    pub form: Option<String>,
}

/// Exact face surface + trim loops read-back payload matching `Oblikovati.API` `wire.BodyFaceGeometryResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyFaceGeometryOutput {
    pub surface: BrepSurfaceModel,
    pub trimmed: bool,
    pub loops: Option<Vec<BrepLoopModel>>,
}

impl NamedSolid {
    /// Resolve an edge reference key (hex-encoded or raw bytes) to its native Martensite `Shape`.
    pub(crate) fn resolve_edge_by_wire_key<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
    ) -> Result<&'a Shape, String> {
        if let Ok(bytes) = decode_hex_key(edge_key)
            && let Ok(edge) = self.native_edge(history, document, &bytes)
        {
            return Ok(edge);
        }
        self.native_edge(history, document, edge_key.as_bytes())
            .map_err(|_| format!("no edge with key {edge_key:?} on body"))
    }

    /// Resolve a 0-based edge index to its hex-encoded persistent reference key.
    pub fn edge_wire_key_at(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_index: usize,
    ) -> Result<String, String> {
        let mut keys = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            if let Ok(env) = ReferenceEnvelope::decode(&key)
                && env.kind == 2
            {
                keys.push(key);
            }
        }
        let key = keys.get(edge_index).ok_or_else(|| {
            format!(
                "edgeIndex {edge_index}: expected an index in 0..{}",
                keys.len()
            )
        })?;
        Ok(super::hex_key(key))
    }

    /// Extract exact analytic or NURBS curve geometry for one edge (`body.edgeGeometry`).
    pub fn body_edge_geometry(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
        as_nurbs: bool,
    ) -> Result<BodyEdgeGeometryOutput, String> {
        let edge_shape = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        extract_edge_geometry(edge_shape, as_nurbs)
    }

    /// Extract exact analytic or NURBS surface geometry and trim loops for one face (`body.faceGeometry`).
    pub fn body_face_geometry(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        as_nurbs: bool,
    ) -> Result<BodyFaceGeometryOutput, String> {
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let surface = extract_face_surface(&face, as_nurbs)?;
        let face_edges = collect_unique_shapes(face_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
        let loops = extract_face_loops(face_shape, &face, &face_edges)?;
        let trimmed = is_face_trimmed(&face, &loops);
        Ok(BodyFaceGeometryOutput {
            surface,
            trimmed,
            loops: (!loops.is_empty()).then_some(loops),
        })
    }

    /// Export this entire body into a round-trippable ADR-0044 `BrepBodyModel` (`brep.toDefinition`).
    pub fn body_to_definition(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        as_nurbs: bool,
    ) -> Result<BrepBodyModel, String> {
        let shape = self.native_shape(history, document)?;
        shape_to_brep_model(shape, !self.is_surface(), as_nurbs)
    }
}

/// Export any Martensite `Shape` into an ADR-0044 `BrepBodyModel`.
pub fn shape_to_brep_model(
    shape: &Shape,
    is_solid_body: bool,
    as_nurbs: bool,
) -> Result<BrepBodyModel, String> {
    let vertex_shapes = collect_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let edge_shapes = collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let face_shapes = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;

    let mut vertices = Vec::with_capacity(vertex_shapes.len());
    for v_shape in &vertex_shapes {
        let v = topods::vertex(v_shape).map_err(|cause| cause.to_string())?;
        let p = BRepTool::pnt(&v).map_err(|cause| cause.to_string())?;
        vertices.push(BrepVertexModel {
            position: vec![p.x(), p.y(), p.z()],
            associative_id: 0,
        });
    }

    let mut edges = Vec::with_capacity(edge_shapes.len());
    for e_shape in &edge_shapes {
        let edge_geom = extract_edge_geometry(e_shape, as_nurbs)?;
        let edge = topods::edge(e_shape).map_err(|cause| cause.to_string())?;
        let (v_first, v_last) = topexp::vertices(&edge, false);
        let start_vertex = find_vertex_index(&vertex_shapes, &Shape::from(v_first), &vertices);
        let end_vertex = find_vertex_index(&vertex_shapes, &Shape::from(v_last), &vertices);
        edges.push(BrepEdgeModel {
            curve: edge_geom.curve,
            start_vertex,
            end_vertex,
            associative_id: 0,
        });
    }

    let mut faces = Vec::with_capacity(face_shapes.len());
    for f_shape in &face_shapes {
        let face = topods::face(f_shape).map_err(|cause| cause.to_string())?;
        let surface = extract_face_surface(&face, as_nurbs)?;
        let loops = extract_face_loops(f_shape, &face, &edge_shapes)?;
        faces.push(BrepFaceModel {
            surface,
            param_reversed: f_shape.orientation() == Orientation::Reversed,
            loops,
            curves_on_surface: Vec::new(),
            associative_id: 0,
        });
    }

    let shell_shapes = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
    let mut shells = Vec::new();
    for sh_shape in &shell_shapes {
        let sh_faces = collect_unique_shapes(sh_shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let indices: Vec<i32> = sh_faces
            .iter()
            .filter_map(|sf| face_shapes.iter().position(|f| f.is_same(sf)))
            .map(|i| i as i32)
            .collect();
        if !indices.is_empty() {
            shells.push(BrepShellModel { faces: indices });
        }
    }
    if shells.is_empty() && !faces.is_empty() {
        shells.push(BrepShellModel {
            faces: (0..faces.len()).map(|i| i as i32).collect(),
        });
    }

    let free_wire_shapes = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?;
    let mut wires = Vec::new();
    for w_shape in &free_wire_shapes {
        let w_edges = collect_unique_shapes(w_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
        let indices: Vec<i32> = w_edges
            .iter()
            .filter_map(|we| edge_shapes.iter().position(|e| e.is_same(we)))
            .map(|i| i as i32)
            .collect();
        if !indices.is_empty() {
            wires.push(BrepWireModel { edges: indices });
        }
    }
    if wires.is_empty() && faces.is_empty() && !edges.is_empty() {
        wires.push(BrepWireModel {
            edges: (0..edges.len()).map(|i| i as i32).collect(),
        });
    }

    let lumps = if !shells.is_empty() || !wires.is_empty() {
        vec![BrepLumpModel { shells, wires }]
    } else {
        Vec::new()
    };

    let solid_count = collect_unique_shapes(shape, ShapeEnum::Solid, ShapeEnum::Shape)?.len();
    Ok(BrepBodyModel {
        solid: is_solid_body && solid_count > 0,
        vertices,
        edges,
        faces,
        lumps,
    })
}

pub(crate) fn extract_edge_geometry(
    edge_shape: &Shape,
    as_nurbs: bool,
) -> Result<BodyEdgeGeometryOutput, String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Err("cannot read 3D curve geometry of a degenerated edge".into());
    }
    let adaptor = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let t0 = adaptor
        .first_parameter()
        .map_err(|cause| cause.to_string())?;
    let t1 = adaptor
        .last_parameter()
        .map_err(|cause| cause.to_string())?;
    let reversed = edge_shape.orientation() == Orientation::Reversed;
    let form = if adaptor.is_periodic().unwrap_or(false) {
        Some("periodic".to_string())
    } else if adaptor.is_closed().unwrap_or(false) {
        Some("closed".to_string())
    } else {
        Some("open".to_string())
    };
    let curve = if as_nurbs {
        let bs = edge_to_bspline_model(&edge, &adaptor, t0, t1)?;
        BrepCurveModel {
            kind: "bspline".into(),
            bspline: Some(bs),
            ..Default::default()
        }
    } else {
        extract_analytic_or_bspline_curve(&edge, &adaptor, t0, t1)?
    };
    Ok(BodyEdgeGeometryOutput {
        curve,
        param_range: [t0, t1],
        reversed,
        form,
    })
}

fn extract_analytic_or_bspline_curve(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BrepCurveModel, String> {
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        CurveType::Line => {
            let p0 = adaptor.value(t0).map_err(|cause| cause.to_string())?;
            let p1 = adaptor.value(t1).map_err(|cause| cause.to_string())?;
            Ok(BrepCurveModel {
                kind: "lineSegment".into(),
                points: Some(vec![p0.x(), p0.y(), p0.z(), p1.x(), p1.y(), p1.z()]),
                ..Default::default()
            })
        }
        CurveType::Circle => {
            let circ = adaptor.circle().map_err(|cause| cause.to_string())?;
            let c = circ.location();
            let n = circ.axis().direction();
            let r = circ.x_axis().direction();
            Ok(BrepCurveModel {
                kind: "arc".into(),
                center: Some(vec![c.x(), c.y(), c.z()]),
                normal: Some(vec![n.x(), n.y(), n.z()]),
                ref_dir: Some(vec![r.x(), r.y(), r.z()]),
                radius: circ.radius(),
                start_angle: t0,
                sweep_angle: t1 - t0,
                ..Default::default()
            })
        }
        _ => {
            let bs = edge_to_bspline_model(edge, adaptor, t0, t1)?;
            Ok(BrepCurveModel {
                kind: "bspline".into(),
                bspline: Some(bs),
                ..Default::default()
            })
        }
    }
}

fn extract_face_surface(face: &Face, as_nurbs: bool) -> Result<BrepSurfaceModel, String> {
    let adaptor = BRepAdaptorSurface::with_face(face, true).map_err(|cause| cause.to_string())?;
    if as_nurbs {
        let bs = face_to_bspline_model(face, &adaptor)?;
        return Ok(BrepSurfaceModel {
            kind: "bspline".into(),
            bspline: Some(bs),
            ..Default::default()
        });
    }
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        SurfaceType::Plane => {
            let pln = adaptor.plane().map_err(|cause| cause.to_string())?;
            let o = pln.location();
            let n = pln.axis().direction();
            Ok(BrepSurfaceModel {
                kind: "plane".into(),
                origin: Some(vec![o.x(), o.y(), o.z()]),
                normal: Some(vec![n.x(), n.y(), n.z()]),
                ..Default::default()
            })
        }
        SurfaceType::Cylinder => {
            let cyl = adaptor.cylinder().map_err(|cause| cause.to_string())?;
            let o = cyl.location();
            let a = cyl.axis().direction();
            Ok(BrepSurfaceModel {
                kind: "cylinder".into(),
                origin: Some(vec![o.x(), o.y(), o.z()]),
                axis: Some(vec![a.x(), a.y(), a.z()]),
                radius: cyl.radius(),
                ..Default::default()
            })
        }
        SurfaceType::Cone => {
            let cone = adaptor.cone().map_err(|cause| cause.to_string())?;
            let o = cone.location();
            let a = cone.axis().direction();
            Ok(BrepSurfaceModel {
                kind: "cone".into(),
                origin: Some(vec![o.x(), o.y(), o.z()]),
                axis: Some(vec![a.x(), a.y(), a.z()]),
                radius: cone.ref_radius(),
                half_angle: cone.semi_angle(),
                ..Default::default()
            })
        }
        SurfaceType::Sphere => {
            let sph = adaptor.sphere().map_err(|cause| cause.to_string())?;
            let o = sph.location();
            Ok(BrepSurfaceModel {
                kind: "sphere".into(),
                origin: Some(vec![o.x(), o.y(), o.z()]),
                radius: sph.radius(),
                ..Default::default()
            })
        }
        SurfaceType::Torus => {
            let tor = adaptor.torus().map_err(|cause| cause.to_string())?;
            let o = tor.location();
            let a = tor.axis().direction();
            Ok(BrepSurfaceModel {
                kind: "torus".into(),
                origin: Some(vec![o.x(), o.y(), o.z()]),
                axis: Some(vec![a.x(), a.y(), a.z()]),
                major_radius: tor.major_radius(),
                minor_radius: tor.minor_radius(),
                ..Default::default()
            })
        }
        _ => {
            let bs = face_to_bspline_model(face, &adaptor)?;
            Ok(BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bs),
                ..Default::default()
            })
        }
    }
}

fn extract_face_loops(
    face_shape: &Shape,
    face: &Face,
    body_edges: &[Shape],
) -> Result<Vec<BrepLoopModel>, String> {
    let wire_shapes = collect_unique_shapes(face_shape, ShapeEnum::Wire, ShapeEnum::Shape)?;
    let mut loops = Vec::with_capacity(wire_shapes.len());
    for w_shape in &wire_shapes {
        let mut uses = Vec::new();
        for edge_shape in Explorer::new(w_shape, ShapeEnum::Edge, ShapeEnum::Shape)
            .map_err(|cause| cause.to_string())?
        {
            let Ok(edge) = topods::edge(&edge_shape) else {
                continue;
            };
            if BRepTool::degenerated(&edge).unwrap_or(false) {
                continue;
            }
            let Some(edge_idx) = body_edges.iter().position(|e| e.is_same(&edge_shape)) else {
                continue;
            };
            let pcurve = extract_edge_pcurve(&edge, face);
            uses.push(BrepEdgeUseModel {
                edge: edge_idx as i32,
                opposed: edge_shape.orientation() == Orientation::Reversed,
                pcurve,
            });
        }
        if !uses.is_empty() {
            loops.push(BrepLoopModel { uses });
        }
    }
    Ok(loops)
}

fn is_face_trimmed(face: &Face, loops: &[BrepLoopModel]) -> bool {
    if loops.len() > 1 {
        return true;
    }
    let Ok(adaptor) = BRepAdaptorSurface::with_face(face, true) else {
        return !loops.is_empty();
    };
    !matches!(adaptor.get_type(), Ok(SurfaceType::BSplineSurface)) && !loops.is_empty()
}

fn find_vertex_index(
    vertex_shapes: &[Shape],
    target: &Shape,
    vertices: &[BrepVertexModel],
) -> i32 {
    if let Some(pos) = vertex_shapes.iter().position(|v| v.is_same(target)) {
        return pos as i32;
    }
    let Ok(v) = topods::vertex(target) else {
        return 0;
    };
    let Ok(p) = BRepTool::pnt(&v) else {
        return 0;
    };
    let mut best = 0usize;
    let mut best_d2 = f64::INFINITY;
    for (idx, vm) in vertices.iter().enumerate() {
        if vm.position.len() == 3 {
            let dx = vm.position[0] - p.x();
            let dy = vm.position[1] - p.y();
            let dz = vm.position[2] - p.z();
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 < best_d2 {
                best_d2 = d2;
                best = idx;
            }
        }
    }
    best as i32
}
