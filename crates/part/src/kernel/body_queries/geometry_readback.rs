// SPDX-License-Identifier: GPL-2.0-only
//! Exact B-Rep & NURBS geometry read-back (`body.edgeGeometry`, `body.faceGeometry`,
//! `brep.toDefinition`) in ADR-0044 canonical schema (G1, #4248).

use super::{
    definition_readback::{read_face, shape_to_brep_model, shared_edges},
    nurbs_extract::{edge_to_bspline_model, face_to_bspline_model},
    strokes::decode_hex_key,
};
use crate::kernel::{NamedSolid, transient_brep::POLE_EDGE};
use crate::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepCurveModel, BrepFaceModel, BrepLoopModel, BrepSurfaceModel,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
    surfacing::advanced_ops::is_trimmed,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Edge, Face, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::Orientation,
};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};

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
        let keys: Vec<_> = self
            .subentity_reference_keys(history, document)?
            .into_iter()
            .filter(|k| ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 2))
            .collect();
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
        let face = topods::face(&face_shape).map_err(|cause| cause.to_string())?;
        let edges = shared_edges(&face_shape)?;
        let read = read_face(&face_shape, &edges, as_nurbs)?;
        let trimmed = is_face_trimmed(&face, &read);
        let (surface, loops) = (read.surface, read.loops);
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

pub(crate) fn extract_edge_geometry(
    edge_shape: &Shape,
    as_nurbs: bool,
) -> Result<BodyEdgeGeometryOutput, String> {
    let edge = topods::edge(edge_shape).map_err(|c| c.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Err("cannot read 3D curve geometry of a degenerated edge".into());
    }
    let adaptor = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let t0 = adaptor.first_parameter().map_err(|c| c.to_string())?;
    let t1 = adaptor.last_parameter().map_err(|c| c.to_string())?;
    Ok(BodyEdgeGeometryOutput {
        curve: edge_curve_model(&edge, &adaptor, t0, t1, as_nurbs)?,
        param_range: [t0, t1],
        reversed: edge_shape.orientation() == Orientation::Reversed,
        form: curve_form_label(&adaptor),
    })
}

fn curve_form_label(adaptor: &BRepAdaptorCurve) -> Option<String> {
    if adaptor.is_periodic().unwrap_or(false) {
        Some("periodic".to_string())
    } else if adaptor.is_closed().unwrap_or(false) {
        Some("closed".to_string())
    } else {
        Some("open".to_string())
    }
}

fn edge_curve_model(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
    as_nurbs: bool,
) -> Result<BrepCurveModel, String> {
    if as_nurbs {
        extract_bspline_curve(edge, adaptor, t0, t1)
    } else {
        extract_analytic_or_bspline_curve(edge, adaptor, t0, t1)
    }
}

fn extract_analytic_or_bspline_curve(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BrepCurveModel, String> {
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        CurveType::Line => extract_line_curve(adaptor, t0, t1),
        CurveType::Circle => extract_circle_curve(adaptor, t0, t1),
        _ => extract_bspline_curve(edge, adaptor, t0, t1),
    }
}

