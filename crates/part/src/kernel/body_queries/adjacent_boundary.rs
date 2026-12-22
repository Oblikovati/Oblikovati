// SPDX-License-Identifier: GPL-2.0-only
//! Topological lookup of an adjacent B-Spline surface boundary edge from a B-Rep edge key
//! via face incidence and 2D UV p-curve parameter classification (zero 3D proximity) (#4251).

use super::{
    collect_unique_shapes,
    nurbs_extract::{extract_edge_pcurve, face_to_bspline_model},
};
use crate::{
    feature::non_parametric_base::BsplineCurve2dModel,
    history::DocumentEditHistory,
    identity::DocumentGuid,
    kernel::NamedSolid,
    surfacing::{primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge},
    tolerances::CURVE_PARAM_KNOT_TOL,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    brep_tools::{is_really_closed, outer_wire},
    topods::{self, Edge, Face, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;

impl NamedSolid {
    /// Resolve the adjacent B-Spline surface patch and exact natural boundary side incident
    /// to `edge_key` using B-Rep face-edge topology and 2D p-curve UV bounds (no 3D proximity).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::{DocumentGuid, HasEvaluationScope};
    /// use oblikovati_part::legacy::kernel::NamedSolid;
    /// fn lookup(s: &NamedSolid, h: &(dyn HasEvaluationScope + 'static), g: DocumentGuid, k: &str) {
    ///     let _ = s.adjacent_bspline_boundary_for_edge(h, g, k);
    /// }
    /// ```
    pub fn adjacent_bspline_boundary_for_edge(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
    ) -> Result<Option<(NurbsSurfacePatch, SurfaceBoundaryEdge, String)>, String> {
        let edge_shape = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
        for key in self.face_reference_keys(history, document)? {
            let face_shape = self.native_face(history, document, &key)?;
            if let Some((patch, side)) = match_incident_face(&edge, edge_shape, face_shape)? {
                return Ok(Some((patch, side, super::hex_key(&key))));
            }
        }
        Ok(None)
    }

    /// Integrate the exact perimeter length in centimeters of the closed edge loop
    /// belonging to face (outer wire) or containing edge `entity_key` (canonical face order).
    pub(crate) fn body_loop_length_cm(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        entity_key: &str,
    ) -> Result<f64, String> {
        if let Ok(face_shape) = self.resolve_face_by_wire_key(history, document, entity_key) {
            return face_outer_loop_length_cm(face_shape);
        }
        let edge = self.resolve_edge_by_wire_key(history, document, entity_key)?;
        if let Some(len) = self.incident_face_loop_length_cm(history, document, edge)? {
            return Ok(len);
        }
        let body = self.native_shape(history, document)?;
        wire_only_loop_length_cm(body, edge, entity_key)
    }

    /// Return canonical hex keys of all faces topologically incident to `edge_key` (sorted).
    pub(crate) fn incident_face_keys_for_edge(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
    ) -> Result<Vec<String>, String> {
        let edge = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        let mut keys = self.face_reference_keys(history, document)?;
        keys.sort_by_key(|k| super::hex_key(k));
        let mut incident = Vec::new();
        for key in keys {
            let face = self.native_face(history, document, &key)?;
            if face_contains_edge(face, edge)? {
                incident.push(super::hex_key(&key));
            }
        }
        Ok(incident)
    }

    fn incident_face_loop_length_cm(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge: &Shape,
    ) -> Result<Option<f64>, String> {
        let mut keys = self.face_reference_keys(history, document)?;
        keys.sort_by_key(|k| super::hex_key(k));
        for key in keys {
            let face_shape = self.native_face(history, document, &key)?;
            if let Some(len) = face_loop_length_for_edge(face_shape, edge)? {
                return Ok(Some(len));
            }
        }
        Ok(None)
    }
}

pub(crate) fn face_outer_loop_length_cm(face_shape: &Shape) -> Result<f64, String> {
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    let wire = outer_wire(&face).map_err(|cause| cause.to_string())?;
    sum_wire_edges_length_cm(wire.as_ref(), Some(&face))
}

fn face_loop_length_for_edge(
    face_shape: &Shape,
    target_edge: &Shape,
) -> Result<Option<f64>, String> {
    let wires = collect_unique_shapes(face_shape, ShapeEnum::Wire, ShapeEnum::Shape)?;
    let Some(wire) = find_wire_containing_edge(&wires, target_edge)? else {
        return Ok(None);
    };
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    sum_wire_edges_length_cm(wire, Some(&face)).map(Some)
}

fn wire_only_loop_length_cm(body: &Shape, edge: &Shape, entity_key: &str) -> Result<f64, String> {
    let wires = collect_unique_shapes(body, ShapeEnum::Wire, ShapeEnum::Shape)?;
    let mut lengths = Vec::new();
    for wire in &wires {
        if wire.closed().map_err(|cause| cause.to_string())? && wire_contains_edge(wire, edge)? {
            lengths.push(sum_wire_edges_length_cm(wire, None)?);
        }
    }
    lengths.sort_by(f64::total_cmp);
    lengths.into_iter().next().ok_or_else(|| {
        format!("keyA {entity_key:?}: edge does not belong to a closed wire loop on body")
    })
}

fn find_wire_containing_edge<'a>(
    wires: &'a [Shape],
    target: &Shape,
) -> Result<Option<&'a Shape>, String> {
    for wire in wires {
        if wire_contains_edge(wire, target)? {
            return Ok(Some(wire));
        }
    }
    Ok(None)
}

