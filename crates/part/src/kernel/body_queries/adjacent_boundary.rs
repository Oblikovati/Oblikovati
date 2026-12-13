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
    brep_adaptor::BRepAdaptorSurface,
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
    ) -> Result<Option<(NurbsSurfacePatch, SurfaceBoundaryEdge, usize)>, String> {
        let edge_shape = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
        let root = self.native_shape(history, document)?;
        let faces = collect_unique_shapes(root, ShapeEnum::Face, ShapeEnum::Shape)?;
        find_incident_bspline_boundary(&edge, edge_shape, &faces)
    }
}

fn find_incident_bspline_boundary(
    edge: &Edge,
    edge_shape: &Shape,
    faces: &[Shape],
) -> Result<Option<(NurbsSurfacePatch, SurfaceBoundaryEdge, usize)>, String> {
    for (face_idx, face_shape) in faces.iter().enumerate() {
        if !face_contains_edge(face_shape, edge_shape)? {
            continue;
        }
        let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        if let Some((patch, side)) = classify_edge_on_face(edge, &face) {
            return Ok(Some((patch, side, face_idx)));
        }
    }
    Ok(None)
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
    let all_u = |target: f64| pcurve.poles.iter().all(|p| (p.x - target).abs() <= tol);
    let all_v = |target: f64| pcurve.poles.iter().all(|p| (p.y - target).abs() <= tol);
    if all_v(v0) {
        return Some(SurfaceBoundaryEdge::VMin);
    }
    if all_v(v1) {
        return Some(SurfaceBoundaryEdge::VMax);
    }
    if all_u(u0) {
        return Some(SurfaceBoundaryEdge::UMin);
    }
    all_u(u1).then_some(SurfaceBoundaryEdge::UMax)
}
