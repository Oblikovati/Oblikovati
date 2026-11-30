// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Surface Fit Mesh Face evaluation and mesh brush expansion (#3918).
#[path = "fit_mesh_face_geom.rs"]
mod geom;

use crate::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure,
    EvaluationFailureKind, EvaluationPhase, NamedSolid,
};
use geom::{FacetGeometry, build_fitted_surface_shell};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_model::{
    feature::{FeatureId, fit_mesh_face::ResolvedFitMeshFace, part::PartFeatureFailure},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};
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
        let failure = |kind: EvaluationFailureKind, message: String| {
            PartFeatureFailure::Kernel(
                EvaluationPhase::Prism
                    .refused(kind, EvaluationEntity::Body, message)
                    .for_feature(feature),
            )
        };
        let mut facets = Vec::with_capacity(input.facets.len());
        for key in &input.facets {
            let face = body
                .native_face(self.history, self.document, key)
                .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
            facets.push(
                extract_facet_geometry(face)
                    .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
            );
        }
        let shell = build_fitted_surface_shell(&facets, input.face_type, input.tolerance_cm)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology = BlendNamedTopology::from_fit_mesh_face_shell(
            self.history,
            self.document,
            feature,
            shell,
            None,
        )
        .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let result = NamedSolid::Derived(Box::new(topology));
        let area = result
            .surface_area_mm2(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        if !area.is_finite() || area <= 1.0e-6 {
            return Err(failure(
                EvaluationFailureKind::InvalidResult,
                format!("fit mesh face area {area:.6} mm^2: expected a positive-area surface"),
            ));
        }
        Ok(result)
    }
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
        let Some(seed_idx) = keys.iter().position(|k| k.as_slice() == seed_facet) else {
            return Err("fit mesh face: seed facet does not belong to target mesh body".into());
        };
        if brush_size <= 1 || keys.len() <= 1 {
            return Ok(vec![keys[seed_idx].clone()]);
        }
        let facets: Vec<FacetGeometry> = keys
            .iter()
            .map(|k| {
                let face = self.native_face(history, document, k)?;
                extract_facet_geometry(face)
            })
            .collect::<Result<_, _>>()?;
        let seed = &facets[seed_idx];
        let seed_span = facet_diameter(&seed.vertices).max(0.2);
        let brush_radius = seed_span * (brush_size as f64 / 6.0);
        let plane_tol = tolerance_cm.max(1.0e-4);

        let mut visited = BTreeSet::new();
        let mut order = Vec::new();
        let mut queue = VecDeque::new();
        visited.insert(seed_idx);
        order.push(seed_idx);
        queue.push_back(seed_idx);
        while let Some(curr) = queue.pop_front() {
            for (other_idx, other) in facets.iter().enumerate() {
                if visited.contains(&other_idx) {
                    continue;
                }
                if !shares_mesh_vertex(&facets[curr].vertices, &other.vertices) {
                    continue;
                }
                let centroid_dist = dist3(seed.centroid, other.centroid);
                if centroid_dist > brush_radius {
                    continue;
                }
                let dot = dot3(seed.normal, other.normal).abs();
                let plane_dev = other
                    .vertices
                    .iter()
                    .map(|p| dot3(sub3(*p, seed.centroid), seed.normal).abs())
                    .fold(0.0_f64, f64::max);
                if dot >= COPLANAR_NORMAL_COS && plane_dev <= plane_tol {
                    visited.insert(other_idx);
                    order.push(other_idx);
                    queue.push_back(other_idx);
                }
            }
        }
        Ok(order.into_iter().map(|i| keys[i].clone()).collect())
    }
}

fn extract_facet_geometry(face: &Shape) -> Result<FacetGeometry, String> {
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut explorer =
        Explorer::new(face, ShapeEnum::Vertex, ShapeEnum::Shape).map_err(|e| e.to_string())?;
    while explorer.more() {
        let current = explorer.current();
        let vertex = topods::vertex(current).map_err(|e| e.to_string())?;
        let pt = BRepTool::pnt(&vertex).map_err(|e| e.to_string())?;
        let coords = [pt.x(), pt.y(), pt.z()];
        if !vertices.iter().any(|v| dist3(*v, coords) <= POINT_NEAR_TOL) {
            vertices.push(coords);
        }
        explorer.next().map_err(|e| e.to_string())?;
    }
    if vertices.len() < 3 {
        return Err(format!(
            "fit mesh face facet vertices {}: expected at least 3 distinct vertices",
            vertices.len()
        ));
    }
    FacetGeometry::from_vertices(vertices)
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

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}