fn wire_contains_edge(wire: &Shape, target: &Shape) -> Result<bool, String> {
    let edges = collect_unique_shapes(wire, ShapeEnum::Edge, ShapeEnum::Shape)?;
    Ok(edges.iter().any(|candidate| candidate.is_same(target)))
}

fn sum_wire_edges_length_cm(wire: &Shape, face: Option<&Face>) -> Result<f64, String> {
    let edges = collect_unique_shapes(wire, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let (mut total_cm, mut measured) = (0.0, 0usize);
    for edge_shape in &edges {
        if is_measurable_loop_edge(edge_shape, face)? {
            total_cm += crate::kernel::prism::named::analytic_edge_length(edge_shape)?;
            measured += 1;
        }
    }
    if measured == 0 {
        return Err(format!(
            "wire loop has no measurable non-degenerated edges (examined {} edge(s))",
            edges.len()
        ));
    }
    Ok(total_cm)
}

fn is_measurable_loop_edge(edge_shape: &Shape, face: Option<&Face>) -> Result<bool, String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&edge).map_err(|cause| cause.to_string())? {
        return Ok(false);
    }
    if let Some(f) = face
        && is_really_closed(&edge, f).map_err(|cause| cause.to_string())?
    {
        return Ok(false);
    }
    Ok(true)
}

fn match_incident_face(
    edge: &Edge,
    edge_shape: &Shape,
    face_shape: &Shape,
) -> Result<Option<(NurbsSurfacePatch, SurfaceBoundaryEdge)>, String> {
    if !face_contains_edge(face_shape, edge_shape)? {
        return Ok(None);
    }
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    Ok(classify_edge_on_face(edge, &face))
}

fn face_contains_edge(face_shape: &Shape, target_edge: &Shape) -> Result<bool, String> {
    let edges = collect_unique_shapes(face_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    Ok(edges.iter().any(|e| e.is_same(target_edge)))
}

fn classify_edge_on_face(
    edge: &Edge,
    face: &Face,
) -> Option<(NurbsSurfacePatch, SurfaceBoundaryEdge)> {
    let pcurve = extract_edge_pcurve(edge, face)?;
    let adaptor = BRepAdaptorSurface::with_face(face, true).ok()?;
    let bs = face_to_bspline_model(face, &adaptor).ok()?;
    let patch = NurbsSurfacePatch::from_bspline_surface_model(&bs).ok()?;
    let side = classify_pcurve_side(&pcurve, patch.u_domain(), patch.v_domain())?;
    Some((patch, side))
}

fn classify_pcurve_side(
    pcurve: &BsplineCurve2dModel,
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
) -> Option<SurfaceBoundaryEdge> {
    if pcurve.poles.is_empty() {
        return None;
    }
    let tol = CURVE_PARAM_KNOT_TOL;
    let on_u = |t: f64| pcurve.poles.iter().all(|p| (p.x - t).abs() <= tol);
    let on_v = |t: f64| pcurve.poles.iter().all(|p| (p.y - t).abs() <= tol);
    [
        (on_v(v0), SurfaceBoundaryEdge::VMin),
        (on_v(v1), SurfaceBoundaryEdge::VMax),
        (on_u(u0), SurfaceBoundaryEdge::UMin),
        (on_u(u1), SurfaceBoundaryEdge::UMax),
    ]
    .into_iter()
    .find_map(|(hit, side)| hit.then_some(side))
}