fn extract_line_curve(
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BrepCurveModel, String> {
    let p0 = adaptor.value(t0).map_err(|cause| cause.to_string())?;
    let p1 = adaptor.value(t1).map_err(|cause| cause.to_string())?;
    Ok(BrepCurveModel {
        kind: "lineSegment".into(),
        points: Some(vec![p0.x(), p0.y(), p0.z(), p1.x(), p1.y(), p1.z()]),
        ..Default::default()
    })
}

fn extract_circle_curve(
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BrepCurveModel, String> {
    let circ = adaptor.circle().map_err(|c| c.to_string())?;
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

fn extract_bspline_curve(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BrepCurveModel, String> {
    let bs = edge_to_bspline_model(edge, adaptor, t0, t1)?;
    Ok(BrepCurveModel {
        kind: "bspline".into(),
        bspline: Some(bs),
        ..Default::default()
    })
}

pub(super) fn extract_face_surface(
    face: &Face,
    as_nurbs: bool,
) -> Result<BrepSurfaceModel, String> {
    let adaptor = BRepAdaptorSurface::with_face(face, true).map_err(|cause| cause.to_string())?;
    if as_nurbs {
        return extract_bspline_surface(face, &adaptor);
    }
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        SurfaceType::Plane => extract_plane_surface(&adaptor),
        SurfaceType::Cylinder => extract_cylinder_surface(&adaptor),
        SurfaceType::Cone => extract_cone_surface(&adaptor),
        SurfaceType::Sphere => extract_sphere_surface(&adaptor),
        SurfaceType::Torus => extract_torus_surface(&adaptor),
        _ => extract_bspline_surface(face, &adaptor),
    }
}

fn extract_plane_surface(adaptor: &BRepAdaptorSurface) -> Result<BrepSurfaceModel, String> {
    let pln = adaptor.plane().map_err(|cause| cause.to_string())?;
    let (o, n) = (pln.location(), pln.axis().direction());
    Ok(BrepSurfaceModel {
        kind: "plane".into(),
        origin: Some(vec![o.x(), o.y(), o.z()]),
        normal: Some(vec![n.x(), n.y(), n.z()]),
        ..Default::default()
    })
}

fn extract_cylinder_surface(adaptor: &BRepAdaptorSurface) -> Result<BrepSurfaceModel, String> {
    let cyl = adaptor.cylinder().map_err(|cause| cause.to_string())?;
    let (o, a) = (cyl.location(), cyl.axis().direction());
    Ok(BrepSurfaceModel {
        kind: "cylinder".into(),
        origin: Some(vec![o.x(), o.y(), o.z()]),
        axis: Some(vec![a.x(), a.y(), a.z()]),
        radius: cyl.radius(),
        ..Default::default()
    })
}

fn extract_cone_surface(adaptor: &BRepAdaptorSurface) -> Result<BrepSurfaceModel, String> {
    let cone = adaptor.cone().map_err(|cause| cause.to_string())?;
    let (o, a) = (cone.location(), cone.axis().direction());
    Ok(BrepSurfaceModel {
        kind: "cone".into(),
        origin: Some(vec![o.x(), o.y(), o.z()]),
        axis: Some(vec![a.x(), a.y(), a.z()]),
        radius: cone.ref_radius(),
        half_angle: cone.semi_angle(),
        ..Default::default()
    })
}

fn extract_sphere_surface(adaptor: &BRepAdaptorSurface) -> Result<BrepSurfaceModel, String> {
    let sph = adaptor.sphere().map_err(|cause| cause.to_string())?;
    let (o, a) = (sph.location(), sph.position().direction());
    Ok(BrepSurfaceModel {
        kind: "sphere".into(),
        origin: Some(vec![o.x(), o.y(), o.z()]),
        axis: Some(vec![a.x(), a.y(), a.z()]),
        radius: sph.radius(),
        ..Default::default()
    })
}

fn extract_torus_surface(adaptor: &BRepAdaptorSurface) -> Result<BrepSurfaceModel, String> {
    let tor = adaptor.torus().map_err(|cause| cause.to_string())?;
    let (o, a) = (tor.location(), tor.axis().direction());
    Ok(BrepSurfaceModel {
        kind: "torus".into(),
        origin: Some(vec![o.x(), o.y(), o.z()]),
        axis: Some(vec![a.x(), a.y(), a.z()]),
        major_radius: tor.major_radius(),
        minor_radius: tor.minor_radius(),
        ..Default::default()
    })
}

fn extract_bspline_surface(
    face: &Face,
    adaptor: &BRepAdaptorSurface,
) -> Result<BrepSurfaceModel, String> {
    let bs = face_to_bspline_model(face, adaptor)?;
    Ok(BrepSurfaceModel {
        kind: "bspline".into(),
        bspline: Some(bs),
        ..Default::default()
    })
}

/// A NURBS surface has natural sides, and a loop on these sides trims nothing. A loop without curves
/// in U and V counts as a trim. The other surfaces have no sides, thus each edge trims them, but not
/// the seam of a closed surface.
fn is_face_trimmed(face: &Face, read: &BrepFaceModel) -> bool {
    let kind = BRepAdaptorSurface::with_face(face, true).and_then(|it| it.get_type());
    match kind {
        Ok(SurfaceType::BSplineSurface) => is_trimmed(read).unwrap_or(true),
        _ => !is_only_seams(&read.loops),
    }
}

/// The loops use a seam two times, one time in each direction. A pole has no length.
fn is_only_seams(loops: &[BrepLoopModel]) -> bool {
    let sides = || loops.iter().flat_map(|trim| &trim.uses);
    let count = |edge: i32| sides().filter(|side| side.edge == edge).count();
    sides().all(|side| side.edge == POLE_EDGE || count(side.edge) == 2)
}

#[cfg(test)]
#[path = "geometry_readback_tests.rs"]
mod tests;
