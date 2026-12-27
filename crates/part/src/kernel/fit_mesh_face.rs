// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Surface Fit Mesh Face evaluation and mesh brush expansion (#3918).
#[path = "fit_mesh_face_geom.rs"]
mod geom;

use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
};
use crate::{
    feature::{FeatureId, fit_mesh_face::ResolvedFitMeshFace, part::PartFeatureFailure},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};
use geom::{FacetGeometry, build_fitted_surface_shell};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use std::collections::{BTreeSet, VecDeque};

const POINT_NEAR_TOL: f64 = 1.0e-4;
const COPLANAR_NORMAL_COS: f64 = 0.995;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Fit Mesh Face feature into a named analytic or freeform Surface body.
    pub(crate) fn evaluate_named_fit_mesh_face(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedFitMeshFace,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let facets = self.extract_selected_facets(feature, body, &input.facets)?;
        let shell = build_fitted_surface_shell(&facets, input.face_type, input.tolerance_cm)
            .map_err(|m| fit_mesh_failure(feature, EvaluationFailureKind::InvalidResult, m))?;
        let topo = self.build_fit_mesh_topology(feature, shell)?;
        let result = NamedSolid::Derived(Box::new(topo));
        self.verify_fit_mesh_area(feature, &result)?;
        Ok(result)
    }

    fn build_fit_mesh_topology(
        &mut self,
        feature: FeatureId,
        shell: Shape,
    ) -> Result<BlendNamedTopology, PartFeatureFailure<EvaluationFailure>> {
        let res = self
            .source_body_resolution(&shell)
            .map_err(|m| fit_mesh_failure(feature, EvaluationFailureKind::InvalidResult, m))?;
        BlendNamedTopology::from_fit_mesh_face_shell(
            self.history,
            self.document,
            feature,
            shell,
            res,
        )
        .map_err(|m| fit_mesh_failure(feature, EvaluationFailureKind::InvalidReference, m))
    }

    fn extract_selected_facets(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        keys: &[Vec<u8>],
    ) -> Result<Vec<FacetGeometry>, PartFeatureFailure<EvaluationFailure>> {
        let mut facets = Vec::with_capacity(keys.len());
        for key in keys {
            let face = body
                .native_face(self.history, self.document, key)
                .map_err(|m| {
                    fit_mesh_failure(feature, EvaluationFailureKind::InvalidReference, m)
                })?;
            let facet = extract_facet_geometry(face)
                .map_err(|m| fit_mesh_failure(feature, EvaluationFailureKind::InvalidResult, m))?;
            facets.push(facet);
        }
        Ok(facets)
    }

    fn verify_fit_mesh_area(
        &self,
        feature: FeatureId,
        result: &NamedSolid,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let area = result
            .surface_area_mm2(self.history, self.document)
            .map_err(|msg| fit_mesh_failure(feature, EvaluationFailureKind::InvalidResult, msg))?;
        if !area.is_finite() || area <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            return Err(fit_mesh_failure(
                feature,
                EvaluationFailureKind::InvalidResult,
                format!("fit mesh face area {area:.6} mm^2: expected a positive-area surface"),
            ));
        }
        Ok(())
    }
}

fn fit_mesh_failure(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

impl NamedSolid {
    /// Expand a seed mesh facet using brush size and fit tolerance over coplanar adjacent facets.
    /// Example: `mesh_body.expand_mesh_brush_facets(&history, doc, &seed, 25, 0.00484)?`.
    pub fn expand_mesh_brush_facets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_facet: &[u8],
        brush_size: u32,
        tolerance_cm: f64,
    ) -> Result<Vec<Vec<u8>>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let seed_idx = seed_facet_index(&keys, seed_facet)?;
        if brush_size <= 1 || keys.len() <= 1 {
            return Ok(vec![keys[seed_idx].clone()]);
        }
        let facets = self.extract_all_facets(history, document, &keys)?;
        let radius =
            facet_diameter(&facets[seed_idx].vertices).max(0.2) * (brush_size as f64 / 6.0);
        let order = bfs_coplanar_facets(&facets, seed_idx, radius, tolerance_cm.max(1.0e-4));
        Ok(order.into_iter().map(|i| keys[i].clone()).collect())
    }

    fn extract_all_facets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        keys: &[Vec<u8>],
    ) -> Result<Vec<FacetGeometry>, String> {
        keys.iter()
            .map(|k| extract_facet_geometry(self.native_face(history, document, k)?))
            .collect()
    }
}

fn seed_facet_index(keys: &[Vec<u8>], seed_facet: &[u8]) -> Result<usize, String> {
    keys.iter()
        .position(|k| k.as_slice() == seed_facet)
        .ok_or_else(|| "fit mesh face: seed facet does not belong to target mesh body".into())
}

fn bfs_coplanar_facets(
    facets: &[FacetGeometry],
    seed_idx: usize,
    brush_radius: f64,
    plane_tol: f64,
) -> Vec<usize> {
    let mut visited = BTreeSet::from([seed_idx]);
    let mut order = vec![seed_idx];
    let mut queue = VecDeque::from([seed_idx]);
    while let Some(curr) = queue.pop_front() {
        for idx in 0..facets.len() {
            if !visited.contains(&idx)
                && should_expand_facet(facets, seed_idx, curr, idx, brush_radius, plane_tol)
            {
                record_visited_facet(idx, &mut visited, &mut order, &mut queue);
            }
        }
    }
    order
}

fn record_visited_facet(
    idx: usize,
    visited: &mut BTreeSet<usize>,
    order: &mut Vec<usize>,
    queue: &mut VecDeque<usize>,
) {
    visited.insert(idx);
    order.push(idx);
    queue.push_back(idx);
}

fn should_expand_facet(
    facets: &[FacetGeometry],
    seed_idx: usize,
    curr: usize,
    idx: usize,
    brush_radius: f64,
    plane_tol: f64,
) -> bool {
    shares_mesh_vertex(&facets[curr].vertices, &facets[idx].vertices)
        && is_coplanar_within_brush(&facets[seed_idx], &facets[idx], brush_radius, plane_tol)
}

fn is_coplanar_within_brush(
    seed: &FacetGeometry,
    other: &FacetGeometry,
    brush_radius: f64,
    plane_tol: f64,
) -> bool {
    if dist3(seed.centroid, other.centroid) > brush_radius {
        return false;
    }
    let dot = dot3(seed.normal, other.normal).abs();
    let plane_dev = other
        .vertices
        .iter()
        .map(|p| dot3(sub3(*p, seed.centroid), seed.normal).abs())
        .fold(0.0_f64, f64::max);
    dot >= COPLANAR_NORMAL_COS && plane_dev <= plane_tol
}

fn extract_facet_geometry(face: &Shape) -> Result<FacetGeometry, String> {
    let vertices = collect_unique_facet_vertices(face)?;
    if vertices.len() < 3 {
        let n = vertices.len();
        return Err(format!(
            "fit mesh face facet vertices {n}: expected at least 3 distinct vertices"
        ));
    }
    FacetGeometry::from_vertices(vertices)
}

fn collect_unique_facet_vertices(face: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut exp =
        Explorer::new(face, ShapeEnum::Vertex, ShapeEnum::Shape).map_err(|e| e.to_string())?;
    while exp.more() {
        let pt = BRepTool::pnt(&topods::vertex(exp.current()).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let coords = [pt.x(), pt.y(), pt.z()];
        if !vertices.iter().any(|v| dist3(*v, coords) <= POINT_NEAR_TOL) {
            vertices.push(coords);
        }
        exp.next().map_err(|e| e.to_string())?;
    }
    Ok(vertices)
}

fn shares_mesh_vertex(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.iter()
        .any(|va| b.iter().any(|vb| dist3(*va, *vb) <= POINT_NEAR_TOL))
}

fn facet_diameter(verts: &[[f64; 3]]) -> f64 {
    let mut max_d = 0.0_f64;
    for i in 0..verts.len() {
        for j in (i + 1)..verts.len() {
            max_d = max_d.max(dist3(verts[i], verts[j]));
        }
    }
    max_d
}

use crate::vec3::sub as sub3;

use crate::vec3::dot as dot3;

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}
